# Optimization roadmap

[← Performance](PERFORMANCE.md) · [Benchmarks](BENCHMARKS.md) · [Upstream comparison](LARPCITY_COMPARISON.md) ·
[Known issues](KNOWN_ISSUES.md)

2026-12-08, runtime `c0d8e33`. Ordered by what the measurements say limits the frame
([BENCHMARKS.md](BENCHMARKS.md#what-limits-the-frame-from-these-runs-and-the-2026-12-08-profile)).
Nothing here is claimed done until a run measures it.

## P0: a steady 30 fps on the test PC

1. **Measure `c0d8e33` against `f37bcd9` in game**: three alternating hands-off `play-bench` runs
   each, same save and settings, RT at its lowest. It carries the heap-feed shards and the audio
   move, which take work off the title's own threads, the limit at RT lowest. Keep or revert each
   by what that shows (`NONBIGR_AUDIO_ASYNC=0` turns the audio move off without a rebuild).
2. **Listen and look**: audio on the workers (no crackle, no late voices), and the SSR fix on
   water, boats and glass (screenshots against `f37bcd9`'s of the same spot).
3. **The longest frames**: the 449.6 ms and 1.8 s frames of the 12-08 runs. Log which pipeline or
   load each waited on (`NONBIGR_PIPELINE_WAIT_MS=late` already leaves a first-met draw out; find
   what still holds a frame).
4. **The first start after an update**: the SSR fix changes translated shaders, so every pipeline is
   made again once. Make sure the warm manifest is rebuilt in that start, so the second is quick.

## P1: the card at RT default, and the spikes

5. **RT at the title's default is GPU-bound** (84-94 % busy, about a quarter slower than lowest).
   Look at which RT passes cost most (a frame capture with RenderDoc or Nsight), then whether a BLAS
   is rebuilt where an update would do, or updated where nothing moved.
6. **Background compilers in play** (upstream PR 3740): A/B 2 workers against the current count
   once the world is in; keep it only if pop-in is not longer.
7. **Reflection quality high** logged 35 `regions` errors: find the buffer the GPU owns that the
   title reads there, before that setting can leave *Untested*.

## P2: past 30

8. **Command-list translation on threads of the runtime's own** (upstream PR 3863, off by default):
   only after P0 shows where the title's threads still spend their time.
9. **FP16 lowering** (upstream PRs 3656, 3600): only with a picture comparison, since it changes
   shader results.
10. **Other cards**: AMD fixes from larp-amd (FSR frame generation, ultrawide) once someone with
    that hardware tests NonbigR.

## Done on 2026-12-08 (offline; fps not measured)

- Upstream heap-feed shards, audio off the title's thread, batched submission, no repeated vertex
  and index buffer binds, FSR bookkeeping on the stack.
- larp-amd race fixes: placement budget, tile mapping behind copies; buffer views that overflow 64
  bits made null.
- NonbigR's own: draw binding by start order (`3d22e6a`), AVX2 reverb (`ec1f632`), no false audio
  warning at exit (`f37bcd9`).
