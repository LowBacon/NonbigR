# In-game measurement plan (toward 30 fps)

[Engineering index](README.md) · written 2026-12-07 · **nothing here runs until the owner says go**

The rebased runtime (Darner `8ac9e815` + NonbigR's commits, [patches/nonbigr-runtime](../../patches/nonbigr-runtime/README.md))
is built and unit-tested only. Whether it is faster than the runtime inside 0.5.0, and which of
Darner's switches help on the test PC, can only be learnt in the game. This is the order of those
runs, so that the owner's go turns into numbers with no guessing.

## Rules

- One game at a time. Nothing else heavy running (no builds, no downloads).
- The saves are copied before the first run. The original game folder and
  `%LOCALAPPDATA%\victory\data` are read only.
- The same build, save, place and settings for every run of a comparison; one setting changed.
- Arms in the order A B B A (Darner's `docs/ab-testing.md`), two rounds: 8 runs per switch.
- Every run ends by itself: `NONBIGR_EXIT_AFTER_WORLD_S=180` (three minutes after the first world
  frame). The first run after a build or a shader-changing switch is a warm-up and is not counted.
- Reported per arm: median fps of the per-second lines, whole-window p99 frame time from the
  per-frame CSV, the number of runs, and any run that stopped early. No figure is rounded up.

## Baseline (A)

The settings of the 2026-12-01 bench, so the numbers compare with NonbigR's last measured runtime
(13.7-20.5 fps median): the frozen save, ray tracing off, DLSS Balanced, frame generation off, no
frame rate cap. The rebased runtime with its own defaults. Already on in those defaults, from
Darner: `GPU_RO_SKIP` (Darner measured 20.80 → 24.15 fps median at DLSS Performance on its PC) and
`PIPELINE_RELEASE`.

Step 0 is the baseline itself against the 0.5.0 runtime (A = 0.5.0, B = rebased), same settings:
it says what the move to current Darner brought before any switch.

## Switches, one at a time (B)

In this order: the first ones act on the submitting thread, which the 2026-12-01 bench named as
the limit (45-61 ms of preparation a frame while the card waited 38-41 ms).

| # | B | Why first | Watch for |
|---|---|---|---|
| 1 | `NONBIGR_RECORD_THREADS=6` (then `8`) | records the frame on more threads | the title's async compute is off with it |
| 2 | `NONBIGR_HEAP_FEED=1` | the heap feed on a copy queue | |
| 3 | `NONBIGR_TABLEFILL=1` (it needs `TABLE_SAME`, which play mode already sets) | skips descriptor-table fills already up to date | marked experimental by Darner |
| 4 | `NONBIGR_SHARED_ALLOCATORS=1` | fewer command allocators | |
| 5 | `NONBIGR_LIST_REUSE=1` | list tables kept over a reset | not measured by Darner either |
| 6 | `NONBIGR_COMPUTE_QUEUE=1` | compute on a second queue | a cut-down port |
| 7 | `NONBIGR_TEXHEAP=1` | textures in D3D12MA heaps | VRAM use |
| 8 | `NONBIGR_TEX_DISCARD=1` | | cases it does not cover (Darner's `texdiscard.rs`) |

Separate runs of one build on one save ranged from 14 to 18 fps on this PC
(ENGINEERING_STATUS.md), so a 1-2 fps change needs many rounds. Where a switch can be flipped inside one run (the runtime's
`--features ab` build, `NONBIGR_AB`, for switches read through `ab::pick`), that in-run A/B is
used first and the separate runs confirm it.

Not in the plan: `INDIRECT_DIRECT` (an unfilled record can run until the display driver is reset)
and `STREAM_ARENA` (Darner: crashes without the texture port).

Each switch that wins over A by more than the spread of A's own runs is then kept on, and the next
switch is measured against that new A. A switch that loses or does not separate from A stays off.

## What would count as 30 fps

The median of the per-second lines at or above 30 in both rounds, with no run that stopped early,
on the baseline's settings. Until such runs exist, the README and the progress board keep saying
30 fps is not reached.
