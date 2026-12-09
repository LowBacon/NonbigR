# NonbigR's runtime and its upstream (LarpCity) and larp-amd

[← Performance](PERFORMANCE.md) · [Benchmarks](BENCHMARKS.md) · [Roadmap](OPTIMIZATION_ROADMAP.md) ·
[Credits](../packaging/play/THIRD-PARTY-NOTICES.txt)

2026-12-08. What the upstream project and its AMD fork have that NonbigR's runtime did not, what was
taken, what was not and why. Every change taken keeps its author in the commit and is credited in
[THIRD-PARTY-NOTICES.txt](../packaging/play/THIRD-PARTY-NOTICES.txt).

## How they relate

- **NonbigR's runtime is the upstream source renamed** (base `06c7b85`,
  [patches/nonbigr-runtime-current](../patches/nonbigr-runtime-current)), with NonbigR's own commits
  on top. It is not a separate engine: every upstream module (shader translator, pipeline maker,
  heaps, copy-back, DirectStorage, HLE) is the same code, so "outperforming" upstream means taking
  its good changes quickly, adding NonbigR's own, and keeping out the ones that cost picture or
  stability.
- **Upstream `main` after our base**: two commits on 2026-12-08 (the SSR reciprocal fix and a test
  fix). Both taken (`bf69300`, `5f48898`).
- **Upstream's open pull requests**: about 50 open ones are performance work, none merged or
  reviewed upstream yet. Their authors' measurements are theirs, on their PCs; only what is
  marked "here" was checked on NonbigR's test PC (Ryzen 7 5800X3D, RTX 4070 Ti, driver 621.40).

## What NonbigR's own profile says matters

From the 2026-12-08 profile and logs ([PERFORMANCE.md](PERFORMANCE.md)): the game is CPU-bound by
**its own threads** (about 12 of 16 hardware threads busy at a heavy spot); the runtime's own work
is under a tenth of the CPU; the submitting thread mostly waits on the NVIDIA driver and Windows;
the title's **audio thread is its busiest single thread** (Opus decode and convolution reverb run
inside it). So the changes worth most are those that take work or waiting **off the title's
threads**, not ones that speed up the submit thread alone.

## Taken (runtime `c0d8e33`)

| NonbigR commit | From | What it does | Why it fits NonbigR | Checked here |
|---|---|---|---|---|
| `5713b22`, `353e467` | upstream PR 3859 (Jonas G. Morsch) | The fed graphics heap: title threads write through 8 shards instead of one lock, and copy their bytes with the lock let go; copies keep one global order (a sequence number), and a submission waits for writers still copying. | The title's ~14 recording threads call it thousands of times a frame; they queued on one lock. This is time on the **title's** threads, the measured limit. | 1 new ordering test passes; all tests pass. fps not measured here (no in-game run since). Upstream testers: +6 % fps at a CPU-bound spot (5900X), about 1 ms a frame (i5-13500). |
| `81c6b55` | upstream PR 3858 (Jonas G. Morsch) | The title's Opus decode and DSP convolution run on 6 threads of the runtime's own instead of inside the title's audio thread; results arrive through the API's existing "pending" answers; each stream keeps its order. `NONBIGR_AUDIO_ASYNC=0` puts them back inline. | The title's audio thread was its busiest in NonbigR's profile. NonbigR's AVX2 reverb (`ec1f632`) runs on the workers too. | Equivalence tests (same samples bit for bit as inline) pass. Not heard in game here yet. |
| `1c57a38` | upstream PR 3570 (topangag) | Submission: consecutive runs of held work separated only by gates already met go as one batch; per-submission allocations in copy-back and sent objects removed. | Lowers the submit thread's preparing time (its author: -8.5 % prep, +3.2 % fps on a 9955HX3D + 5070 Ti). | Tests pass. |
| `1259fe0` | upstream PR 3726 (ZerefDragnee1l) | A draw whose vertex and index buffer views are the ones already bound does not set them again. | Same pattern as NonbigR's draw-binding work (`3d22e6a`): fewer calls into the driver per draw. | Its 2 tests pass. |
| `01a53ca` | upstream PR 3756 (Altroo) | FSR dispatch bookkeeping on the stack instead of three allocations a dispatch. | Small; FSR users only. | Its test passes. |
| `b95c4c0` | larp-amd PR 727 (TibixDev) | The local placement budget is reserved atomically (two threads could both pass the check and overrun it). | A race; vendor-neutral. | Tests pass. |
| `ee0f956` | larp-amd issue 698 fix | The graphics queue waits for copies already sent before it maps or unmaps tiles of their buffers. | A tile-mapping ordering race; vendor-neutral. | Tests pass. |
| `c0d8e33` | larp-amd PR 189 (ending3729), the overflow part | A buffer view whose byte offset, size or end does not fit 64 bits is made a null view instead of wrapping into another range. | A wrapped range is a wrong read or a device fault. | 3 new tests here. |

Later the same day: `c33218b`, upstream PR 3667 (ZerefDragnee1l): a freed descriptor slot that held no buffer view no longer takes the heap's buffer lock; tests pass. Upstream PR 3753 (copies coalesced by filling pads and small gaps; 6,057 to 4,392 fed-heap copies a frame in its author's run) does not apply on the sharded feed of PR 3859; left until its author rebases it.

