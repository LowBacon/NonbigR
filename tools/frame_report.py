#!/usr/bin/env python3
"""A benchmark report from NonbigR runtime logs (logs/play.log.err or a saved session log).

    python -I tools/frame_report.py session.log
    python -I tools/frame_report.py old.log new.log          # side by side, by draws a frame
    python -I tools/frame_report.py session.log --json out.json --from 19:40 --to 20:10

It reads only what the runtime itself logged, every 5 seconds:

- the frame line: the title's own frames a second (generated frames are not in it), ms a
  frame, ms "preparing" (the runtime's CPU time on the title's threads, the driver's included),
  draws a frame, dropped draws, and how busy the card was;
- the frame-time line: shortest, median, 95th and 99th percentile and longest time between
  presents over those 5 seconds, and frames over 33.3 / 50 / 100 ms;
- Reflex's sleeps, the card's memory, the deferred-lists choice, frame generation on or off,
  the frame cap the title asked for, and the session's own "frames since the start" tally.

Percentiles of a whole run cannot be rebuilt from 5-second summaries, so the report gives
the median and the worst of the 5-second figures and says so. "World" samples are those with
2,000 or more draws a frame (menus and loading screens draw far fewer); --min-draws changes it.
Nothing is estimated: a figure the log does not have is shown as "-".
"""
from __future__ import annotations

import argparse
import json
import re
import statistics
import sys
from dataclasses import dataclass, field, replace
from datetime import datetime, timedelta, timezone

ANSI = re.compile(r"\x1b\[[0-9;]*m")
STAMP = re.compile(r"^(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?)Z\s+(\w+)\s+(\S+?):?\s+(.*)$")
FPS = re.compile(
    r"^([\d.]+) fps, ([\d.]+) ms/frame \(([\d.]+) ms preparing: copies ([\d.]+) ms ([\d.]+) MB;"
    r".*?\), (\d+) draws/frame; dropped per frame: (\d+) without a host pipeline \((\d+) being made\),"
    r" (\d+) indirect executions; the card about (\d+)% busy"
)
TIMES = re.compile(
    r"^times between presents over (\d+) frames: shortest ([\d.]+) ms, median ([\d.]+), 95th percentile"
    r" ([\d.]+), 99th ([\d.]+), longest ([\d.]+);.*?over 33\.3 ms (\d+), over 50 ms (\d+), over 100 ms (\d+)"
)
TALLY = re.compile(
    r"^frames since the start: (\d+), ([\d.]+) fps on average; 1% low ([\d.]+) fps \(([\d.]+) ms\),"
    r" 0\.1% low ([\d.]+) fps \(([\d.]+) ms\), longest (\d+) ms"
)
REFLEX = re.compile(r"Reflex: (\d+) sleeps before a game tick since the last line, ([\d.]+) ms on average")
VRAM = re.compile(r"the card's own in use (\d+) MB of a budget of (\d+) MB")
DEFER = re.compile(r"deferred lists \(auto\): (.*?) for the next \d+ s ours=(\w+)")
FG = re.compile(r"DLSS frame generation: (on|off)\b(?:, (\d+) generated)?")
INTERVAL = re.compile(r"frame interval: asked by the title interval=([\d.]+)ms")
# NONBIGR_CARD_TIMES (options.ini card_times = yes): the card's time by what ran, and the title's
# calls inside the runtime; each line covers the frames since the one before.
CARD = re.compile(
    r"^the card's time by what ran \(NONBIGR_CARD_TIMES\), per frame over (\d+) frames: graphics queue ([\d.]+) ms"
    r" in \d+ kinds, compute queue ([\d.]+) ms in \d+ kinds, [\d.]+ marks not taken \(list full\); the heaviest as"
    r" ms a frame \(stretches a frame, the longest stretch in ms\): (.*); the draws of all pipelines by their last"
    r" stage's program"
)
INSIDE = re.compile(
    r"^the title's frame in the layer \(NONBIGR_CARD_TIMES\), per frame over (\d+) frames: its calls as ms inside"
    r" \(calls a frame, the longest in ms\): (.*); of the waits for a frame event ([\d.]+) a frame slept, ([\d.]+) ms;"
)
ENTRY = re.compile(r"(.+?) ([\d.]+) \(([\d.]+), ([\d.]+)\)(?:; |$)")
FENCE_WAIT = re.compile(r"hook: title fence wait counters")
# Runtimes from 0.6.4 with card_times = yes: where the card stood, per frame.
CLOCK = re.compile(
    r"^the card's clock per frame: nothing of ours queued ([\d.]+) ms .*? the submitting thread stood waiting for the"
    r" card ([\d.]+) ms; both host queues had something of ours to run, neither standing at a wait for the other,"
    r" ([\d.]+) ms; standing at a wait for the other queue: the graphics queue ([\d.]+) ms, the compute queue ([\d.]+) ms"
)
# Runtimes from 0.6.4: the layer's memory by pool (every 5 minutes, and when the card's use passes its budget).
POOLS = re.compile(
    r"^the layer's memory on the host device, MB(, as the card's use passes its budget)?: on the card (\d+): (.*?); "
    r"free in the layer's heaps there (\d+)"
)
POOL = re.compile(r"(?:, )?(.+?) (\d+)(?: \(kept mip textures \d+\))?(?=, |$)")
# Runtimes from 0.6.4: what frame generation showed, beside the frame line (which counts the game's own).
SHOWN = re.compile(r"^frame generation (.+?): ([\d.]+) frames shown a second for ([\d.]+) of the title's$")

