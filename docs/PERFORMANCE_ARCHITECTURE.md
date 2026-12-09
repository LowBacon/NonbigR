# Performance architecture

2026-12-09. Runtime: NonbigR's own (`patches/nonbigr-runtime-current/`, commit `b64c915` and after).
Hardware: Ryzen 7 5800X3D (8 cores, 16 threads), RTX 4070 Ti 12 GB, 32 GB, Windows 11, a 60 Hz
monitor. Every figure here comes from a runtime log or a test run named beside it. The earlier
runtime's page (victory-gta6, 2026-11-25) is in this file's git history.

## How a frame moves through the runtime

```
the game (native x86-64, in the runtime's process)
  │  D3D12.X calls: command lists, queues, fences, present (nonbigr-gpu list.rs, queue.rs)
  ▼
list calls ─┬─ list_threads off: translated at once, on the game's recording threads
            ├─ list_threads on: written down as words (list/thin.rs), translated by larp-list-N
            └─ list_threads auto: both, one second each every minute; the faster kept (list/thin/adapt.rs)
  ▼
translation (draw.rs State): per draw, the pipeline and root signature (prepare_for), the
  descriptor heaps and root arguments (bind), vertex and index buffers (input_buffers), targets
  (targets_used); host views made once per record (descriptor/stage.rs) → a host D3D12 list
  ▼
the game's ExecuteCommandLists → Host::submit (host.rs, on the game's submitting thread)
  ├─ sweep, the submission lock
  ├─ the fed graphics heap (heapfeed.rs): title memory the game says it wrote, copied to the card
  ├─ host copies of title buffers brought up to date (shadow.rs; who owns what: regions.rs)
  └─ sent ahead, no wait: host queues (queues.rs) GRAPHICS (the game's graphics queue and the
     runtime's own work), COMPUTE (the game's four compute queues), a copy queue
  ▼
landing: nonbigr-relay and nonbigr-land settle flights; nonbigr-late-wait releases held queue work;
  copy-back (copyback.rs): textures the card writes and the game's CPU reads
  ▼
present (queue.rs present) → frame pacing (frame.rs, nonbigr-frame-pacer) → Reflex (reflex.rs:
  the driver holds the game's update thread) → DLSS or FSR upscaling (dlss.rs, the game's
  FidelityFX context answered) → frame generation between the game's frames (dlssfg.rs) → window
```

Beside the frame: pipeline workers (`nonbigr-pipelines-N`, pipeline/make.rs) make host pipelines
from the start and from the list of earlier runs; wide workers (`nonbigr-wide-N`) copy and compare
title memory; the shader cache (`cache_folder`) keeps translated shaders and pipeline blobs.

## What decides the frame rate (measured)

The runtime's 5-second frame line gives the game's own frames a second (generated frames are not
in it), the runtime's CPU time on the game's threads ("preparing", the NVIDIA driver's included),
draws a frame and how much of the time the card had work of ours queued. `tools/frame_report.py`
groups them by draws a frame:

```
python -I tools/frame_report.py logs/play.log.err
python -I tools/frame_report.py old.log new.log      # side by side
```

Session of 2026-12-09 20:32 (runtime `f37bcd9`, 30 cap, frame generation 2x, 149 world samples):

| Draws a frame | Samples | fps | ms preparing | µs per draw | Card busy |
|---|---:|---:|---:|---:|---:|
| 2,000-4,000 | 13 | 30 | 6.8 | 2.04 | 82 % |
| 4,000-6,000 | 51 | 30 | 7.6 | 1.59 | 81 % |
| 6,000-8,000 | 47 | 28.7 | 9.1 | 1.36 | 81 % |
| 8,000-10,000 | 12 | 24.3 | 11.15 | 1.25 | 81 % |
| 10,000 and over | 26 | 22.2 | 12.45 | 1.1 | 80.5 % |

The figures of the 60-cap session that followed (runtime `b64c915`) are in
[PERFORMANCE.md](PERFORMANCE.md).

## The bottlenecks, in order

| # | Where | Evidence | Instrument | Next step |
|---|---|---|---|---|
| 1 | The card, in light and middling scenes at the owner's settings (DLSS Quality, frame generation 2x, reflections and BVH medium) | 60 cap, 2,000-6,000 draws: 33-36 fps with the card 98-100 % busy (PERFORMANCE.md, 2026-12-09) | `card_times = yes` (options.ini): the card's time by render phase, the runtime's own lists and frame generation | Measure where the card's time goes; then one setting at a time (frame generation's output size against the window, DLSS mode) |
| 2 | The CPU, in heavy scenes | Over 8,000 draws the frame rate falls with the draws while the card stays at 79-81 %; preparing grows to 11-18 ms | `cpu_profile = yes` (options.ini): where the runtime's and the game's threads spend their time | Profile a heavy scene; then the per-bind costs (upstream larp #2416, #2606) if the profile shows them |
| 3 | The game's own threads | 2026-12-08 profile: of 12 busy cores, the runtime's own work was under a tenth; the game's job workers and their waits the most | the same | Fewer draws: the game's object detail distance, measured |
| 4 | Hitches | Frames over 100 ms in world play are rare (2 in 735 s on 2026-12-09); a renderer rebuild after a settings change freezes 1-4 s | frame line, frame_report.py | Not a play cost; left as it is |

Frame generation needs its own care: its frames are not the game's. A 60 cap with frame generation
2x asks the card for up to 120 shown frames on a 60 Hz monitor; the frame line, frame_report.py and
this page give the game's own (native) frames only.

## Instruments

| Question | Switch | Output |
|---|---|---|
| Frame rate, frame times, card busy, draws, card memory | always on | the frame lines in `logs/play.log` every 5 s; `tools/frame_report.py` |
| Where the runtime's and the game's threads spend their time | `cpu_profile = yes` (`NONBIGR_PROFILE=1`) | `logs/cpu-profile.txt` every 30 s and at exit, `logs/cpu-profile.folded` for a flame graph |
| Where the card's time goes; where the game's frame waits | `card_times = yes` (`NONBIGR_CARD_TIMES=1`) | lines with the frame line |
| Every zone, live | a `tracy` build (`--features tracy`, `NONBIGR_TRACY_FINE=1`) | the Tracy profiler |
| The whole machine, kernel included | Windows Performance Recorder (`wpr -start CPU -start GPU`, Administrator) | an `.etl` for WPA or `xperf -a profile -detail` |

The CPU profiler is fxceless's sampler from victory-gta6 (GPL-3.0-or-later), ported to the runtime
(`crates/nonbigr-gpu/src/profile.rs`): a thread of its own looks at the submitting, translating and
busiest threads 1,000 times a second, walks their stacks in a copy, and names our code through the
PDB (keep `nonbigr_runtime.pdb` beside `nonbigr-runtime.exe`), the driver and Windows by export,
the game's code as `title+offset`.