**2026-12-09, runtime `826b283`** (1163 of 1163 tests pass; not yet measured in game): upstream PRs 4042 (ReBAR staging), 3740 (two compilers in play), 3045 (detile off the title's placing thread), 3863 (list translation on threads of the runtime's own, `list_threads` in options.ini, off by default), 3571 (upload heap reuse), 4059 (SSR pre-passes for paint and glass), and from upstream main #4031's two fixes, #2206, #2586, #3951, #3986, #2811 and #4434. Upstream PR 4063 (stream pool headroom) only acts on a stream budget set by hand; not taken. The tracker at portwatch-vi.xyz was checked the same day: of its public projects still online, none claims more than NonbigR's measured 30 fps median; larp and larp-amd remain the bases worth taking from.

**2026-12-09, last: runtime `3be1c81`**: ray-tracing guards after MiniXS `f8cf6cc` (Androtim, tester Sott). 1232 of 1232 tests pass.

**2026-12-09, then: runtime `b6ededf`**: the oversized character effect mesh shaders made for their pixel shader (after VIctory `8fdfef0e` by mikey); see the patch README. 1232 of 1232 tests pass.

**2026-12-09, then: runtime `0762adb`**: NonbigR's own fixes on top (shader signatures as the validator writes them, `rpcrt4.dll`'s `UuidCreate`, `XApuConnect`'s refusals); see the patch README. 1228 of 1228 tests pass.

**2026-12-09, later: runtime `c64912d`** (1222 of 1222 tests pass; not yet seen in game). Per draw: upstream PRs 4212, 4241 (Neptune), 4176 (Mrppkk). Picture: 710, 3958, 3531, 3832, 3582 (by hand: *Object detail distance* never reached the game), 2259. Not taken: 4234 (pipeline holds batched; a reviewer found its safety rests on every list end flushing, and NonbigR's list-translation threads add an end upstream does not have), 4219 (tangled with those threads, 80 ns a list), 4230 (a race found in review), 4237 (hashes on paths that never hit), 4426 (sun shadow squares: changes 4,058 programs on an unmeasured console sampling grid), 3854 (local RT shadow blocks: its translator part does not apply here and its final form is still being decided; only seen above Low), 3813 (RT hangs not seen here; changes requested), 3785 (water reflections, checked on AMD only). A web search the same day (trackers, the VIctory-based forks, news) found no public project with visual fixes NonbigR lacks.

Already in NonbigR's base, so not needed: larp-amd PR 726 (retire a descriptor before its slot is
reused) is a port of an upstream fix NonbigR already has.

## Studied and not taken (yet)

| PR | What | Why not now |
|---|---|---|
| ~~upstream 3740~~ | Taken on 2026-12-09 (see below). | With *draw later* (NonbigR's default) a draw whose pipeline is not made is left out until it is; fewer compilers in play means it stays out longer (pop-in). A picture cost; needs an in-game A/B first. |
| upstream 3770 | Release graphics pipelines no draw asked for in 10 minutes. | Saves memory NonbigR's test PC is not short of (8.3 of 10.5 GB in the bench); a released pipeline is a recompile freeze when it comes back. |
| ~~upstream 3863~~ | Taken on 2026-12-09, off by default (see below). | 1,900 lines, off by default upstream; needs its own A/B. |
| upstream 3713, 3751 | Better cores / highest priority for the threads that record lists. | The 5800X3D has one CCD of equal cores; nothing to prefer. Priority changes can starve the title's other threads. |
| upstream 3656, 3600, 3670, 3825 | FP16 arithmetic lowered to native half. | Changes shader output (picture risk, every pipeline recompiles); console results are f32-exact in places. Needs picture comparison. |
| upstream 3758, 3720, 3683, 3699, 3860 | Shader optimizer passes; shader / warm-manifest keys. | Change the translated shaders or the cache keys: every pipeline recompiles, and NonbigR's AGENTS rule keeps PSO blob scoping as it is. |
| upstream 3672 | Wave64 compute as two waves on 32-lane cards. | Behind a switch upstream; correctness work for NVIDIA that needs in-game checks. |
| upstream 3784 | BCPack decode through a new crate. | A new dependency; DirectStorage already decodes on 12 workers with zlib-rs here. |
| upstream 3769, 3830, 3634, 3630 | Texture heap packing, pools, mip dedupe, smaller cards. | Opt-in or for cards under 6 GiB; not NonbigR's limit. |
| larp-amd ultrawide, FSR FG flicker, XeSS FG, Anti-Lag 2, AZERTY | AMD / ultrawide / input work. | Not NonbigR's test setup (16:9, NVIDIA, DLSS); can be taken when someone tests it. |

## What is measured and what is not

- **Measured here**: every change above builds and passes the full test suite (see
  [BENCHMARKS.md](BENCHMARKS.md) for the counts and the test PC).
- **Not measured here**: the fps effect of any change above. The game was not run since they were
  taken. Comparing against an upstream build in game needs both run on the same save, settings and
  route, three runs each, alternating ([BENCHMARKS.md](BENCHMARKS.md#how-to-compare-two-builds)).