BANDS = [(0, 2000), (2000, 4000), (4000, 6000), (6000, 8000), (8000, 10000), (10000, 10**9)]


def band_name(lo: int, hi: int) -> str:
    if lo == 0:
        return f"under {hi:,}"
    if hi >= 10**9:
        return f"{lo:,} and over"
    return f"{lo:,}-{hi:,}"


@dataclass
class Sample:
    t: datetime
    fps: float
    ms: float
    preparing: float
    copies_ms: float
    copies_mb: float
    draws: int
    no_pipeline: int
    being_made: int
    indirect: int
    busy: int
    fg: str  # "on 2x", "off" or "?" (not logged yet)
    cap_ms: float | None


@dataclass
class Times:
    t: datetime
    frames: int
    shortest: float
    median: float
    p95: float
    p99: float
    longest: float
    over33: int
    over50: int
    over100: int


@dataclass
class Log:
    path: str
    samples: list[Sample] = field(default_factory=list)
    times: list[Times] = field(default_factory=list)
    reflex: list[tuple[datetime, int, float]] = field(default_factory=list)
    vram: list[tuple[datetime, int, int]] = field(default_factory=list)
    defer: list[tuple[datetime, bool]] = field(default_factory=list)
    tally: str | None = None
    tally_fields: tuple | None = None
    # (time, frames, graphics queue ms, compute queue ms, {kind: (ms a frame, stretches a frame, longest ms)})
    card: list[tuple] = field(default_factory=list)
    # (time, frames, {call: (ms a frame, calls a frame, longest ms)}, frame-event sleep ms a frame)
    inside: list[tuple] = field(default_factory=list)
    fence_wait: str | None = None
    # (time, frames shown a second, the title's frames a second, state)
    shown: list[tuple] = field(default_factory=list)
    # (time, nothing queued, submitting thread stood, both queues working, graphics waits, compute waits), ms a frame
    clock: list[tuple] = field(default_factory=list)
    # (time, MB on the card in the layer's pools, {pool: MB}, free MB in its heaps there, passing the budget)
    pools: list[tuple] = field(default_factory=list)
    levels: dict[str, int] = field(default_factory=dict)
    warn_modules: dict[str, int] = field(default_factory=dict)
    first: datetime | None = None
    last: datetime | None = None


