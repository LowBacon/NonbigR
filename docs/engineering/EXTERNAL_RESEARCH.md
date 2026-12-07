# External research

[Engineering index](README.md) · read 2026-12-07 through GitHub's API. Figures are each project's
own, on its own hardware; none was measured on NonbigR's test PC.

## Summary

The biggest lever toward 30 fps is not in the launcher. It is the runtime's base: Darner `main` is
**689 commits** ahead of `e6245bf5`, the base of NonbigR's runtime
([patches/nonbigr-runtime](../../patches/nonbigr-runtime/README.md)). Those commits include
measured gains on the CPU-side submission work, which NonbigR's own bench names as the limit (45-61
ms of preparation a frame, [docs/progress.json](../progress.json)). The runtime step that followed
was to move NonbigR's commits onto current Darner (done 2026-12-07, base `8ac9e815`); measuring it
in game waits for the owner's go.

## Darner (`github.com/tyr0nsur/Darner`, GPL-3.0)

A mirror of the official repository, synced every minute. Last push 2026-12-06.

- **Distance:** `e6245bf5...main`: 689 commits ahead, 0 behind, 300 files changed.
- **larp ports** (`docs/larp-port.md`): 14 features taken from larp, each behind a `DARNER_`
  switch, mostly off by default. Among them are a copy queue for the heap feed (`HEAP_FEED`), 6-8
  recording threads (`RECORD_THREADS`), a second direct queue for compute (`COMPUTE_QUEUE`),
  shared command allocators and list reuse, D3D12 Memory Allocator heaps for textures
  (`TEXHEAP`), and skipping descriptor-table fills already up to date (`TABLEFILL`). Pipeline
  release has been on by default since 2026-12-05.
- **Measured in its `docs/findings.md`:**
  - `DARNER_GPU_RO_SKIP=1` (skip uploads of ranges the GPU only reads): median **20.80 → 24.15
    fps (+16.1 %)** at DLSS Performance (CPU-bound), with card upload ranges down 70 % a frame.
    At native 1440p (GPU-bound): 13.70 → 14.50 fps (+5.8 %).
  - Pull requests #666, then #548 + #542: outdoor frame **20.15 → 21.78 → 22.07 fps** (average
    of clean ticks).
- **Method:** its `docs/ab-testing.md` describes alternating runs with per-second frame-time
  lines (median, p95, p99, longest). This is the same kind of A/B as NonbigR's bench.

## larp (`github.com/gamingwithhomie/larp`, GPL-3.0)

"Community enhanced fork" of VIctory (via Darner), about 8,000 stars, last push 2026-12-07.

- Its README reports an RTX 3070 Ti A/B of **+12 % median fps (20.9 → 23.4)** and p95 60.3 →
  48.0 ms. The gain is credited to buffer uploads sent once per submission, AVX2 diffing of
  shadow copies, a lock-free range set, and DirectStorage scratch reuse.
- The seven pull requests named for that gain (#926, #899, #820, #811, #827, #868, #866) are all
  **closed without merge** in larp's own repository. The code reached users through other
  routes, and Darner ported larp's larger features as listed above.
- Decision: **reference only.** Darner already carries the ports behind switches, measured
  against its own code. Taking them through Darner keeps one lineage instead of two.

## universal-modder (`github.com/rehan-remade/universal-modder`, MIT)

Claude skills and tools for modding PC games (recon, asset generation, in-game testing). It
contains no Xbox runtime, D3D12 or launcher code. Its only lesson for NonbigR is process: every
skill ships with references and checked scripts. No adoption.

## Decisions

| Finding | Decision |
|---|---|
| Darner `main` with larp ports and measured submission gains | **adopted** 2026-12-07: NonbigR's commits moved onto `8ac9e815` (15 now), after reading its build scripts and new dependencies ([patches/nonbigr-runtime](../../patches/nonbigr-runtime/README.md)). `GPU_RO_SKIP` turned out to be on by default there already |
| `HEAP_FEED`, `RECORD_THREADS`, `COMPUTE_QUEUE`, `TEXHEAP`, `TABLEFILL` and the other larp ports | **measure** on the test PC, one switch at a time against the rebased runtime's defaults, with the bench's alternating runs ([MEASUREMENT_PLAN.md](MEASUREMENT_PLAN.md)). Not turned on in NonbigR's presets until measured there |
| larp's own code | reference only |
| universal-modder | not adopted |

Nothing here is a NonbigR measurement. 30 fps stays "not reached" until a game run on the test PC
shows it, and game runs wait for the owner's go.
