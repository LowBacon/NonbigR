# Performance

[← README](../README.md) · [GPU memory](GPU_MEMORY.md) · [Full run log](PERFORMANCE_OPTIMIZATION.md)

This page gives the latest same-route benchmark, newer indicative readings, how they were taken, and
what limits the frame rate. Every run, including the ones that didn't help, is in
[PERFORMANCE_OPTIMIZATION.md](PERFORMANCE_OPTIMIZATION.md).


## 2026-12-09: a three-hour session at a 60 cap that slows as the card's memory fills (runtime `b64c915`)

The owner's own play, 19:27 to 22:35 UTC (3 hours 8 minutes). Settings: a 60 fps
cap, DLSS Quality at 2560x1440, frame generation (DLSS) 2x, reflections and ray-tracing structures at
medium, `list_threads = auto`. The monitor runs at 60 Hz. Figures are from `tools/frame_report.py`
on the session's log, five-second samples, menus and loading left out (under 2,000 draws a frame).
All the fps below are **the game's own frames**. This build does not log the frames frame generation
adds, so no shown frame rate is claimed here.

| | First 17 minutes of the world | 20:30 UTC to the end (about 2 hours) | Whole session |
|---|---:|---:|---:|
| Native fps, median (mean) | 36.2 (35.3) | 24.8 (25.1) | 26.1 (26.8) |
| 5th percentile of 5-s samples | 28.3 | 18.3 | 18.5 |
| Frame time median / P95 / P99 (ms, median of the windows) | 27.4 / 34.3 / 37.8 | 39.5 / 50.2 / 64.2 | 37.4 / 47.4 / 59.6 |
| Frames over 100 ms | 2 | 847 | 900 |
| Draws a frame, median | 2,984 | 6,006 | 5,442 |
| Card busy (the runtime's count) | 100 % | 97 % | 98 % |
| Card memory, the most in use / the system's budget | 9.0 / 10.6-11.2 GB | 11.1 / 10.7-11.1 GB | 11.1 / 10.2-11.2 GB |

The session tally: 31.8 fps on average with the menus, 1 % low 10.2 fps (97.8 ms), 0.1 % low 5.1
fps (196 ms), longest frame 1.94 s. Reflex never had to hold a frame (0.01 ms of sleeps).

- **At these settings the card is the limit, not the CPU.** The card was 97-100 % busy at every
  band of draws, and the runtime's preparing time (4-15 ms) stayed well under the frame time (27-50
  ms). This is unlike 2026-12-08, where the CPU limited a 30 cap at the lowest ray tracing.
- **The later scenes are heavier, but that is not all of it.** At the same 2,000 to 6,000 draws a
  frame, the game made 36-38 fps in the first 20 minutes, 31-35 to minute 60, and 25-32 from then on.
  From minute 60 the card's memory in use sat at the system's budget (10.6-11.1 GB against
  10.7-11.0 GB) for two hours. Past its budget the system moves memory to the PC's, and the card reads
  it from there.
- **The card was busy but drawing little power.** From 22:45 local, an `nvidia-smi` sample every 5 s
  next to the log read 100 % busy at 117-155 W of the card's 285 W limit, at its full 2,775 MHz clock,
  with no heat or power limit active. The frame rate followed the power (r = 0.60 over 104 paired
  samples): the slowest stretches (17-21 fps) drew 117-125 W. A card short of compute would draw near
  its limit, so this fits a card waiting on memory.
- **What was ruled out:** pipelines (about 89,600 made at the start, about 100 more in three hours,
  none dropped), the CPU's memory (9.4 GB of 32 GB free), and the card's heat and power limits.

This is a strong lead and not yet proof, because the route changed through the session. Runtime
`0622818` (built and tested the same night, not yet played) adds what decides it:
- a line every 5 minutes, and at once when the card passes its budget, that splits the runtime's
  card memory by pool;
- the frames frame generation shows next to the game's own;
- with `card_times = yes`, how long each queue of the card waits for the other.