def parse_time(s: str) -> datetime:
    if "." in s:
        head, frac = s.split(".")
        s = f"{head}.{frac[:6]}"
        return datetime.strptime(s, "%Y-%m-%dT%H:%M:%S.%f").replace(tzinfo=timezone.utc)
    return datetime.strptime(s, "%Y-%m-%dT%H:%M:%S").replace(tzinfo=timezone.utc)


def read(path: str) -> Log:
    log = Log(path)
    fg, cap = "?", None
    with open(path, encoding="utf-8", errors="replace") as f:
        for raw in f:
            m = STAMP.match(ANSI.sub("", raw).rstrip("\r\n"))
            if not m:
                continue
            t, level, module, text = parse_time(m.group(1)), m.group(2), m.group(3), m.group(4).strip()
            log.first = log.first or t
            log.last = t
            log.levels[level] = log.levels.get(level, 0) + 1
            if level in ("WARN", "ERROR"):
                key = f"{level} {module}"
                log.warn_modules[key] = log.warn_modules.get(key, 0) + 1
            if (g := FG.search(text)) and "feature made" not in text:
                fg = f"on {int(g.group(2)) + 1}x" if g.group(1) == "on" and g.group(2) else g.group(1)
            if g := INTERVAL.search(text):
                cap = float(g.group(1))
            if module == "nonbigr_gpu::host":
                if g := FPS.match(text):
                    log.samples.append(Sample(
                        t, float(g.group(1)), float(g.group(2)), float(g.group(3)), float(g.group(4)),
                        float(g.group(5)), int(g.group(6)), int(g.group(7)), int(g.group(8)),
                        int(g.group(9)), int(g.group(10)), fg, cap))
                elif g := TIMES.match(text):
                    log.times.append(Times(t, int(g.group(1)), *(float(g.group(i)) for i in range(2, 7)),
                                           *(int(g.group(i)) for i in range(7, 10))))
                elif g := TALLY.match(text):
                    log.tally = text
                    log.tally_fields = tuple(float(x) for x in g.groups())
                elif g := VRAM.search(text):
                    log.vram.append((t, int(g.group(1)), int(g.group(2))))
            if g := REFLEX.search(text):
                log.reflex.append((t, int(g.group(1)), float(g.group(2))))
            if g := CARD.match(text):
                kinds = {e.group(1): (float(e.group(2)), float(e.group(3)), float(e.group(4)))
                         for e in ENTRY.finditer(g.group(4))}
                log.card.append((t, int(g.group(1)), float(g.group(2)), float(g.group(3)), kinds))
            elif g := INSIDE.match(text):
                calls = {e.group(1): (float(e.group(2)), float(e.group(3)), float(e.group(4)))
                         for e in ENTRY.finditer(g.group(2))}
                log.inside.append((t, int(g.group(1)), calls, float(g.group(4))))
            elif FENCE_WAIT.search(text):
                log.fence_wait = text
            elif g := CLOCK.match(text):
                log.clock.append((t, *(float(x) for x in g.groups())))
            elif g := POOLS.match(text):
                named = {e.group(1): int(e.group(2)) for e in POOL.finditer(g.group(3))}
                log.pools.append((t, int(g.group(2)), named, int(g.group(4)), bool(g.group(1))))
            elif g := SHOWN.match(text):
                log.shown.append((t, float(g.group(2)), float(g.group(3)), g.group(1)))
            if g := DEFER.search(text):
                log.defer.append((t, g.group(2) == "true"))
    return log


def clock(value: str, day: datetime, offset_h: float) -> datetime:
    """A local HH:MM[:SS] on the log's day, to UTC (the log's stamps are UTC)."""
    parts = [int(p) for p in value.split(":")]
    while len(parts) < 3:
        parts.append(0)
    local = day.replace(hour=parts[0], minute=parts[1], second=parts[2], microsecond=0)
    return local - timedelta(hours=offset_h)


