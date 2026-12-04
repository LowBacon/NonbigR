# NonbigR engineering status

Updated 2026-12-03. Every line here is one of: **measured** (a number from a named run),
**observed** (seen in a log or by the player), **unmeasured** (built or written, not yet run in the
game), or **open** (a known problem without a fix). Nothing is marked done because it compiles.

Hardware for every number: RTX 4070 Ti, Ryzen 7 5800X3D, 32 GB RAM, Windows 11. Native frames only;
no frame generation in any figure.

## Where the frame goes (measured)

| Run | fps (median) | frame ms | preparing ms | copies ms | copy-back ms |
|---|---:|---:|---:|---:|---:|
| bench base10b, frozen save, old runtime (2026-12-01) | 13.7 | 73.2 | 61.0 | 31.1 | 19.2 |
| bench prof, frozen save, old runtime + profiler (2026-12-01) | 15.7 | 63.7 | 50.9 | 27.5 | 18.1 |
| player session with controller (2026-12-01) | 16.6 | — | 47.1 | 25.9 | — |
| earlier frozen-save baselines (2026-12-01) | 19.7 / 20.5 | — | — | — | — |

- The limit is the CPU: the submitting thread "prepares" each submission (refreshing the host copies of
  the title's GPU memory through the write watch, copies into card memory) for 45-61 ms a frame, and the
  card waits for it (about 38-41 ms idle a frame, 46-52 % busy).
- 30 fps needs a 33.3 ms frame. **Not reached.**
- Run-to-run spread on the same build and save is 14-18 fps, so separate runs cannot show a 1-2 fps
  change. Changes are measured with the runtime's in-run A/B (`--features ab`, `VICTORY_AB`), which
  switches them on and off every few seconds in the same scene (`tools/ab_report.py`).

## Runtime changes since the last measurement (unmeasured)

On the runtime branch `nonbigr/nvidia5`, built and unit-tested, **not yet run in the game**:

- Our own: a copy into title memory flushes only the pending refreshes it overlaps
  (`VICTORY_SCOPED_FLUSH`, on); the depth texture's cached state no longer survives a shader read
  (25,322 D3D12 debug-layer errors of run diag-crash 2026-12-01); the translator's build script finds
  its sources again after the folder rename (the shader cache key had stopped changing).
- Ported from open VIctory-NVIDIA pull requests (authors credited in
  [docs/research/UPSTREAM_COMPARISON.md](docs/research/UPSTREAM_COMPARISON.md)): #4774, #4876, #4877,
  #4775, #4757, #4837 (part), #4337, #4693, #4144, #4347, #4535, #4576.
- Added 2026-12-02 (branch `nonbigr/nvidia6`): in-place copies move their destination back to
  COMMON (`VICTORY_PLACE_SETTLE`, on; for the 68,451 COPY_DEST messages, see
  [docs/research/D3D12_WARNINGS.md](docs/research/D3D12_WARNINGS.md)); the views' pool of the heap
  pass takes half the hardware threads, 4 to 8 (8 here; part of #4875, `VICTORY_VIEW_THREADS`
  still overrides); #4759 and #4920 merged (both opt-in: `VICTORY_HWRT_WC_NO_BACK`,
  `VICTORY_LIBRARY_TRIM=once`).
- Added 2026-12-02, evening: the hardware ray tracing path's cache of decoded index buffers has a
  memory cap (`VICTORY_HWRT_DECODED_IB_MB`, 256 MB) and is logged; before, it was let go only when
  the title freed the memory it came from (a candidate for #4314's growing memory under DXR).
- Added 2026-12-03, from 0Arbor0/Arbor-mix (GPL-3.0-or-later, 31.0 fps on its own RTX 5070 Ti):
  `VICTORY_FORCE_PRESSURE` (runtime `602e3eab`) and `VICTORY_PORT_L0` (`e403230d`: the title's 32-bit
  graphics heap remade as a driver L0 heap at its own addresses, so renderer port 1 no longer reads
  imported memory). Both off by default; the launcher's Steady preset sends Arbor-mix's profile
  without L0. Unit tests on WARP pass; see [docs/research/PORT_L0_PLAN.md](docs/research/PORT_L0_PLAN.md).
- On a separate branch, not merged: #4926, #4890 (memory). They change behaviour with no switch
  and wait for measurement.

The upstream pull requests' own measurements are on other hardware; none is claimed here.

**Observed, one warm-up run of the new runtime (ab6-warm, 2026-12-02), not comparable with the
table above** (a first run of a new exe, a lighter scene of 3,000-3,500 draws): fps median 14.9;
preparing median 45.9 ms; refreshes 12.6-15.1 ms in 24-30 flushes a frame (base10b: about 25 ms
in 43); the scoped flush left every pending refresh in 31-34 copies a frame and flushed some in
1-7; 19-30 in-place copy destinations a frame moved back to COMMON; no new kinds of warning.

**Observed in every bench log: renderer port 1 is not in effect.** The runtime tries to open the
title's 185 MB graphics heap in place and refuses ("Scattered": one section in two runs), since
the page arranging in `xmem.rs` is off by default. That is deliberate upstream: with it on, the
card read the title's memory over the PCIe bus, 2.6-3.3 fps against 18.5-18.9 (run tb-next2,
2026-11-30). Other forks' ports were checked against this: see
[docs/research/OTHER_PROJECTS.md](docs/research/OTHER_PROJECTS.md).