`b7db769` carries larp #3700 (popgirl993), which removes a walk of every free piece of every full
texture heap, done twice when the card is over its memory target. The next comparison is
`stream_budget = default` against a lower budget (5000 MB, about 1.2 GB under the game's 6,236) on
the same save, both for longer than an hour.

### The first 15 minutes on `0622818` (2026-12-09, 22:49-23:04 UTC, a new game)

The owner played a new game from the start (saves moved aside) at the same settings, with
`card_times = yes`, until they closed the window. Their words: the cutscenes work and load in time,
the frame rate is good but sits at 28-30 rather than a steady 30, and it drops when a cutscene changes.

| | World minutes 0-10 | Minutes 10-14 |
|---|---:|---:|
| The game's own fps (median of 5-s windows, world) | 29.05 | 18.9 |
| The same at 2,000-6,000 draws a frame | 30.9 | 21.8 |
| Card busy (median) | 98 % | 90 % |
| Card memory at most; the system's budget at its lowest | 11,110; 10,617 MB | 11,354; 10,852 MB |

- **Over the budget the game slows down hard.** The runtime's card memory grew by about 1.4 GB in the
  last minutes (geometry pieces +540 MB, streamed textures +433 MB, ray tracing +214 MB) and passed
  the budget 18 times from 23:00 on. By how full the card's memory was in each 5-s window at
  2,000-6,000 draws: under 95 % of the budget 32.1 fps (49 windows), 95-99 % 28.9 fps (36), over the
  budget 15.2 fps (7). Last night's three hours: 31.9, 26.5 and 26.4 fps. The scenes differ between
  the bands, so this is not proof, but both nights point the same way.
- **The card is the limit in ordinary play.** It is busy 97-98 % of the time; it works 29.5 ms of a
  world frame. Of that, frame generation is 2.2 ms, DLSS upscaling 1.0, the gaps between lists 4.3
  (2.6 of them the card waiting for the game's next submission), and `card_times`' own timestamp
  reads 0.8 ms (off when `card_times = no`).
- **The drops at cutscene changes are the game itself pausing.** In each of the 21 windows of the
  first 9 minutes with a frame over 120 ms, the card stood idle because the game had sent nothing
  (one 447 ms gap at 22:58:17). The game's calls into the runtime were short in those windows, and
  hardly any pipeline was made during play (3-15 a minute). What the game's threads did in those
  pauses is what the profiler's DURING LONG FRAMES view (runtime `3f66e38`) answers, with
  `cpu_profile = yes`.
- **What followed the same day:** runtime `7f3c442` takes a level of texture detail off while the
  card stays over its budget (after MiniXS #500), and gives it back with room. MiniXS's own formula
  for the stream budget gives this card about 4,980 MB at 1440p with ray tracing, near the 5,000 MB
  proposed above.

### Opening cache files costs 3.4 ms each with real-time antivirus on (2026-12-10)

Measured on the test PC (SATA SSD, Windows Defender real-time protection on), on the play folder's
own `cache\shaders` (77,909 files, about 46 KB each), 1,500 files picked at random:

| | Per file |
|---|---:|
| First open, no read | 3,406 us |
| Read after that open | 156 us |
| The same file opened again | 46 us |

The cost is the first open, not the bytes: the scan each file gets when it is opened. In the
2026-12-10 session the runtime opened 19,932 cached shaders and 7,877 pipeline blobs at the start
(about 95 s of thread time of the 166 s logged as translating), and the CPU profile's long frames
had the pipeline workers 32.6 % of their time in `NtCreateFile`.

**This is the start, not play.** The same log has all 89,628 pipelines made 32 s after the swap
chain (17:13:13 to 17:13:45 UTC); after that the game asked for 1 to 8 new ones a minute, and 10
draws in the whole session came late. Faster opens shorten the loading at the start; they do not
raise fps or remove stutter in play.

What the runtime does since `72a686c` (`NONBIGR_SHADER_PACK`, default on): the shader cache is one
pack file (`pack.dat` with `pack.idx`), opened once, entries read by offset (0.02 to 0.04 ms each
in the measurement above). Shaders cached as files by earlier runs are read once and put in the
pack. Not measured in game yet. The pipeline blobs (7,877 opens) are still a file each.

What else helps, without touching the runtime: excluding the runtime's own cache folder (only
shaders and pipelines it wrote itself) from real-time scanning, in an administrator PowerShell:
`Add-MpPreference -ExclusionPath '<play folder>\cache'`. That is a security setting each player
decides on.

### `7f3c442` with `stream_budget = 5000` at a 1968x1104 render (2026-12-10, 17:13-17:25 UTC)

DLSS ultra quality (1968x1104, a third more pixels than quality's 1707x960), sharpening 0.3, frame
generation 2x, reflections and BVH medium, 60 cap. 112 five-second windows in the world:

| Draws a frame | Windows | Median fps | Lowest |
|---|---:|---:|---:|
| under 2,000 | 15 | 39.4 | 34.6 |
| 2,000-4,000 | 23 | 28.1 | 19.4 |
| 4,000-6,000 | 42 | 26.8 | 23.1 |
| 6,000-8,000 | 26 | 25.6 | 20.9 |
| 8,000-10,000 | 6 | 22.8 | 16.1 |

- The card's memory peaked at 93 % of its budget; none of the windows was over it (18 times over in
  the session before, at the title's 6,236 MB stream budget).
- Median 27.1 fps against 27.6 the night before at 1707x960: about the same frame rate for a third
  more pixels, with memory held under the budget.
- 41 long frames (11 s past their first 100 ms): the title's main thread waited on its own events
  (61 %) or slept in a loop (32 %); the pipeline workers were busy but no draw waited for them.
- 30 fps at every moment is **not** reached on this card at these settings: the heavy scenes are
  card-bound. Runtime `2863fc5` takes GPU and submit-thread work off (ray-tracing counters in the
  card's memory, textures made off the submitting thread); not yet measured.

## 2026-12-08: where a heavy scene's time goes (story save, runtime `b6144ea`)

The owner's own play on the story save, 56 minutes, RT at its lowest, DLSS balanced (1488x832 to
2560x1440). Frame generation was off for the first 42 minutes and on (2x) after. Five-second
samples, grouped by draws a frame so busy and quiet places compare fairly:

| Draws a frame | fps, frame generation off | fps, frame generation on (the title's own frames) |
|---|---|---|
| 4,000 | 35.3 (45 samples) | 24.1 (5) |
| 5,000 | 29.5 (32) | 24.6 (30) |
| 7,000 | 25.7 (73) | 21.5 (43) |
| 8,000 | 24.5 (73) | 20.4 (22) |
| 10,000 | 24.4 (61) | 17.2 (9) |

- **The frame rate follows the number of draws.** Under 5,000 draws it is 30 to 38; at 8,000 to
  10,000 it is 23 to 25.
- **The CPU is the limit, not the card.** Reflex never had to hold a frame back (0.0 ms of sleeps
  in every line), and the card was 65 to 88 % busy.
- **Frame generation costs the title 15 to 30 % of its own frames on this CPU.** The generated
  frames come on top, but the game itself runs slower and the dips go deeper.
- **Hitches:** 41 of about 670 five-second lines had a frame over 100 ms (longest 462 ms). The
  card's memory was at 10.1 to 10.2 GB of a 10.8 to 11.0 GB budget the whole time.

Where the CPU went, measured from outside the process (thread cycle counts and 175,000 samples of
every thread over 12 s, at 7,000 draws): 12.0 cores busy of the 16 threads, on 8 physical cores.

| Who | Cores |
|---|---|
| The game's own code (job workers, about 7 threads at 0.4 each, plus the audio thread at 0.8 to 0.9) | most of it |
| Going to sleep and waking between jobs (samples inside wait calls on threads that were busy by their cycle count) | a large share of the workers' time |
| NVIDIA's driver (`nvwgf2umx`) | about 0.4 |
| NVIDIA's shader compiler (`nvgpucomp64`), in bursts | up to 0.9, idle between bursts |
| The runtime: draw binding and descriptor staging | about 0.35 |
| The runtime: audio (convolution reverb and Opus decoding, on the game's audio thread) | about 0.13 |

The runtime's own work is under a tenth of the total, so no change inside it alone can lift the
heavy scenes to 30. What lowers the game's work is fewer draws: the title's *Object detail
distance* (`object_detail_distance`, F1, applies at once) is the setting to measure next.

### The runtime's draw binding, reworked after this profile (`3d22e6a`, offline only)

The largest single part of the runtime's 0.35 cores was the heap pass in `State::bind` (208 of its
707 samples): at every bind it tested each watched range of the bound heaps against each range the
title had changed. The watched ranges are now also kept in start order: a few changes look up only
the starts that can reach them, many changes walk both lists together. Release build, the test PC,
µs per pass:

| Watched ranges | Changed ranges | Before | After |
|---|---|---|---|
| 6,400 | 4 | 26.5 | 0.5 |
| 6,400 | 9,594 | 222 | 99.6 |
| 20,000 | 4 | 110.9 | 0.2 |
| 20,000 | 9,584 | 834 | 315 |
| 80,000 | 4 | 588.8 | 0.6 |
| 80,000 | 64 | 635 | 27.8 |
| 80,000 | 996 | 1,200 | 352 |
| 80,000 | 9,586 | 3,272 | 1,624 |

A randomized test (400 rounds) checks that both ways find the same ranges. Not yet measured in
game: by the profile above this can give back at most part of the runtime's 0.35 cores, and the
game's own work still decides the heavy scenes.

### What the latest logs add (2026-12-08, all saved session logs of the day)

- **Start, warm cache** (runtime `ec1f632`, a two-minute run at the menu): the 88,663 pipelines of
  earlier runs were queued in 1.3 s and made in about 25 s (84,974 waiting at the first 5-second line,
  none 20 s later; 1,482 a second over the minute). 8 of the run's 10 frames over 100 ms fell in those
  25 s; the other two (203 and 244 ms) at screen changes with one draw a frame. At the menu the frame
  rate then held at the 60 cap (59.6-60.0).
- **The new figures work in game**: the 5-second line counted frames over 33.3, 50 and 100 ms, and the
  minute line gave "3,437 frames, 56.6 fps on average; 1% low 7.9 fps (126.5 ms), 0.1% low 1.6 fps
  (630.8 ms), longest 992 ms". The lows there are the start's: for a play figure, skip the first
  minute (`tools/play-bench.ps1 -SkipSeconds`).
- **No device removal** in any session of the day at the 2048 MiB shader heap (about 75 minutes of
  play, 45 standing); `0x887A0005` is closed.
- **Indirect executions dropped**: two in the 37-minute story session (one per signature, a mesh
  dispatch and an indexed draw), none in the others: too rare to show in the frame figures.
- **Warnings left as they are**: the title's view heap is larger than the 1,000,000 views an NVIDIA heap
  takes (slots past 606,782 read a null view; the warning for a slot actually used past it never
  fired); "a wait for a memory value was not met at a present" (10 at the menu, the queue runs on).

### The A/B of `f37bcd9` and `ec1f632` that did not finish (2026-12-08, evening)

Four alternating `tools/play-bench.ps1` runs were started on copies of the story save; the owner
asked for the game closed during the second, so there is no A/B figure. What the first run
(`f37bcd9`) still shows:

- **Its figures do not count**: the F1 menu was used during the measured window (its picture shows
  the menu open, *Reflection quality* changed). Median 29.5 fps at about 6,100 draws; outside the
  stalls below, 30.8-31.4 fps at 6,500 draws, the card 90-91 % busy.
- **A setting that "resets" costs a 1-4 s freeze each time it changes**: the upscaler went the title's
  own, DLSS, FSR, DLSS in 45 s, and each change made the title rebuild its renderer: frames of 3.6 s
  (to FSR), 1.1 s (back to DLSS) and 2.9 s (the *Reflection quality* change, DLSS made again). Making
  the DLSS feature itself took 0.8 s of each; the rest is the title's own rebuild. Not a cost of play:
  only of changing such a setting.
- **After *Reflection quality* high** (the menu's *Untested* page) the runtime logged 35 errors that a
  read of title memory met a buffer the GPU owns (`regions`), none before the menu changes began and none in any
  other session of the day: that setting stays untested.
- **The submitting thread mostly waits**: in the 175,000-sample profile it is busy 0.36 of a core,
  most of it in Windows and the NVIDIA driver; the runtime's own work there (copies of title memory,
  the copy plan) is about a tenth of it. The frame line's "ms preparing" counts the driver's and
  Windows' time in that path too.
- **The bench stopped after each complete run** before writing its result (a PowerShell error);
  fixed in `tools/play-bench.ps1`. Run it with nobody at the PC: an input changes what is measured.


### The second A/B of `f37bcd9` and `ec1f632`, hands off (2026-12-08, evening)

Planned as four alternating `tools/play-bench.ps1` runs on copies of the story save, then a
10-minute run at the game's own ray-tracing settings. The owner stopped it after the second run,
so each build has one run and there is no ray-tracing run. Nobody touched the PC during the two
runs; both finished with no error in their logs.

| Build | Median fps | Draws | ms preparing | p99 frame | Longest | Frames over 50 / 100 ms | VRAM |
|---|---|---|---|---|---|---|---|
| `f37bcd9` | 22.9 | 8,875 | 11.45 | 54.2 ms | 449.6 ms | 405 / 2 | 8,370 MB |
| `ec1f632` | 26.75 | 6,722 | 7.3 | 48.6 ms | 79.5 ms | 255 / 0 | 8,260 MB |

- **No A/B figure**: the `f37bcd9` run drew 32 % more per frame, so the two saw different scenes
  (the story save's world does not come up the same way each start). With one run each the gap
  is the scene, not shown to be the build. Calling `f37bcd9` slower, or faster, would be a guess.
- **Per draw** the preparing time was 1.29 µs (`f37bcd9`) and 1.09 µs (`ec1f632`); that time
  counts the NVIDIA driver's and Windows' work in the submit path too, and it is one run each.
- **The 449.6 ms frame** of the `f37bcd9` run is one frame in the measured window. The runtime's
  line for the whole session, start and loading included: `f37bcd9` 30.4 fps mean, 1 % low 7.2,
  longest 1,827 ms; `ec1f632` 37.8 fps mean, 1 % low 9.5, longest 1,810 ms. Those count the
  menus and loading too, so they compare no better than the table.

## 2026-12-07: ray tracing at its lowest, the owner's play

Same runtime, PC and DLSS as below; the title's ray-tracing settings at the lowest they go
(`rt_directional_shadows = low`, `rt_local_shadows = low`, `rt_lod_light_shadows = off`,
`rt_dynamic_shadows = off`, `bvh_quality = low`; sun and local RT shadows have no off). 40
five-second samples with the world drawn. Not the same route as the run below: the closest
like-for-like is samples of the same draw count.

| What | RT at the title's default (below) | RT at its lowest |
|---|---|---|
| fps, median of all world samples | 21.9 (37 samples) | 30.0 (40 samples) |
| fps, mean of samples with 4,000 to 5,500 draws a frame | 23.4 (10 samples) | 29.3 (13 samples) |
| Card busy, mean | 84 to 94 % in most samples | 75 % |
| Lowest sample | 8.3 | 10.2 (while the world loaded) |

At the same draw count the frame rate went up by about a quarter. 30 fps is the median of this
play, not a floor: samples at 4,000 to 5,300 draws were 26.5 to 31.8.

## 2026-12-07: first measured play on NonbigR's runtime

Runtime `c415aa5`, the owner's own play (no fixed route), right after the first compile
finished. 2560x1440 output, DLSS at 1488x832 (preset M) with NIS sharpening, hardware ray
tracing on, 60 fps cap, Series X profile. RTX 4070 Ti, driver 621.40, Ryzen 7 5800X3D, 32 GB.
37 five-second samples with the world drawn (over 100 draws a frame), from `logs/play.log.err`:

| What | Measured |
|---|---|
| fps, median of the samples | 21.9 (mean 20.8; lowest sample 8.3, highest 39.2) |
| fps in the steadier stretches (about 5,000 draws a frame) | 24 to 27 |
| fps in the heaviest scenes (10,000 to 12,000 draws a frame) | 17.5 to 20.7 |
| Card busy | 84 to 94 % in most samples: the frame rate is bound by the GPU |
| CPU preparing per frame | 4 to 9 ms (46 ms in one sample while the world loaded) |
| Times between presents, one 100-frame stretch | median 49.3 ms, 99th percentile 72.3 ms |
| Longest single stall | 2,424.7 ms once (another stretch: 99th percentile 295 ms) |
| Process memory | 11.2 GB private and resident |

Not a same-route comparison with 0.5.0's runtime (about 17 fps in the owner's play), so no gain
is claimed. 30 fps is not reached in this play. With the card this busy, the next measurements
are A/B runs of ray tracing off and a lower DLSS input, each on the same stretch.

## 2026-12-07: where the first start's shader compile goes (NonbigR's runtime)

Runtime `c415aa5` (0.6.0's runtime), RTX 4070 Ti, driver 621.40, Ryzen 7
5800X3D, 32 GB. Measured, not estimated:

| What | Measured |
|---|---|
| Translating every shader program of `shaders.rpf` to DXIL, offline (`translate --jobs 12`) | 26,084 programs in 2 min 48 s (about 155 a second) |
| One pipeline per shader through the driver, offline (`translate --pipelines --jobs 12`) | not done after 18 min 34 s (stopped): under 25 a second |
| In game, CPU by thread priority over 40 s | the 12 compile workers (below normal) 11.1 cores; everything else under 2.6 |
| In game, one minute of the new pace line | 1,690 pipelines finished (28 a second); workers 726 thread-s, of which the driver 701 (97 %), the translator 18 (2.5 %) |
| In game, a start with compiled pipelines on disk | 60,775 finished in the first minute (loaded from the cache) |

So the first start is bound by NVIDIA's compiler, not by NonbigR's translator, and not by the
game's threads starving the workers. It is paid once per runtime build and driver: compiled
pipelines are kept on disk (`cache/pipelines/blobs-windows-v1-<build>-<driver>-plain`) and
later starts load them. Earlier in the same queue the pace was about 1.4 a second (the heaviest
pipelines came first).

What was changed for it:
- `wait_at_menu = no` in the play folder's `options.ini` (runtime `d4eb3f5`): the game no
  longer holds its input until every pipeline is made; the compile goes on beside it and a draw
  whose pipeline is not made yet makes it on its own thread.
- The pace line (runtime `c415aa5`), once a minute in `logs/play.log.err` while pipelines
  wait: `pipelines: pace over the last minute finished=… per_s=… translating_thread_s=…
  driver_compiling_thread_s=… workers_thread_s=…`.

Not done, and why: the driver's own compile time can only shrink with less work handed to it
(smaller DXIL from the translator, or fewer pipelines compiled ahead of need); neither is
measured yet, so neither is claimed.

## 2026-12-01: hands-free A/B of the memory and residency switches

Ten runs of `tools/bench.sh`, nobody at the PC. Each run:
- starts the game with the copied test save, presses Enter until the world draws, and walks
  the same route;
- measures 180 s of world, then closes the game.

Settings: 0.4.4 runtime, ray tracing off, DLSS balanced, frame generation off, Series X
profile unless noted. RTX 4070 Ti, Ryzen 7 5800X3D, 32 GB. Results are in
`bench/runs/<label>-<time>/result.json` of the work folder; fps is the median of the runtime's
5-second averages.

| Run | Switches | fps median | Frames over 100 ms | Longest frame | Memory committed | VRAM |
|---|---|---|---|---|---|---|
| base4 / base5 / base6 | none | 15.6 / 15.7 / 16.8 | 47 / 27 / 34 | 386 / 293 / 272 ms | 27.4 / 27.0 / 28.1 GB | 9.4 / 9.3 / 9.4 GB |
| later | `VICTORY_RESIDENT_LATER=1` (EnqueueMakeResident, no wait where memory is made) | 16.7 | 37 | 232 ms | 27.6 GB | 9.3 GB |
| wcnoback | `VICTORY_WC_NO_BACK=1` (no copy-back of write-combined memory) | 15.3 | 53 | 1,272 ms | 27.5 GB | 9.4 GB |
| wcbar | that + `VICTORY_WC_BAR=1` (one copy in CPU-mapped card memory, ReBAR) | 16.8 | 27 | 194 ms | 27.0 GB | 9.3 GB |
| seriess | `--series-s` | 16.4 | 15 | 144 ms | 23.9 GB | 8.4 GB |
| combo | later + wcnoback + wcbar | 16.4 | 43 | 210 ms | 27.6 GB | 9.3 GB |
| combos | the same on Series S | 15.9 | 77 | 455 ms | 24.0 GB | 8.2 GB |

**Caveat, found after these runs:** the game autosaved into the test save folder, so each run
started where the previous one had stopped. Place, time of day and weather drifted between runs:
a later baseline on the same build read 19.4 fps. The table compares runs from different
places. The bench now starts every run from one frozen save (`data-bench-base`), and the switches
are measured again that way.

What it said, with that caveat:
- **No switch is a measured fps gain.** The three baselines span 15.6 to 16.8 fps, and every
  switch lands inside that spread. Switches that do not add up cannot reach 30 fps.
- **Series S uses about 3.5 GB less memory and 1 GB less video memory**, every time. Its
  stutter count varied between runs (15, then 77 frames over 100 ms).
- **`VICTORY_WC_BAR=1` alone does nothing.** It applies only with `VICTORY_WC_NO_BACK=1`;
  earlier "WC_BAR" readings measured the baseline.
- **The limit is still the submitting thread's preparation: about 50 ms of a 60–64 ms frame.**
  It breaks down as:
  - copies of title memory into card memory: about 27 ms, 77–85 MB a frame;
  - copy-back on another thread: 16–19 ms.
  The way to 30 fps is less of that work per frame, not a switch. Next, from the research into
  other emulators (Xenia, shadPS4, Ryujinx): upload a range only when a draw needs it, and copy
  back only what the CPU reads.

## 2026-11-30: NonbigR 0.4.3 in game (first measurement of 0.4.x)

RTX 4070 Ti, Ryzen 7 5800X3D, 32 GB. Runtime VIctory-NVIDIA `e1251c31` + NonbigR's patch, through
`play`; copied test saves. The player's F1 choices for this session: DLSS Balanced, the game's own ray
tracing (structure builder) **on**, frame generation and MFG **off**.

| Measure | Result |
|---|---|
| Preload before the first start | every shader and all 76,595 recorded pipelines, 26.3 min, once |
| World frame rate (seconds with 1,000+ draws) | **10.9 fps median**, p10 2.1, p90 12.8 (60 seconds); the player saw about 10 indoors, 12 outdoors |
| Where a frame goes (78 ms typical) | 51-57 ms preparing on the CPU (23-28 ms copying about 60 MB of title memory to the card), 17-20 ms copying back (3 MB), **1-9 ms on the card** |
| Worst seconds (0.2-0.9 fps) | 400-500 pipelines being made at that moment: ray tracing was switched on after the preload, so its shaders were translated mid-game. Fixed in 0.4.4 (a new preload for the new settings) |
| Copies per frame | 33.8 MB sent up in about 10,600 ranges; 2,041 pieces compared on the card, 426 fetched back (16.4 MB), 7.8 extra waits (6.6 ms) |

**Reading.** With ray tracing on and frame generation off this is close to 0.2.0's 14.2 fps
(ray tracing off, frame generation on): ray tracing costs little here because the card is idle most
of each frame. The card is idle most of each frame: 30 fps needs the CPU-side copy work (sending title
memory to the card and bringing results back) cut by more than half. The picture with the game's
compute ray tracing on was grainy and dark; with it off the runtime's light estimate is used.


## Test system

| | |
|---|---|
| GPU | NVIDIA GeForce RTX 4070 Ti, 12 GB |
| CPU | AMD Ryzen 7 5800X3D (8 cores, 16 threads) |
| Memory | 32 GB |
| OS | Windows 11 |
| Game | Xbox Series build v1.0.2.1, the tester's own copy |

## Latest same-route benchmark (2026-11-27)

This is still the latest same-route, back-to-back benchmark. It was taken on the VIctory-NVIDIA
`9d6300fa` base. The runtime has since moved to VIctory-NVIDIA `df2daafe`; a same-route benchmark of
that build is not yet measured (see the indicative readings below).

The method:
- the same scripted route through the open world, with both runtimes back to back;
- shader caches warmed and pipelines made beforehand, so neither run was compiling;
- the game draws at 2560×1440 (Series X profile) and its own temporal upscaler outputs 3840×2160;
- frame rates come from the runtime's per-second frame line.

| Runtime | Median fps | Best second | 10th percentile | Median frame time | Graphics memory at the end |
|---|---:|---:|---:|---:|---:|
| Earlier runtime: NonbigR on victory-gta6 (now *Classic*) | 5.8 | 7.4 | 1.9 | 174 ms | 9.2 GB |
| **VIctory-NVIDIA `9d6300fa` (the default at the time)** | **14.2** | **18.0** | **3.5** | **70 ms** | **5.6 GB** |

What the numbers mean:

- **Median fps** is the middle value of the per-second readings: half the seconds were faster, half
  slower. Unlike an average, it isn't skewed by loading stalls.
- **10th percentile** is the speed the slowest tenth of the seconds stayed under. It is the closest
  measure we have to the "1 % low" figures many benchmarks report. True 1 % lows were **not
  measured**, because they need per-frame timings, and the runtime logs once a second.
- **Median frame time** is how long a typical frame took. 70 ms is about 14 frames a second; 33 ms
  would be 30.
- **Graphics memory** is what the runtime held at the end of the route. Most of it is a texture
  cache, not a leak (see [GPU_MEMORY.md](GPU_MEMORY.md)).

Menus, videos and the boot sequence run at the game's own cap of 30 fps on both runtimes. Average
fps wasn't recorded separately. The tester described the new runtime as "a stable 15 fps" in play.

## Indicative readings on the merged build (2026-11-28)

**These are not a same-route benchmark.** They come from ordinary play sessions on the test PC, on
different routes and settings, not back to back. Use them as indicative only. The 2026-11-27 table
above remains the latest same-route benchmark.

"Merged build" means NonbigR's patch on VIctory-NVIDIA `df2daafe`.

| Build | Where | Settings | Reading |
|---|---|---|---|
| Upstream VIctory-NVIDIA `df2daafe`, downloaded, without NonbigR | The open world, the tester's own session, 441 world seconds | DLSS on, frame generation on | Median 13.2 fps; 10th percentile 10.2; 90th percentile 16.6 |
| Merged build | An interior, while pipelines were still being made (about 290 draws a frame skipped) | — | 17.3–17.9 fps per-second readings |
| Merged build | The same interior, read from the F3 panel | Frame generation off | 12.8 fps, 77.9 ms frame, longest frame 103 ms |

Notes:

- The tester remembered about 20 fps on the upstream build. That was the best moments; the median was
  13.2.
- In the interior reading, draws were skipped while their pipelines were made. A skipped draw costs
  nothing, so those readings are likely higher than the same place with every draw.
- The 30 fps target in the world is **not reached**.

### F3 panel: where the frame went

Merged build, the interior above, frame generation off:

| Item | Per frame |
|---|---:|
| Frame time | 77.9 ms (12.8 fps); longest 103 ms |
| Runtime's submitting thread, busy | 65.7 ms |
| GPU, busy | 37.5 ms |
| GPU, idle waiting for the runtime | 35.6 ms |
| Copying back what the GPU wrote | 16.5 ms |
| Graphics memory | 7.7 of 11.0 GB, plus 6.0 GB shared (system memory) |
| System memory (RAM) | 23.1 GB |

What it means:

- The GPU was idle for 35.6 ms of each frame, almost as long as it was busy (37.5 ms). It was waiting
  for the runtime.
- The runtime's submitting thread was busy 65.7 ms of the 77.9 ms frame. Copying back what the GPU
  wrote took 16.5 ms a frame.
- So the frame rate is **limited on the CPU side**: preparing title memory for the GPU and copying it
  back. It is not limited by the GPU. This is the same shape as the earlier breakdown below.
- Settings that only lower GPU work (DLSS, a lower resolution) are unlikely to remove this limit, because
  the GPU is already waiting; not yet measured.
- 6.0 GB more was held in shared (system) memory, beyond the 7.7 GB on the card. See
  [GPU_MEMORY.md](GPU_MEMORY.md).

### Frame generation

- On an RTX 4070 Ti, DLSS Frame Generation runs at 2x. The runtime reports
  "MORE THAN 2X NEEDS AN RTX 50 CARD".
- With 6x through the MFG Unlocker (someone else's MIT mod, off by default), the tester saw 80–100+
  fps shown. Cars looked and handled oddly while driving.
- Frame generation makes extra frames between the game's real frames. It **shows** more frames; it
  does not raise the game's own rate. The game still updates at its own rate (about 13 fps in these
  sessions), so it does not respond faster.
- Generated frames guess the motion between two real frames. With few real frames and fast motion,
  such as driving, the guesses are often wrong. This is the likely reason cars looked odd at 6x.
- Frame generation also takes 1.5–2 GB of graphics memory. The runtime then caps textures at 80 %,
  which can leave textures black or late.

## Measured, estimated and targeted

| Kind | Figure |
|---|---|
| **Measured** | 14.2 fps median in the world, 18.0 best, 70 ms median frame, 5.6 GB graphics memory (`9d6300fa` build, 2026-11-27 table above) |
| **Measured** | 30 fps in menus and videos (`9d6300fa` build and the earlier runtime; not yet re-checked on `df2daafe`) |
| **Indicative** | 2026-11-28 readings on the upstream `df2daafe` build and the merged build (section above); not a same-route benchmark |
| **Not yet measured** | A same-route benchmark of the merged `df2daafe` build, with and without DLSS and frame generation; the launcher's Performance preset (upstream measured its worker-pool and placed-order tuning at +22–29 % in heavy scenes on an RTX 4070 SUPER; NonbigR has not measured it); the launcher's Balanced and Low memory modes; the 30/60 frame caps; FSR 3.1 on the new runtime |
| **Target** | 30 fps in the world, the game's own frame rate on console; not reached |

## Where a frame's time goes

A detailed breakdown was taken on the **earlier** runtime, with frames of about 150 ms. The new runtime
copies memory faster, but the shape is the same (the 2026-11-28 F3 panel reading above shows it on the
merged build):

| Thread | Time per frame | Doing what |
|---|---|---|
| Game's render thread | 110–140 ms | Mostly **waiting** inside its present call for the runtime |
| Runtime's submitting thread | 140–160 ms | Finding changed title memory (25–42 ms), copying it to the card (30–80 ms), refreshing views (17–24 ms), hashing copies (15–18 ms) |
| GPU | ~91 ms busy | 59 ms the game's own work, ~31 ms the runtime's hashing and comparing; idle ~45 ms waiting |

**The frame rate is limited by the CPU side of the runtime**, keeping two memories in step where a
console has one, and not by the GPU. About 100 MB a frame that shaders write is also copied back into
title memory. This is why the fastest gains so far came from faster copies (foxhound's) and fewer
copies, rather than from GPU settings.

## Other limits seen in the logs

| Limit | Effect | Status |
|---|---|---|
| Textures rewritten in place | Uploaded again up to 16 frames late: blurry or wrong-coloured surfaces | Investigating |
| Descriptor heap cap (1,000,000 views) | Views past it read an empty slot | Investigating; needs view remapping |
| First use of a pipeline | On the merged build, draws are skipped (not drawn) until their pipelines are made; 88,782 pipelines recorded | INITIALIZE's pipeline step (`victory warm`) makes the recorded ones ahead of time, about 35 minutes with the game closed |
| Temporal upscaler at low fps | Soft hair and faces | Needs a higher frame rate |
| Graphics memory full | Black or late textures; about 79,500 "no room" messages in one session with frame generation on | Frame generation takes 1.5–2 GB; the runtime then caps textures at 80 % |
| Mouth timing | At 70 ms frames, a frame reaches the screen several frames after its mouth shape was chosen | `VICTORY_AUDIO_DELAY_MS` delays the sound to match |

## Reporting a benchmark

Please include:
- your GPU, driver version, CPU and RAM;
- the preset;
- whether DLSS and frame generation were on, and at what multiple;
- whether INITIALIZE had finished, including the pipeline step;
- the route;
- the launcher's **Diagnostics** summary of the run's log.

The per-second frame lines are in the log (`fps`, `ms/frame`), and `tools/victory_logstats.py`
summarizes them.

### Measuring a setting or a build: `tools/play-bench.ps1`

It starts the play folder's game on a copy of its data, presses Enter until the world draws, stands
still for `-WorldSeconds` (240) and measures them after the first `-SkipSeconds` (60). Settings are
changed only in the copy (`-Set object_detail_distance=0.75`). The play folder's `data\` and
`logs\` are never written; it will not start while a game runs. Without `-Yes` it only prints the plan.

```powershell
powershell -File tools\play-bench.ps1 -Label base -Trials 2 -Yes
powershell -File tools\play-bench.ps1 -Label odd075 -Set object_detail_distance=0.75 -Trials 2 -Yes
```

Each run has its own folder (`bench\play\<label>-<time>-t<n>-<id>`) with `run.log`, `bench.log`,
`result.json`, `summary.txt` and pictures; the label's summary gives the median of the complete runs.
Compare labels run in the same sitting, two runs each: differences under about 1 fps are noise.

Lines in the runtime's log that a benchmark reads: the 5-second `fps, ms/frame (... ms preparing
...), N draws/frame`; `times between presents ... 99th, longest; over 33.3 ms, over 50 ms, over 100
ms` (frames that missed 30, 20 and 10 fps in those 5 seconds); and once a minute `frames since the
start: ... 1% low ..., 0.1% low ..., longest ...`.