def within(log: Log, frm: datetime | None, to: datetime | None) -> Log:
    def keep(t: datetime) -> bool:
        return (frm is None or t >= frm) and (to is None or t <= to)

    return replace(log, samples=[s for s in log.samples if keep(s.t)], times=[x for x in log.times if keep(x.t)],
                   reflex=[r for r in log.reflex if keep(r[0])], vram=[v for v in log.vram if keep(v[0])],
                   defer=[d for d in log.defer if keep(d[0])], card=[c for c in log.card if keep(c[0])],
                   inside=[c for c in log.inside if keep(c[0])], shown=[x for x in log.shown if keep(x[0])],
                   clock=[x for x in log.clock if keep(x[0])], pools=[x for x in log.pools if keep(x[0])])


def near_world(t: datetime, world: list) -> bool:
    """Whether a line written with a frame line belongs to a world sample (within 2 s of one)."""
    return any(abs((s.t - t).total_seconds()) <= 2 for s in world)


def weighted(lines: list, top: int) -> list[dict]:
    """Per name, ms a frame weighted by each line's frames, heaviest first."""
    total = sum(line[1] for line in lines)
    sums: dict[str, list[float]] = {}
    for line in lines:
        frames, entries = line[1], line[2]
        for name, (ms, n, longest) in entries.items():
            acc = sums.setdefault(name, [0.0, 0.0, 0.0])
            acc[0] += ms * frames
            acc[1] += n * frames
            acc[2] = max(acc[2], longest)
    rows = [{"name": k, "ms_per_frame": round(v[0] / total, 3), "per_frame": round(v[1] / total, 2),
             "longest_ms": v[2]} for k, v in sums.items()] if total else []
    rows.sort(key=lambda r: -r["ms_per_frame"])
    return rows[:top]


def med(values):
    return round(statistics.median(values), 2) if values else None


def pct(values, q):
    if not values:
        return None
    v = sorted(values)
    k = (len(v) - 1) * q
    lo = int(k)
    hi = min(lo + 1, len(v) - 1)
    return round(v[lo] + (v[hi] - v[lo]) * (k - lo), 2)


DRIFT_MINUTES = 10
# The band of draws a frame the drift table compares across a run: like with like as the scenes change.
DRIFT_BAND = (2000, 6000)