## Correctness (observed)

| Area | State | Evidence |
|---|---|---|
| Imports of the executable | 587 of 587 resolve (102 ours, 417 Windows, 68 the game's own DLLs); 0 missing | [docs/COMPATIBILITY.md](docs/COMPATIBILITY.md), bind line of 10 logs |
| Shaders | 25,694 of 25,694 translate and validate offline | shader census |
| GPU crash "host command list did not close" | fixed (BC3 to BC7 copy through a buffer); one clean 10-minute run | KNOWN_ISSUES.md |
| D3D12 debug layer | 94,138 errors (id 538) in one run: 25,322 the depth bug above (fixed, unmeasured), 68,451 buffers left in COPY_DEST by in-place copies (now moved back, unmeasured; the refresh list was read and ruled out) | [docs/research/D3D12_WARNINGS.md](docs/research/D3D12_WARNINGS.md) |
| Ray tracing | off in play (`VICTORY_BVH_BUILDER=0`): ~900 ray-tracing passes an interval left out, reflections' miss program left out; lighting is a stand-in estimate. Hardware RT (`VICTORY_HW_RT=1`) not validated on this card; upstream #4792 reports a device-removed crash on a 4070 Ti | logs |
| Cutscenes, mouth movement, audio | work (player) | player, 2026-12-01 |
| White screen while driving | open; hypothesis: descriptor heap cap (upstream #2625) | KNOWN_ISSUES.md |
| Phone screens | open | KNOWN_ISSUES.md |
| Reflections and lighting | weaker than the Xbox (player); see ray tracing | player |
| Everything else in [docs/COMPATIBILITY.md](docs/COMPATIBILITY.md)'s gameplay list | not validated | — |

## Upstream

trustno1-coder/VIctory-NVIDIA and Marvisak/VIctory answer HTTP 451 (blocked for legal reasons) since
2026-12-01. VIctory-NVIDIA's author goes on as **Darner** (codefloe.com/TrustNo1/Darner, from
2026-12-02). NonbigR 0.5.0 stays on `5fabb46e`; the next runtime is NonbigR's own: Darner
`e6245bf5` with 12 NonbigR commits, renamed (`nonbigr-runtime.exe`, `NONBIGR_` switches;
`patches/nonbigr-runtime/`; tests: core 32, loader 94, app 126 pass; hle and GPU suites: the rename's 15 failures fixed, re-check pending; shader 559 pass on the same code before the rename (2 fail, Darner's own)). It goes into a release only after
the `nonbigr` measurement below. Darner's own figures (RTX 5070, 1440p DLAA):
16.3-16.7 fps against 14.1 from `HEAP_TWIN`, `CBV_ALIGN`, `WRITE_SITES`, `ASK_JOIN_COST` and page
buffers mode 3 (2.7-2.9 GB less committed).

## Next, by measured impact

The submitting thread's profile (run profnew, 2026-12-01, inclusive): waiting for the helper
threads in `wide_each_scoped` 24.8 %, recording into the driver (`card_record`) 9.9 %, reading
title memory (`host::read`) 9.5 %, copies (`copy_mapped`) 8.2 %, asking the write watch
(`kernel_written`) 8.2 %. The next game runs, in order:

0. **nonbigr**: 0.5.0's runtime against NonbigR's own (on Darner), the same options,
   alternating, after one warm-up run of the new one (own home and shader cache). Decides the next
   release's runtime.
1. **steady**: the launcher's Steady preset (Arbor-mix's profile) against Fast, alternating.
2. **l0**: Steady against Steady with `VICTORY_PORT_CONSTANTS=1 VICTORY_PORT_L0=1`; the log must
   say `path driver L0`. This is what would take the 17 MB a frame of the 32-bit heap's refreshes
   off the submitting thread.
3. **askfirst**: `VICTORY_ASK_FIRST=1` (the write watch asked on a thread of its own, beside the
   submission's planning) against without: aims at the 8.2 %.
4. **hot**: `VICTORY_PASSES_HOT=0` against the play profile's `1` (a benchmark on this processor,
   `wide_tests::submission_wake`, found `1` slower with every core busy: p99 9.1 ms against 4.9).
5. Then the older steps: the in-run A/B of the refresh changes, hardware ray tracing, the
   debug-layer run, Series S against Series X.

All of them are one prepared script, `bench/measure-next.sh` in the work folder (one game at a time,
each started only when the user says so; it waits for the last game to exit and 20 GB of RAM).

The previous status (2026-11-24: milestones A to E, about 1 fps in the world) is in this file's git
history.

Reports: [docs/research](docs/research), [docs/REVERSE_ENGINEERING.md](docs/REVERSE_ENGINEERING.md),
[docs/PERFORMANCE.md](docs/PERFORMANCE.md), [docs/KNOWN_ISSUES.md](docs/KNOWN_ISSUES.md).
