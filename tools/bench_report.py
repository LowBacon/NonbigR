"""Writes a bench run's result.json and summary.txt from the runtime's own log (tools/bench.sh).

Only the run's own log is read (the one its runtime named). World intervals are the runtime's
fps lines (one every 5 s, each the average of its interval) with 1,000+ draws a frame; frame times come from its frame_times lines (median,
p99, longest per interval, frames over 50 and 100 ms). Nothing is invented: a value the log does not
hold is left null, and a run that did not measure its whole world time is not "complete".
"""
import argparse
import json
import os
import re
import statistics as st

ANSI = re.compile(r'\x1b\[[0-9;]*m')
HOST = re.compile(r'host: ([\d.]+) fps, ([\d.]+) ms/frame \(([\d.]+) preparing: copies ([\d.]+) ms ([\d.]+) MB, '
                  r'textures ([\d.]+) ms ([\d.]+) MB; ([\d.]+) on the GPU; ([\d.]+) copying back ([\d.]+) MB\), (\d+) draws')
TIMES = re.compile(r'frame times: (\d+) frames, median ([\d.]+) ms, p95 ([\d.]+), p99 ([\d.]+), longest ([\d.]+); '
                   r'(\d+) over 50 ms, (\d+) over 100 ms')
CARD = re.compile(r"memory now: committed (\d+) MB, the card's own (\d+) MB in use of a budget of (\d+) MB")
FAILURES = re.compile(r'did not close|device removed|DXGI_ERROR|panicked|host GPU failure|crash report|access violation', re.I)
NAMES = ['fps', 'frame_ms', 'preparing_ms', 'copies_ms', 'copies_mb', 'textures_ms', 'textures_mb',
         'gpu_ms', 'copy_back_ms', 'copy_back_mb', 'draws']


def pct(sorted_values, p):
    if not sorted_values:
        return None
    return sorted_values[min(len(sorted_values) - 1, int(len(sorted_values) * p))]


def read_log(path, world_from_draws=1000):
    rows, times, card, failures, errors = [], [], [], [], []
    in_world = False
    if not path or not os.path.exists(path):
        return rows, times, card, failures, errors
    for line in open(path, encoding='utf-8', errors='replace'):
        line = ANSI.sub('', line).rstrip('\n')
        m = HOST.search(line)
        if m:
            in_world = int(m.group(11)) >= world_from_draws
            if in_world:
                rows.append([float(x) for x in m.groups()])
            continue
        m = TIMES.search(line)
        if m and in_world:
            times.append([float(x) for x in m.groups()])
            continue
        m = CARD.search(line)
        if m:
            card.append([int(x) for x in m.groups()])
            continue
        if ' ERROR ' in line:
            errors.append(line[:400])
            if FAILURES.search(line):
                failures.append(line[:600])
    return rows, times, card, failures, errors


def main():
    a = argparse.ArgumentParser()
    a.add_argument('--run', required=True)
    a.add_argument('--label', required=True)
    a.add_argument('--log', default='')
    a.add_argument('--started', type=int, required=True)
    a.add_argument('--world', type=int, required=True)
    a.add_argument('--ended', type=int, required=True)
    a.add_argument('--exit-code', type=int, required=True)
    a.add_argument('--closed-by-bench', type=int, required=True)
    a.add_argument('--want', type=int, required=True)
    a.add_argument('--reason', default='')
    o = a.parse_args()

    rows, times, card, failures, errors = read_log(o.log)
    world_seconds = (o.ended - o.world) if o.world else 0
    if failures:
        status = 'crashed'
    elif not o.log:
        status = 'no-log'
    elif not o.world:
        status = 'no-world'
    elif o.closed_by_bench and world_seconds >= o.want:
        status = 'complete'
    else:
        status = 'ended'

    result = {
        'label': o.label,
        'status': status,
        'reason': o.reason or None,
        'exit_code': o.exit_code,
        'log': o.log or None,
        'loading_seconds': (o.world - o.started) if o.world else None,
        'world_seconds_wall': world_seconds,
        'world_intervals_measured': len(rows),
        'interval_seconds': 5,
        'world_seconds_wanted': o.want,
        'failures': failures,
        'errors': len(errors),
        'fps': None,
        'frame_times_ms': None,
        'breakdown_median': None,
        'memory': None,
    }
    if rows:
        fps = sorted(r[0] for r in rows)
        result['fps'] = {
            'median': round(st.median(fps), 2),
            'mean': round(st.mean(fps), 2),
            'p10_intervals': pct(fps, 0.10),
            'slowest_interval': fps[0],
                        'p90_intervals': pct(fps, 0.90),
            'intervals_below_30': sum(1 for f in fps if f < 30),
        }
        result['breakdown_median'] = {n: round(st.median(r[i] for r in rows), 2) for i, n in enumerate(NAMES[1:], 1)}
    if times:
        frames = sum(t[0] for t in times)
        p99 = sorted(t[3] for t in times)
        result['frame_times_ms'] = {
            'frames': int(frames),
            'median_of_intervals': round(st.median(t[1] for t in times), 1),
            'p99_median_of_intervals': round(st.median(p99), 1),
            'longest': max(t[4] for t in times),
            'over_50ms': int(sum(t[5] for t in times)),
            'over_100ms': int(sum(t[6] for t in times)),
        }
        if frames:
            result['frame_times_ms']['over_100ms_per_minute'] = round(
                sum(t[6] for t in times) / max(1, len(rows)) * 60, 1)
    if card:
        result['memory'] = {
            'committed_mb_max': max(c[0] for c in card),
            'vram_in_use_mb_max': max(c[1] for c in card),
            'vram_budget_mb': card[-1][2],
        }

    with open(os.path.join(o.run, 'result.json'), 'w', encoding='utf-8') as f:
        json.dump(result, f, indent=2)
    lines = [f"{o.label}: {status}" + (f" ({o.reason})" if o.reason else '') + f", exit code {o.exit_code}",
             f"log {o.log or 'none found'}",
             f"loading {result['loading_seconds']} s, world {world_seconds} s wall, {len(rows)} measured 5-s intervals ({o.want} s wanted)"]
    if result['fps']:
        p = result['fps']
        lines.append(f"fps median {p['median']:.1f}  mean {p['mean']:.1f}  p10 {p['p10_intervals']:.1f}  "
                     f"slowest 5-s interval {p['slowest_interval']:.1f}  intervals below 30: {p['intervals_below_30']} of {len(rows)}")
        for k, v in result['breakdown_median'].items():
            lines.append(f"{k:14s} median {v:8.1f}")
    if result['frame_times_ms']:
        t = result['frame_times_ms']
        lines.append(f"frames {t['frames']}: median {t['median_of_intervals']} ms, p99 {t['p99_median_of_intervals']} ms, "
                     f"longest {t['longest']} ms, {t['over_50ms']} over 50 ms, {t['over_100ms']} over 100 ms")
    if result['memory']:
        m = result['memory']
        lines.append(f"memory: committed up to {m['committed_mb_max']} MB, card {m['vram_in_use_mb_max']} of {m['vram_budget_mb']} MB")
    for fl in failures:
        lines.append(f"FAILURE: {fl}")
    with open(os.path.join(o.run, 'summary.txt'), 'w', encoding='utf-8') as f:
        f.write('\n'.join(lines) + '\n')


if __name__ == '__main__':
    main()