def drift(world: list, vram: list) -> list[dict]:
    """The world's figures by stretches of DRIFT_MINUTES from its first sample: whether a long run slows."""
    if not world:
        return []
    t0 = world[0].t
    step = DRIFT_MINUTES * 60

    def key(t):
        return int((t - t0).total_seconds() // step)

    by, mem = {}, {}
    for s in world:
        by.setdefault(key(s.t), []).append(s)
    for t, used, budget in vram:
        if t >= t0:
            mem.setdefault(key(t), []).append((used, budget))
    rows = []
    for k in sorted(by):
        b = by[k]
        mid = [s.fps for s in b if DRIFT_BAND[0] <= s.draws < DRIFT_BAND[1]]
        m = mem.get(k, [])
        rows.append({
            "from_minute": k * DRIFT_MINUTES, "samples": len(b), "fps": med([s.fps for s in b]),
            "draws": med([s.draws for s in b]),
            "us_per_draw": med([1000 * s.preparing / s.draws for s in b if s.draws]),
            "fps_at_drift_band": med(mid), "card_busy_pct": med([s.busy for s in b]),
            "card_memory_mb_max": max((u for u, _ in m), default=None),
            "budget_mb_min": min((x for _, x in m), default=None),
        })
    return rows


def pool_growth(pools: list) -> dict | None:
    """The first and the last account lines, and what each pool gained between them."""
    if not pools:
        return None
    first, last = pools[0], pools[-1]
    names = set(first[2]) | set(last[2])
    grew = sorted(((n, last[2].get(n, 0) - first[2].get(n, 0)) for n in names), key=lambda x: -abs(x[1]))
    return {
        "lines": len(pools), "first_utc": first[0].strftime("%H:%M:%S"), "last_utc": last[0].strftime("%H:%M:%S"),
        "first_mb": first[1], "last_mb": last[1], "first_free_mb": first[3], "last_free_mb": last[3],
        "passed_budget_at_utc": [x[0].strftime("%H:%M:%S") for x in pools if x[4]],
        "last_pools": dict(sorted(last[2].items(), key=lambda kv: -kv[1])),
        "change_by_pool": [{"pool": n, "mb": d} for n, d in grew if d],
    }


def summarize(log: Log, min_draws: int, skip_s: float) -> dict:
    world = [s for s in log.samples if s.draws >= min_draws]
    if world and skip_s > 0:
        start = world[0].t + timedelta(seconds=skip_s)
        world = [s for s in world if s.t >= start]
    # A frame-time line is written just before the frame line of the same 5 seconds: pair them,
    # and keep the windows whose frame line is a world one.
    world_at = [s.t for s in world]
    times = []
    j = 0
    for x in log.times:
        while j < len(world_at) and world_at[j] < x.t:
            j += 1
        if j < len(world_at) and (world_at[j] - x.t).total_seconds() < 0.5:
            times.append(x)
    bands = []
    for lo, hi in BANDS:
        b = [s for s in world if lo <= s.draws < hi] if lo else [s for s in log.samples if s.draws < hi and s.draws >= 1]
        if lo == 0 and min_draws > 0:
            b = [s for s in log.samples if 1 <= s.draws < min(hi, min_draws)]
        if not b:
            continue
        bands.append({
            "draws": band_name(lo, hi), "samples": len(b), "fps": med([s.fps for s in b]),
            "preparing_ms": med([s.preparing for s in b]),
            "us_per_draw": med([1000 * s.preparing / s.draws for s in b if s.draws]),
            "card_busy_pct": med([s.busy for s in b]), "world": lo >= min_draws or (lo == 0 and min_draws == 0),
        })
    reflex_world = [r for r in log.reflex if world and world[0].t <= r[0] <= world[-1].t]
    fg_states = sorted({s.fg for s in world})
    caps = sorted({s.cap_ms for s in world if s.cap_ms})
    defer_on = [d[1] for d in log.defer if world and world[0].t <= d[0] <= world[-1].t]
    card = [c for c in log.card if near_world(c[0], world)]
    inside = [c for c in log.inside if near_world(c[0], world)]
    card_frames = sum(c[1] for c in card)
    shown = [x for x in log.shown if near_world(x[0], world)]
    clock = [x for x in log.clock if near_world(x[0], world)]
    return {
        "log": log.path,
        "card_times": {
            "lines": len(card),
            "frames": card_frames,
            "graphics_queue_ms": round(sum(c[2] * c[1] for c in card) / card_frames, 2) if card_frames else None,
            "compute_queue_ms": round(sum(c[3] * c[1] for c in card) / card_frames, 2) if card_frames else None,
            "heaviest": weighted([(c[0], c[1], c[4]) for c in card], 15),
            "title_calls": weighted([(c[0], c[1], c[2]) for c in inside], 10),
        } if card or inside else None,
        "fence_wait_counters": log.fence_wait,
        "card_clock_ms": {
            "samples": len(clock),
            "nothing_queued": med([x[1] for x in clock]),
            "submitting_thread_stood": med([x[2] for x in clock]),
            "both_queues_working": med([x[3] for x in clock]),
            "graphics_waits_for_compute": med([x[4] for x in clock]),
            "compute_waits_for_graphics": med([x[5] for x in clock]),
        } if clock else None,
        "span_utc": [log.first.isoformat() if log.first else None, log.last.isoformat() if log.last else None],
        "world_samples": len(world),
        "world_seconds": round((world[-1].t - world[0].t).total_seconds()) if len(world) > 1 else 0,
        "frame_generation": fg_states,
        "frame_cap_fps": [round(1000 / c, 1) for c in caps],
        "native_fps": {
            "mean": round(statistics.fmean([s.fps for s in world]), 2) if world else None,
            "median": med([s.fps for s in world]),
            "lowest_5s": min((s.fps for s in world), default=None),
            "p05_of_5s": pct([s.fps for s in world], 0.05),
        },
        "shown_fps_with_frame_generation": {
            "samples": len(shown), "median": med([x[1] for x in shown]),
            "lowest_5s": min((x[1] for x in shown), default=None),
            "title_fps_median": med([x[2] for x in shown]),
        } if shown else None,
        "draws_median": med([s.draws for s in world]),
        "preparing_ms_median": med([s.preparing for s in world]),
        "copies_ms_median": med([s.copies_ms for s in world]),
        "card_busy_pct_median": med([s.busy for s in world]),
        "dropped_no_pipeline_max": max((s.no_pipeline for s in world), default=None),
        "dropped_indirect_total_per_frame_lines": sum(s.indirect for s in world),
        "frame_times_ms": {
            "windows": len(times),
            "median_of_medians": med([x.median for x in times]),
            "median_of_p95": med([x.p95 for x in times]),
            "median_of_p99": med([x.p99 for x in times]),
            "worst_p99": max((x.p99 for x in times), default=None),
            "longest": max((x.longest for x in times), default=None),
            "over_33ms": sum(x.over33 for x in times),
            "over_50ms": sum(x.over50 for x in times),
            "over_100ms": sum(x.over100 for x in times),
            "frames": sum(x.frames for x in times),
        },
        "reflex_sleep_ms_mean": round(statistics.fmean([r[2] for r in reflex_world]), 2) if reflex_world else None,
        "vram_mb_max": max((v[1] for v in log.vram), default=None),
        "vram_budget_mb": [min(v[2] for v in log.vram), max(v[2] for v in log.vram)] if log.vram else None,
        "deferred_lists_ours_share": round(sum(defer_on) / len(defer_on), 2) if defer_on else None,
        "session_tally": log.tally,
        "levels": log.levels,
        "warnings_by_module": dict(sorted(log.warn_modules.items(), key=lambda kv: -kv[1])),
        "by_draws": bands,
        "drift": drift(world, log.vram),
        "card_memory_pools": pool_growth(log.pools),
    }


def show(v) -> str:
    if v is None:
        return "-"
    if isinstance(v, float):
        return f"{v:,.2f}".rstrip("0").rstrip(".") if abs(v) < 1000 else f"{v:,.0f}"
    if isinstance(v, int):
        return f"{v:,}"
    return str(v)


def text_report(r: dict) -> str:
    n, ft = r["native_fps"], r["frame_times_ms"]
    lines = [
        f"# {r['log']}",
        f"log span (UTC): {r['span_utc'][0]} to {r['span_utc'][1]}",
        f"world samples: {r['world_samples']} (5 s each, {r['world_seconds']} s); frame cap asked: "
        f"{', '.join(show(c) for c in r['frame_cap_fps']) or '-'} fps; frame generation: {', '.join(r['frame_generation']) or '-'}",
        f"native fps (the title's own frames): mean {show(n['mean'])}, median {show(n['median'])}, "
        f"5th percentile of 5-s samples {show(n['p05_of_5s'])}, lowest 5-s sample {show(n['lowest_5s'])}",
        (f"frames shown a second with frame generation: median {show(r['shown_fps_with_frame_generation']['median'])}, "
         f"lowest 5-s sample {show(r['shown_fps_with_frame_generation']['lowest_5s'])} (not the game's own frames)\n"
         if r["shown_fps_with_frame_generation"] else "") +
        f"draws/frame median {show(r['draws_median'])}; preparing median {show(r['preparing_ms_median'])} ms "
        f"(copies {show(r['copies_ms_median'])} ms); card busy median {show(r['card_busy_pct_median'])} %",
        f"frame times over {show(ft['windows'])} windows ({show(ft['frames'])} frames): median {show(ft['median_of_medians'])} ms, "
        f"p95 {show(ft['median_of_p95'])}, p99 {show(ft['median_of_p99'])} (median of the windows'), worst window p99 "
        f"{show(ft['worst_p99'])}, longest {show(ft['longest'])}; over 33.3/50/100 ms: {ft['over_33ms']}/{ft['over_50ms']}/{ft['over_100ms']}",
        f"Reflex sleep mean {show(r['reflex_sleep_ms_mean'])} ms; card memory max {show(r['vram_mb_max'])} of "
        f"{'-'.join(show(v) for v in r['vram_budget_mb'] or [None])} MB budget; deferred lists on our threads {show(r['deferred_lists_ours_share'])} of the decisions; "
        f"dropped (no pipeline) max {show(r['dropped_no_pipeline_max'])}",
        f"session tally: {r['session_tally'] or '-'}",
        "",
        "| Draws a frame | Samples | fps | ms preparing | µs per draw | Card busy % |",
        "|---|---:|---:|---:|---:|---:|",
    ]
    for b in r["by_draws"]:
        mark = "" if b["world"] else " (menus, loading)"
        lines.append(f"| {b['draws']}{mark} | {b['samples']} | {show(b['fps'])} | {show(b['preparing_ms'])} | "
                     f"{show(b['us_per_draw'])} | {show(b['card_busy_pct'])} |")
    ct = r.get("card_times")
    if ct:
        lines += ["", f"card time (card_times = yes) over {ct['frames']:,} world frames: graphics queue "
                      f"{show(ct['graphics_queue_ms'])} ms a frame, compute queue {show(ct['compute_queue_ms'])} ms",
                  "", "| Card work (heaviest) | ms a frame | stretches a frame | longest ms |", "|---|---:|---:|---:|"]
        lines += [f"| {x['name']} | {show(x['ms_per_frame'])} | {show(x['per_frame'])} | {show(x['longest_ms'])} |"
                  for x in ct["heaviest"]]
        if ct["title_calls"]:
            lines += ["", "| The game's calls inside the runtime | ms a frame | calls a frame | longest ms |",
                      "|---|---:|---:|---:|"]
            lines += [f"| {x['name']} | {show(x['ms_per_frame'])} | {show(x['per_frame'])} | {show(x['longest_ms'])} |"
                      for x in ct["title_calls"]]
    rows = r.get("drift") or []
    if len(rows) > 1:
        lo, hi = DRIFT_BAND
        lines += ["", f"over the run, by {DRIFT_MINUTES} minutes of the world (fps at {lo:,}-{hi:,} draws compares "
                      "like with like as the scenes change):", "",
                  f"| From minute | Samples | fps | Draws | µs per draw | fps at {lo:,}-{hi:,} draws | Card busy % | "
                  "Card memory max MB | Budget MB |",
                  "|---:|---:|---:|---:|---:|---:|---:|---:|---:|"]
        lines += [f"| {x['from_minute']} | {x['samples']} | {show(x['fps'])} | {show(x['draws'])} | "
                  f"{show(x['us_per_draw'])} | {show(x['fps_at_drift_band'])} | {show(x['card_busy_pct'])} | "
                  f"{show(x['card_memory_mb_max'])} | {show(x['budget_mb_min'])} |" for x in rows]
    pg = r.get("card_memory_pools")
    if pg:
        lines += ["", f"the layer's card memory by pool ({pg['lines']} account lines): {show(pg['first_mb'])} MB at "
                      f"{pg['first_utc']} UTC, {show(pg['last_mb'])} MB at {pg['last_utc']}; free in its heaps "
                      f"{show(pg['first_free_mb'])} then {show(pg['last_free_mb'])} MB"
                      + (f"; passed the budget at {', '.join(pg['passed_budget_at_utc'])} UTC"
                         if pg["passed_budget_at_utc"] else ""),
                  "last: " + ", ".join(f"{k} {show(v)}" for k, v in pg["last_pools"].items()),
                  "change since the first: " + (", ".join(f"{x['pool']} {x['mb']:+,}" for x in pg["change_by_pool"])
                                                or "none")]
    cc = r.get("card_clock_ms")
    if cc:
        lines += ["", f"the card's clock, median ms a frame over {cc['samples']} world lines: nothing queued "
                      f"{show(cc['nothing_queued'])}, both queues working {show(cc['both_queues_working'])}, the graphics "
                      f"queue waiting for the compute queue {show(cc['graphics_waits_for_compute'])}, the compute queue "
                      f"waiting for the graphics queue {show(cc['compute_waits_for_graphics'])}, the submitting thread "
                      f"waiting for the card {show(cc['submitting_thread_stood'])}"]
    if r.get("fence_wait_counters"):
        lines += ["", f"fence wait (last counters): {r['fence_wait_counters']}"]
    lines.append("")
    lines.append("log lines by level: " + ", ".join(f"{k} {v}" for k, v in sorted(r["levels"].items())))
    top = list(r["warnings_by_module"].items())[:8]
    if top:
        lines.append("warnings and errors by module: " + "; ".join(f"{k} {v}" for k, v in top))
    return "\n".join(lines)


def compare(a: dict, b: dict) -> str:
    names = [x["draws"] for x in a["by_draws"]]
    names += [x["draws"] for x in b["by_draws"] if x["draws"] not in names]
    ia = {x["draws"]: x for x in a["by_draws"]}
    ib = {x["draws"]: x for x in b["by_draws"]}
    lines = [
        f"A: {a['log']}", f"B: {b['log']}", "",
        "| Draws a frame | A samples | A fps | A ms preparing | B samples | B fps | B ms preparing | A card % | B card % |",
        "|---|---:|---:|---:|---:|---:|---:|---:|---:|",
    ]
    for name in names:
        x, y = ia.get(name, {}), ib.get(name, {})
        lines.append(f"| {name} | {show(x.get('samples'))} | {show(x.get('fps'))} | {show(x.get('preparing_ms'))} | "
                     f"{show(y.get('samples'))} | {show(y.get('fps'))} | {show(y.get('preparing_ms'))} | "
                     f"{show(x.get('card_busy_pct'))} | {show(y.get('card_busy_pct'))} |")
    lines.append("")
    lines.append("Different scenes, settings and caps change these figures as much as a build does: compare a band only")
    lines.append("when both runs have enough samples in it, and read the conditions of each run above.")
    return "\n".join(lines)


def main(argv: list[str]) -> int:
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    p.add_argument("logs", nargs="+", help="one log, or two to compare")
    p.add_argument("--min-draws", type=int, default=2000, help="draws a frame that count as the world (2000)")
    p.add_argument("--skip", type=float, default=0.0, help="seconds of the world to leave out at its start")
    p.add_argument("--from", dest="frm", help="local HH:MM[:SS] to start from")
    p.add_argument("--to", help="local HH:MM[:SS] to stop at")
    p.add_argument("--utc-offset", type=float, default=None,
                   help="hours local time is ahead of UTC for --from/--to (default: this PC's)")
    p.add_argument("--json", help="write the figures here as JSON")
    a = p.parse_args(argv)
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")
    if len(a.logs) > 2:
        p.error("one log, or two to compare")
    offset = a.utc_offset
    if offset is None:
        offset = datetime.now().astimezone().utcoffset().total_seconds() / 3600
    results = []
    for path in a.logs:
        log = read(path)
        if not log.first:
            print(f"{path}: no runtime lines found", file=sys.stderr)
            return 1
        day = (log.first + timedelta(hours=offset)).replace(tzinfo=timezone.utc)
        frm = clock(a.frm, day, offset) if a.frm else None
        to = clock(a.to, day, offset) if a.to else None
        results.append(summarize(within(log, frm, to), a.min_draws, a.skip))
    for r in results:
        print(text_report(r))
        print()
    if len(results) == 2:
        print(compare(*results))
    if a.json:
        with open(a.json, "w", encoding="utf-8", newline="\n") as f:
            json.dump(results if len(results) > 1 else results[0], f, indent=2)
            f.write("\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
