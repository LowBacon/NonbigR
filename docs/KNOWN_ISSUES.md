# Known issues

[← README](../README.md) · [Status of every fix](STATUS.md) · [Troubleshooting](user/TROUBLESHOOTING.md)

These are the issues on NonbigR's runtimes, with what is known about each. Older issues from earlier
runtimes are kept in [KNOWN_FAILURES.md](KNOWN_FAILURES.md) and
[ROOT_CAUSE_ANALYSIS.md](ROOT_CAUSE_ANALYSIS.md).

## Now (runtime `87c5986`, 2026-12-08)

| Issue | What is known | Where |
|---|---|---|
| Under 29 fps reported on `c33218b` with Kerosene | The owner's play, 2026-12-08, at the 60 cap with Kerosene (ViceHook) loaded: the card 33-94 % busy at about 105 W; ViceHook's script ticks went from 28 to 13 a second in the first minute. Not isolated: the runtime and the mod changed at once. The play folder went back to `f37bcd9` (0.6.1's runtime, with F7 left to mods) at 30 fps. | This table |
| fps falls in dense areas, CPU side | The owner's 40-minute play on `f37bcd9`, 2026-12-09 (30 cap, RT lowest, Kerosene): 30 fps under about 3,000 draws a frame, about 20 at 8,000-10,000, 17 at 12,000+, while the card stayed 53-76 % busy. The runtime's own preparing time on the title's threads grows with draws (4 ms at 1,000, 14 ms at 10,000+). Runtime `c64912d` takes upstream work that moves list translation off the title's threads (`list_threads` in options.ini) and cuts locks per draw; not yet measured in game. | [BENCHMARKS](BENCHMARKS.md) |
| Under 30 fps in heavy scenes | 22.9-26.75 fps median in the 12-08 hands-off runs (6,700-8,900 draws); 30.0 median in calmer play with RT at its lowest. At RT default the card is the limit, at lowest the title's own threads. | [BENCHMARKS.md](BENCHMARKS.md) |
| Long single frames | 449.6 ms in one bench run; 1.8 s in each run's whole session (start and loading included). Causes not yet traced per frame. | [Roadmap](OPTIMIZATION_ROADMAP.md) P0 3 |
| A setting that "resets" freezes 1-4 s | The title rebuilds its renderer (upscaler, *Reflection quality*); only when changed. | [PERFORMANCE.md](PERFORMANCE.md) |
| *Reflection quality* high | 35 `regions` errors (a title read of a buffer the GPU owns); stays on the *Untested* page. | [Roadmap](OPTIMIZATION_ROADMAP.md) P1 7 |
| One car's rear window black | G-class rear window in the reflections check; car paint reflects correctly. | [progress.json](progress.json) |
| Character effects | All 71 link, validate and make pipelines offline (`b6ededf`); the linked form not yet seen in game. | [progress.json](progress.json) |
| Pop-in of a first-met object | With *draw later* a draw whose pipeline is being made is left out for that time, instead of a 1-2 s freeze. | [patches README](../patches/nonbigr-runtime-current/README.md) |
| First start after updating to `bf69300` or later | The SSR fix changes translated shaders: pipelines are made again once, like a first start (black screen while the game's own pipelines are made; seen 2026-12-08 at 0.7-18 a second with the heaviest first). From `87c5986` an update that does not touch the translator or pipeline description keeps the list and starts quickly. | [CHANGELOG](../CHANGELOG.md) |
| Not yet played | `bf69300`-`c0d8e33`: the SSR fix, heap-feed shards, audio on worker threads, batched submission. All tests pass; nothing measured in game. If audio misbehaves, `NONBIGR_AUDIO_ASYNC=0` puts it back on the title's thread. | [Upstream comparison](LARPCITY_COMPARISON.md) |

## Earlier runtimes

**Runtimes:**
- **e1251c31** (current, 0.4.x): VIctory-NVIDIA `e1251c31` plus the NonbigR patch.
- **df2daafe** (the merged build for v0.3.0): VIctory-NVIDIA `df2daafe` plus the NonbigR patch.
- **9d6300fa** (previous): VIctory-NVIDIA `9d6300fa` plus the NonbigR patch.

The first two sections (Seen on the merged build, Fixed) are from the merged build on 2026-11-28. The
sections after them were found on `9d6300fa` unless a row says otherwise, and have not all been
re-checked on `df2daafe`.

**Evidence:**
- **Seen**: reported by the tester in a game session.
- **Logged**: read in the runtime's logs.
- **Measured**: timed on the same route, back to back.
- **Indicative**: readings from a play session, not a same-route benchmark.
- **Offline**: found by translating or testing without the game.

## Found on the 0.4.x runtime (e1251c31), 2026-12-01

Found with the hands-free bench (`tools/bench.sh`) and a diagnostics build with the D3D12 debug
layer (`VICTORY_D3D12_DEBUG=1`), on a copy of a new game's save, about 5 minutes into the
intro.

| Issue | Evidence | What is known | Status |
|---|---|---|---|
| The game ends: "a host command list did not close (0x80070057)" | Logged (twice on 2026-11-30, reproduced 2026-12-01) | The debug layer names the command: `CopyTextureRegion` from a **BC3** texture into a **BC7** texture. The title copies one texture's memory into another of another block-compressed format; the console copies bytes, D3D12 refuses copies between format families, so the list fails to close. | Fixed in the runtime (`copy_texels`): such copies go through a buffer on the card (the blocks' bytes as they are). Formats with different block sizes are left out with a warning. Checked in game: the save that failed at 5 min 17 s of world ran 10 minutes without a failure (one run). |
| Resource-state mismatches, about 94,000 messages in 6 minutes | Logged (debug layer, warnings) | Mostly a buffer promoted to copy-destination and then read by a shader (40,000) or copied from (28,000) in the same command list with no barrier; also a depth texture in the shader-read state used for depth testing (25,000). NVIDIA runs them; they are hazards a missing barrier can turn into stale data. None stopped a command list. | Open: not yet traced to the steps that record them |
| Clear values differ from the ones a render target was made with | Logged (24) | A slower clear on some cards; no wrong result. | Open, minor |
| White screen while driving (the whole picture, for a moment) | Upstream report #2625 (same base); not caught in our logs | Suspected at first: the game's 1,245,184 descriptor slots against NVIDIA's cap of 1,000,000 (checked on an RTX 4070 Ti on 2026-12-10: a 1,000,001-slot heap is refused), of which the game gets 606,782. **Ruled out as far as our logs go:** the runtime warns *"a title slot past its end, not made"* the first time the game fills any slot past its share, and none of the seven runtime logs on disk (six saved sessions from 2026-12-08 to 2026-12-09 and the 2026-12-10 test) has that line: the game asks for 1.25 million slots but fills fewer than 606,782. | Open: cause unknown; the next drive's log with the white screen |
| Phone screen garbled, black or unreadable | Upstream reports #4234, #3620, #4799, #3208 | Reported on the same base by several players: the phone's screen is garbled, black (with 3 fps), or shows only reflections. No cause named upstream yet. | Open; upstream has no fix |
| The game's start screen ignored the runtime's scripted keys | Logged | The title reads keys only while its window has focus; `VICTORY_KEYS_FILE` never reached it. The bench pressed real keys into the focused window until 2026-12-10; it now presses none, and the player starts the game. | No longer applies |

## Seen on the merged build (df2daafe)

| Issue | Evidence | What is known | Status |
|---|---|---|---|
| Reflections look wrong: blue, too bright in rooms; cyan sparkle on glass; grainy floors | Seen, Logged | The runtime does not build the title's ray-tracing structures, so reflection rays miss and get the title's sky light (blue, far brighter than rooms). The runtime's reflection estimate (`VICTORY_AMBIENT_SPECULAR`) replaces it on opaque surfaces only (log: *"surfaces: opaque"*, about 110 dispatches per 10 s). Glass and other transparent surfaces keep the sky light. `VICTORY_AMBIENT_SPECULAR_ALPHA=1` covers them too, but upstream left it off because on water it made dark patches (it reads the depth under the water). Floors keep grainy half-resolution reflection noise. | A test with `VICTORY_AMBIENT_SPECULAR_ALPHA=1` is prepared; not yet reported |
| White screen while driving that fades slowly | Seen (sometimes) | Suspected: the temporal upscaler's (DLSS) history after a bad frame. Not confirmed. | Test: turn DLSS off in the F1 menu |
| Black or late textures, worse with frame generation on | Seen, Logged | Graphics memory is full: *"the card has no room for new ones"*, about 79,500 times in one session with frame generation on. Frame generation takes 1.5–2 GB, and the runtime then caps textures at 80 %. See [GPU_MEMORY.md](GPU_MEMORY.md). | Open; turning frame generation off should free 1.5–2 GB (not yet tested whether textures then load in time) |
| Draws skipped until their pipelines are made | Seen, Logged | 88,782 pipelines are recorded. Until a pipeline is made, its draws are skipped (about 290 draws a frame in one interior). `victory warm` makes them ahead of time, with the game closed (about 35 minutes). | Open; run `victory warm` once |
| High system RAM use | Seen, Logged | About 20–23 GB for the game process on a 32 GB PC (23.1 GB on the F3 panel in one interior). | Open |
| Cars look and handle oddly with 6x frame generation | Seen | Through the MFG Unlocker (someone else's mod, off by default) on an RTX 4070 Ti, 80–100+ fps were shown. Frame generation shows extra frames; it does not raise the game's own rate, and generated frames guess motion. Without the mod, DLSS Frame Generation runs at 2x on that card. | Likely from generated frames (they guess motion); not yet tested whether 2x or off looks and handles normally |

## Fixed

| Issue | Runtime | What happened | Fix |
|---|---|---|---|
| Crash about 50 s after loading a save (integer divide by zero, `0xc0000094`, in the game's own code) | df2daafe, before the fix | Seen twice at the same place. NonbigR's FidelityFX module claimed `amd_fidelityfx_upscaler_xbox.dll` with no AMD PC files, so the title's upscaler context failed. Upstream's DLSS interposer saw no context (0 upscales by DLSS; log: *"an upscale dispatch on a context we did not see made"*), and the title divided by zero. | Fixed 2026-11-28. The FidelityFX stand-in now runs only when `VICTORY_FFX_DIR` names a folder with `amd_fidelityfx_loader_dx12.dll` and `amd_fidelityfx_upscaler_dx12.dll`. After the fix DLSS took the upscales (324 and counting), the warning did not appear, and a session ran about 12 minutes past the old crash point and closed normally. |
| F1 menu settings saved to the wrong folder after the first start | df2daafe, before the fix | Started through `victory play`, settings save to the home folder (`VICTORY_HOME`). The planned first-start restart dropped `VICTORY_HOME` and fell back to `%LOCALAPPDATA%\victory`. | Fixed: `victory play` keeps `VICTORY_HOME` across its restarts. |

## Rendering

Found on `9d6300fa` unless the row says otherwise. The offline counts (geometry, compute, mesh) were
measured on the 9d6300fa build; re-checked on df2daafe on 2026-11-28: the same counts.

| Issue | Evidence | What is known | Status |
|---|---|---|---|
| Textures blurry or in the wrong colour until they load | Seen, Logged | The game rewrites textures in memory without telling the runtime (*"a texture picked by index changed after its upload"*, 150–200 times a session). The runtime uploads them again, up to 16 frames later. | Investigating: track writes to those pages |
| Eyes and close-up faces look wrong in cutscenes | Seen | Not the descriptor cap (see the white screen row: the game never fills a slot past its share). Upstream `df2daafe` changes how placed views are read (PR #58, *"confetti on faces"*); whether that changes this is not yet seen in game. | Investigating |
| Water shows dark pixels | Seen (earlier runtime) | On the *Classic* runtime the two water programs use exact paired sums (`VICTORY_WAVE_PAIRS_ONLY`, `VICTORY_WAVE_PAIRS_FP32`), and the dark pixels remained. Upstream `df2daafe` brings an open-water fix (`35c15608`, open water without dark blocks); not yet checked in game on the merged build. | Open |
| Hair and heads look soft | Seen | The game reconstructs 4K from 1440p over several frames, a temporal upscaler that expects 30 fps. At about 14 fps the frames are too far apart. | Needs a higher frame rate |
| Some draws dropped in busy scenes | Logged (9d6300fa) | On `dd08f1e`: 0 dropped for a missing table or pipeline in 865 five-second reports (three sessions, 2026-12-11). | Fixed |
| 29 pipelines skipped | Logged (9d6300fa) | Device method `0x218` is the title's fast path into a precompiled library; it fails on purpose and the title falls back to a method the runtime implements. On `dd08f1e`: 89,733 of 89,733 pipelines made, 0 "method: not implemented" (2026-12-11). | Fixed |
| Voxelized lighting missing | Closed (offline) | The 195 `GS_VoxelizeGeneric` programs translate and validate since the merged runtime (25,694 of 25,694 programs, 2026-12-09); not yet compared with the console's picture | Check in game |
| Some particles, decal trails and hair shadows missing on NVIDIA | Closed (offline) | The 22 compute programs that use all 64 lanes as data translate and validate for 32-lane NVIDIA waves (compute 2,682 of 2,682 with `NONBIGR_HOST_MAX_WAVE=32`, 2026-12-09); not yet compared with the console's picture | Check in game |
| Fire, decal and spatter on characters | Closed | The 71 mesh programs over D3D12's 32 KiB output limit are made for the pixel shader they draw with (runtime `b6ededf`, after VIctory `8fdfef0e` by mikey); 156 of 156 pairs link and validate, and the 50 the game uses made pipelines in play | Done |

## Performance

| Issue | Evidence | What is known |
|---|---|---|
| About 14 fps in the world, not 30 | Measured (9d6300fa); indicative (df2daafe) | 14.2 fps median on `9d6300fa` (2026-11-27, same route back to back). On the merged build the readings so far are indicative only, not a same-route benchmark: 17.3–17.9 fps in an interior while pipelines were still being made; 12.8 fps on the F3 panel in the same interior with frame generation off (runtime's submitting thread busy 65.7 ms a frame, GPU idle 35.6 ms waiting for it). The limit is CPU-side: preparing title memory for the GPU and copying back. See [PERFORMANCE.md](PERFORMANCE.md). |
| Stalls when a new effect appears | Seen, Logged | Pipelines are made on first use. INITIALIZE's pipeline step makes the recorded ones ahead of time. On the merged build, see *Draws skipped until their pipelines are made* above. |
| Graphics memory near the card's size | Seen | A texture cache by design. See [GPU_MEMORY.md](GPU_MEMORY.md); use Balanced or Low. On the merged build: 7.7 of 11.0 GB plus 6.0 GB shared on the F3 panel in one interior. |
| System RAM pressure on 32 GB | Logged | *"host memory pressure"* with 5.7 GB physically free; the runtime then limits prefetching. On the merged build, see *High system RAM use* above. |

## Audio and animation

| Issue | Evidence | What is known |
|---|---|---|
| Mouths trail the voice | Seen | A frame reaches the screen several frames after its mouth shape is chosen. **Settings → Sound delay** (`VICTORY_AUDIO_DELAY_MS`) holds the sound back. |

## Features not yet verified on the current runtime

| Feature | State |
|---|---|
| AMD FSR 3.1 (NonbigR's FidelityFX stand-in) | Ported; verified only on the earlier runtime. On `df2daafe` it runs only when `VICTORY_FFX_DIR` names a folder with AMD's PC DLLs. |
| The game's ray tracing | Experimental presets. On the earlier runtime, ray-traced shadows ran at 0.2–3 fps while the structure builder worked. The merged runtime does not build the title's ray-tracing structures (see reflections above). |
| NVIDIA DLSS | Takes the title's upscales on the merged build (seen in the log after the crash fix); its speed is not yet measured by NonbigR |
| Performance preset (worker pools, placed order) | Upstream measured +22–29 % in heavy scenes on an RTX 4070 SUPER; not yet measured by NonbigR |
| Launcher 0.3.0 | Built; 34 unit tests pass; its interface hasn't been seen running |
| Memory modes and frame caps | Built and unit-tested; not measured |
| Ray-traced shadow programs read from the heap (4 programs) | Translate and validate offline; not seen in game |

## Saves

Each runtime keeps its own saves folder. A save from the *Classic* runtime didn't load on the current
one: it was copied to the new folder instead. Keep each preset's saves folder as the scan found it.

The game's save body is encrypted (entropy 7.999 bits per byte). NonbigR does not edit saves.
