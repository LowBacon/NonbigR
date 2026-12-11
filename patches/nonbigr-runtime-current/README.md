# NonbigR's runtime: source

`nonbigr-runtime.exe` is built from an open-source base (GPL-3.0-or-later; who made it is in the
README's [Third party](../../README.md#third-party) section) plus NonbigR's own changes, all of them in
[nonbigr-runtime.patch](nonbigr-runtime.patch).

| File | What |
|---|---|
| [BASE.txt](BASE.txt) | The base commit the patch applies to (`06c7b85`, 2026-12-08) |
| [nonbigr-runtime.patch](nonbigr-runtime.patch) | Every change: `git diff --binary -M` from the base, renames included |
| [COMMITS.txt](COMMITS.txt) | The runtime's 129 commits in order (branch `nonbigr/runtime7`) (thirteen taken from upstream and larp-amd with their authors) |

Build:

```powershell
git clone <upstream repository from Third party> nonbigr-runtime
cd nonbigr-runtime
git checkout (Get-Content ..\NonbigR\patches\nonbigr-runtime-current\BASE.txt)
git apply ..\NonbigR\patches\nonbigr-runtime-current\nonbigr-runtime.patch
cargo build --release -p nonbigr-runtime
```

## What NonbigR's commits do

| Commit | What |
|---|---|
| `ce47136` | **Even frame pacing** (`NONBIGR_EVEN_PACING=1`, on by default through its F1 row): a frame begins at least one interval after the last and is never begun early to catch up. |
| `ac5e69a` | The performance panel (F3) gets CPU, RAM, GPU and session rows, ray tracing, the upscaler with its mode and resolution, and frame generation. |
| `ba15c86`, `360c083` | Named NonbigR throughout ([tools/larp_to_nonbigr.py](../../tools/larp_to_nonbigr.py), then by hand): `nonbigr-runtime.exe`, `NONBIGR_*` switches (older names still read), crates `nonbigr-*`, folders `%LOCALAPPDATA%\NonbigR\runtime-home\{cache,data}`, F1 opens the settings menu and F3 the panel. |
| `3ea1342` | 13 more F1 settings: even pacing, pipeline wait per frame, HUD kept out of generated frames, compile threads and priority, which pipelines to keep, fade-in variants (Frames); streaming threads, kept texture levels (Memory); HDR10 (Display); mouse camera (Controls). |
| `a877142` | `NONBIGR_PIPELINE_HOLD=0`: play starts while the listed pipelines are still being made. |
| `e0667c5` | A pace line each minute while pipelines wait: finished, translator and driver thread-seconds ([measured](../../docs/PERFORMANCE.md): the driver takes 97 %). |
| `d263f0a`, `fbc9487` | NonbigR's own look: F1 menu and F3 panel in graphite and mint, the window titled `NonbigR \| fps ms draws`, fps coloured against 30. **Hold 30** was measured (each step froze the picture 2.3-2.6 s, no gain) and taken out of the menu. |
| `97e8c71` | The first line of play.log names NonbigR's runtime and what it is built from. |
| `f1094dc` | Italian: NonbigR's 44 new rows in English until translated. |
| `270fad2` | **Draw later** (`NONBIGR_PIPELINE_WAIT_MS=late`, F1 > Frames > Pipeline wait per frame): a draw whose pipeline is met for the first time in play is left out until a worker has made it, instead of the whole frame holding 1-2 s. Compute and bake work still wait, and so does everything while more than 64 pipelines are queued (a first start). |
| `92e735c` | Faster starts after a settings change: the frame cap, pacing, DLSS preset and other play switches no longer throw away the warm manifest that lets a start pass over ~60,000 pipelines on disk. Translator switches still do (tested). |
| `19b8649` | **F1 > Upscaling > DLSS model**: K (default), M or L. K runs 2-7 % faster than M on RTX 40 cards at quality and balanced in published tests (GameGPU on an RTX 4070 Ti, TechSpot, Wccftech). |
| `b6144ea` | **Output sized to the monitor**: resolution left at `default` uses the largest 16:9 size that fits the primary monitor instead of the game's 3840x2160 (the test PC had been making 2560x1440 for a 1920x1080 monitor). `NONBIGR_RESOLUTION_FIT=0` keeps the game's own. |
| `ec1f632` | **Benchmark figures**: the 5-second line of times between presents counts frames over 33.3, 50 and 100 ms, and once a minute a line gives the session's mean fps, 1% and 0.1% lows and longest frame. **Reverb on AVX2**: the title's convolution reverb (its audio thread, the busiest it has) runs eight lanes wide with the same samples bit for bit; offline 8 % faster at 8 partitions, 28 % at 32, 49 % at 64. |
| `3d22e6a` | **Faster draw binding**: the heap pass finds the bound ranges a change meets by start order instead of testing every one (about 30 % of the bind's time in the 2026-12-08 profile); offline 2x to over 1,000x faster, the same results by a randomized test. A draw's list of entries viewed by their bytes' place reuses one buffer. |
| `f37bcd9` | **No false audio warning at exit**: every close of the window logged that the title found no audio output (it lets its output go as it suspends to end); while the title is being ended that is an info line now, and the warning stays for an output lost in play. |
| `5f48898` | From upstream (Pavan Rikhi): the readback seqlock concurrency test waits for an uncontested result, so it no longer fails now and then on a busy machine. Test only. |
| `bf69300` | From upstream (Dr.Jumbled): **screen-space reflections on water, boats and glass no longer resolve in 4x4 squares** on NVIDIA; the shader translator rounds a reciprocal correctly where a rounding reads it soon after. The translated shaders change, so the first start after it compiles pipelines again. Not yet looked at in game here. |
| `5713b22`, `353e467` | From upstream PR 3859 (Jonas G. Morsch): **the fed heap through 8 shards**, bytes copied with the lock let go, one global order kept by a sequence number. The title's recording threads no longer queue on one lock (its testers: +6 % fps at a CPU-bound spot). |
| `1c57a38` | From upstream PR 3570 (topangag): held work between gates already met goes as one batch; no allocations per submission in copy-back and sent objects. |
| `1259fe0` | From upstream PR 3726 (ZerefDragnee1l): vertex and index buffer views already bound are not set again. |
| `01a53ca` | From upstream PR 3756 (Altroo): FSR dispatch bookkeeping on the stack. |
| `81c6b55` | From upstream PR 3858 (Jonas G. Morsch): **the title's Opus decode and DSP convolution on worker threads** instead of its audio thread (the title's busiest in NonbigR's profile); the same samples bit for bit. `NONBIGR_AUDIO_ASYNC=0` puts them back. |
| `b95c4c0` | From larp-amd PR 727 (TibixDev): the local placement budget reserved atomically. |
| `ee0f956` | From larp-amd (issue 698): the graphics queue waits for copies already sent before it maps or unmaps tiles of their buffers. |
| `c0d8e33` | From larp-amd PR 189 (ending3729), ported: a buffer view whose byte range does not fit 64 bits is made null instead of wrapping. 3 tests. |
| `87c5986` | **Faster starts after an update**: the list that lets a start pass over made pipelines (the warm manifest) was tied to the whole exe, so every new build, even one changing only audio, made the next start describe all ~88,000 pipelines again behind a black screen (seen 2026-12-08: about an hour). It now follows only the sources a pipeline's description comes from (translator, pipeline description, root signatures, samplers, formats); a build that changes other code keeps it. A stale entry can only leave a pipeline to be made at its first draw, never serve the wrong one. |
| `4ab3e07`, `d3f7708` | Kerosene mod's hotkeys moved off NonbigR's keys before it loads; the log says once whether the title reads the keyboard itself. |
| `c33218b` | From upstream PR 3667 (ZerefDragnee1l): a freed descriptor slot that held no buffer view skips the heap's buffer lock (a bit per slot says so); sampler heaps' null fill sized to the heap. |
| `b70fb56`, `124b5ee`, `0b5769d` | **F7 is left to mods**: it no longer switches the first-person view (it is Kerosene's menu key, so opening that menu switched the view too); the first-person text of the eleven languages no longer names it; a test holds it. First person stays in F1 > Picture. |
| `514b4f5` | From upstream PR 4042 (Rodri Mora): staging upload arenas in GPU_UPLOAD (ReBAR) memory where the card offers it, so the card stops reading them over PCIe (+7.7 % fps in its author's A/B). |
| `23d8151`, `8440091`, `27a568b`, `38a86a9` | From upstream PR 3740 (larping-clanker): **at most 2 background pipeline compilers once the world has loaded** (was 8-12 on 16 threads), so they stop competing with the title's threads in play. |
| `b1e8044` ... `00984ce` | From upstream PR 3045 (teki-glitch): streamed textures detiled on a thread of the runtime's own instead of the title's placing thread (0.3-1.5 ms per MB of a 30-80 MB driving burst), with a memory-bound budget. |
| `6743508` ... `66b420f` | From upstream PR 3863 (Jonas G. Morsch, happyrain01): **list calls written down and translated by threads of the runtime's own** (`NONBIGR_DEFER_LISTS=0/1/auto`, off by default; `list_threads` in options.ini). Its testers: 15.5 to 36.6 fps on a CPU-bound PC. |
| `b2dcdd9`, `cd56783` | From upstream (jfm1894): a descriptor table's list built whole when the list before does not fit it (a panic after about 32 minutes, #3844). |
| `5f3fabf`, `71e62a1`, `0cd3097`, `b61178e` | From upstream (Dr.Jumbled): stale NVIDIA static-sampler blobs passed over (#2206); **stair-stepped tiled shadow edges** on 32-lane NVIDIA fixed (#2586); **archives read about 4x faster** (a file handle per DirectStorage worker, #3951); a new shader no longer compiled twice by two workers (#4434). |
| `7c09c63` | From upstream PR 3986 (Zeref): descriptor stage tables swept a part at a time outside the submit lock. |
| `27babef` | From upstream PR 2811 (cafeoh): **black and flickering objects on NVIDIA** (stale user data in mesh-shader pipelines, #433). |
| `5b74c5b`, `20ede36` | From upstream PR 4059 (TallTeezSteez): the SSR ray pre-passes run wave-wide, so **car paint and glass reflections stop showing 4x4 squares** (#2935). |
| `826b283` | From upstream PR 3571 (Ming): upload arenas sized to divide the 128 MiB heap, and one `CreateHeap` at a time on the slow path (no 2-3 duplicate heaps 30 ms apart). |
| `9f0e1c3` ... `217cc10` | From upstream main: the shader cache key without test-only code (gamingwithhomie); a vertex range bounded in 64 bits (amazedturnip); typed buffer formats checked against the card, negative ray TMin clamped, and two shader optimizer passes, CFG simplification and float bitcast folding (ExzoTikStyle, #4179, #3586, #3758, #3883); Streamline and DLSS frame generation fixes and a warning when a stream budget starves streaming (gamingwithhomie, Dr.Jumbled, #3838, #4418, #4414); a guarded dialog and a DirectStorage store that stops writing after a failed open (Logan, #3307, #3292). |
| `904fd77`, `d33b5d3` | From upstream PRs 4212 and 4241 (Neptune): **a descriptor table placed from a 64 KiB slab of the list's own instead of one locked scratch allocation each** (2x faster, 1,111x fewer locks in its author's benchmark), and repeated read-only texture transitions in a list noted once and sent as one batch. NonbigR's 2026-12-09 play log shows fps falling as draws rise with the card not busy, which is this cost. |
| `04ed925` | From upstream PR 4176 (Mrppkk): a draw state keeps the host pipeline it last looked up until the list sets another, instead of looking it up at every draw; the ray-tracing walk sets are read under a shared lock. |
| `f1fb97e` | From upstream PR 710 (X.G): tiled cascade shadow flags written without lanes overwriting each other's. |
| `246eb56` | From upstream PR 3958 (Hoernchen): the local-shadow trace passes count their denoise records on the ballot taken before the branch, so none is lost per wave. |
| `ef31d4e`, `760e444`, `12a43e5` | From upstream PR 3531 (vanya890, BeegSchmooze): water culling and the plane shot no longer read group memory no lane wrote. |
| `8df28ca` | From upstream PR 3832 (Fama Roman): cube reflection samples with explicit gradients apply their least level (`_cl`) as the console does. |
| `115b745` | From upstream PR 3582 (BeegSchmooze), by hand: **Object detail distance reaches the title's world LOD scale**. The hold looked for the option key `lod_scale`, renamed upstream, so the setting did nothing. |
| `e1dd10e` ... `c64912d` | From upstream PR 2259 (Juliano Laranjeira): a texture copied into a block for reading back is put in the copy-source state first (black phone photos), and an out-of-range subresource fails closed. |
| `f2b85d5` | Shader signatures as Microsoft's validator writes them: entries sorted by register only (78 programs: water, ped effects, foliage, mirror reflections), and one interpolation mode per packed pixel input row (3 water programs). Every vertex, pixel and compute program of the title now validates alone. |
| `8a37b7e` | `rpcrt4.dll` for the title's crash reporter: a pseudo module with `UuidCreate` alone (the layer refused the DLL; the rest is remote procedure calls, kept out). |
| `86baff1` | `XApuConnect`: a processing kind outside `XApuProcessType` is E_INVALIDARG, not E_NOTIMPL (all three real kinds are implemented). |
| `0762adb` | `registry_dump` example: the HLE registry and host allow-list, for the import audit. |
| `3be1c81` | After MiniXS `f8cf6cc` (Androtim, found by the tester Sott): **ray-tracing guards**. An inline ray whose start distance is below 0 (undefined in DXR) or whose direction has length 0 is skipped (replacements `0873f80dd84a3c5c`, `32ed072b9f845048`), and the structure build reads no vertex of a geometry with none (`vertices - 1u` wrapped and read past the buffer). |
| `b64c915` | Upstream larp #3072 (muffincobra): **cheaper per-draw table setup**. A root slot notes when it is set or its list built, and the empty at a list's end skips the slots a list never touched (before: nine vectors emptied in every slot of both kinds at every list end); the scan for entries taken as a slot alone is skipped for programs that take none (most); whether a staged view is of a texture is found once when the view is made (views are never reassigned here) instead of for every entry. Tester's profile: the per-draw bind was about 46 % of the recording threads' time while walking in the city. Not yet measured here. |
| `1ca6ebe` | Upstream larp #3043 (lixonik): **fewer graphics API calls a draw**. Indirect draws reuse the pipeline they already found and borrow the argument buffer and the thread's command signature instead of copying them (about 6,000 reference-count pairs a frame fewer in the tester's profile); four root-view paths take a buffer offset the copy already holds instead of asking the driver for the buffer's address (every copy is made with that address, checked for all six constructors); user data up to 64 words goes on the stack. Tester's figure: indirect draws' CPU time 6.11 to 5.64 ms a frame (Ryzen 9 5950X, RTX 5070). Not yet measured here. |
| `b6ededf` | After VIctory `8fdfef0e` (mikey): **the 71 character effect mesh shaders made for their pixel shader**. Their outputs pass D3D12's 32 KiB (66 values a vertex for 128 vertices), which drivers take but the validator refuses. Such a shader is translated again keeping only the outputs its pixel shader reads, and the pixel shader declares only the inputs it reads (registers kept, so the pair still links). A pair that cannot be linked is drawn as before. `NONBIGR_MESH_LINK=0` turns it off; `NONBIGR_PAIRS` checks pairs offline with `translate`. |
| `b7db769` | Upstream larp #3700 (popgirl993): **a texture heap refuses a texture without walking every free piece**. D3D12 Memory Allocator's TLSF search started its list indices at 0, so a heap with no room walked every free block before it said no, in every heap of the pool and twice when the card is over its memory target (the author: 12-64 ms inside most long frames, 0-3 ms after). Both indices now start past the last list, VulkanMemoryAllocator's fix `59734bb`; every request gets the same place as before. The author's test helpers (`d3d12ma/test_shim.cpp`) and three tests come with it; the helpers are compiled into the allocator's library always instead of behind a test feature, so no Cargo change is needed. |
| `d6f190a` | Upstream larp #4477 (ExzoTikStyle): **the title's fence wait sleeps on the fence's address**. The title's busy-wait for a fence value spins 64 times, then waits on the fence's address (1 ms timeout), woken when the layer sets a fence. Falls back to the title's own wait for every case it does not cover; skipped on other builds. `NONBIGR_OPT_FENCE_WAIT=0` turns it off. |
| `64b4cec` | From fxceless's victory-gta6 (`crates/victory-gpu/src/profile.rs`): **a sampling profiler of the runtime's threads**. `NONBIGR_PROFILE=1` (the play folder's `cpu_profile = yes`) samples the submitting thread, the list translators, the layer's workers, `title-main` and the busiest other threads 1,000 times a second and writes where they spend their time every 30 s and at exit, with a `.folded` file for a flame graph. Off, it costs a load at a submit, a translated list and a present. |
| `0622818` | **Release log lines for measuring**: the frames frame generation shows a second next to the title's own; the card's clock (how long nothing was queued and each queue waited for the other) at info when `NONBIGR_CARD_TIMES` is set; the layer's card memory by pool every 5 minutes and when the card passes its budget. |
| `3f66e38` | **The profiler says where the threads were during long frames**: a frame with no present for over 100 ms (`NONBIGR_PROFILE_LONG_MS`) is a stutter; the samples past its first 100 ms are counted apart and each kind of thread's report has DURING LONG FRAMES (functions, heaviest stacks). For the pauses at cutscene changes. |
| `7f3c442` | After Androtim's dynamic VRAM governor (MiniXS #500, `1beb5a4`): **streamed textures take a level off while the card is over its memory budget**. Over the system's budget for 2 s, or over the layer's target for 5 s, every streamed texture is asked a level coarser through the texture-detail band hook (two at most); a level comes back after 15 s well under the budget. `NONBIGR_DYNAMIC_VRAM=0` turns it off. On the test PC the game made about 32 fps under 95 % of the budget and 15 over it. |
| `2e2825c` | **Ray tracing's counters in the card's memory**: every ray-traced pass adds to a counters buffer with atomics; it lay in the PC's memory, so each add crossed PCIe. Only diagnostics builds read it back. After larp `1da3c20` (SteamEngineAmur). |
| `0f685f3`, `0d21d50`, `6178170` | Frame generation from 4x up keeps the title frame's own deadline, also when the first generated frame is late (larp `1b477d9`, `b05906f`). |
| `b950a1e`, `6c65e5c` | The frame-rate cap paces by the cap the title's settings hold after a live change, and the cap and asked interval are read under one lock (larp `8a3e171` #3556, `f93e8f7`). |
| `80c9905` | **The sun shadow's min/max mips are no longer one texel off on NVIDIA**: the tile classifier could call 16x16 tiles of lit ground shadowed. Only `CS_MinMaxGenerateMipMaps` (`52a86f2c41d1882b`) changes (larp `332aebd`, `a905289`, `8adb43f`, `ac74f01` by aptenstudio). |
| `2863fc5` | **Streamed textures are made on the unpacking worker, not the submitting thread** (`NONBIGR_MIPS_PRECREATE`, default on): making a placed texture and its heap took 3-8 ms of a submit. After REA's `LARP_MIPS_PRECREATE` in LarpCeption `28cdbec` (its author: 99th-percentile frame 2.66 ms shorter). |
| `72a686c` | **The shader cache is one pack file, not a file per shader** (`NONBIGR_SHADER_PACK`, default on): with real-time antivirus on a file's first open costs about 3.4 ms, a read from the open pack 0.02 to 0.04 ms. Entries carry a BLAKE3 check; a cut record is dropped, one process writes at a time, the pack starts over past 8 GiB. Shortens the start's loading, not play. Our own. |
| `556f726` | **The title's render-target alias pool gets the most pages its count holds** (0xFFFF, 4 GiB less a page, from 2 GiB): at a high render size the title's placer broke at `+0x2473E88` when the targets alive at one step passed the pool. Reserved pages, committed only where touched: address space, not memory (larp `b9dc437` #4585 by gamingwithhomie). |
| `d905783` | **21 hand-written replacement shaders from VODKA** (skuza): depth of field, foliage G-buffer, terrain, deferred PBR, GI, MaterialMasks, clouds, hair, ped meshes, tiled light rects; all 21 programs are created by the title on the test PC. See [VODKA_COMPARISON.md](../../docs/VODKA_COMPARISON.md). Not measured in game yet. |
| `8bcdebc`, `2f17959`, `dd08f1e` | **Five VODKA replacement shaders held out**: its tiled light rectangles and depth of field tile grid number tiles for VODKA's 6-vertex rectangle expansion (`SV_VertexID / 6`); NonbigR completes rectangles in a geometry stage, so they broke the lower half of the picture. The deferred lighting `43e24028` is held with them. `shaders/disabled/README.md`. Seen fixed in play. |
| `02f0912` | **A replaced pixel program's quad-masked draws use the translation's variant**: VODKA's deferred lighting replacement drawn whole painted the lower half of an interior (2026-12-11); masked draws now kill the pixels the mask leaves out. |
| `420f666` | **Water-edge halos**: the alias pool's host overlap bounded to the common console bytes, and its heaps kept at HIGH residency (from VODKA, after larpcity #1816 and #3789/#4650). |
| `66847a1` | The ray tracing shader change of `40c32d5`, taken onto this branch. |
| `af83cb8` | Release build with fat LTO in one code generation unit (after VODKA). |
| `cffa400` | A guard on the console BVH prebuild call (larp #4927 by Saurabh Bhoir). |
| | **The rows below, `40c32d5` to `0215d1e`, are on branch `nonbigr/runtime6` only.** `0215d1e` hung the card (`0x887A0006`) nine minutes into play on 2026-12-11, so `nonbigr/runtime7` starts again from `556f726`, the build that ran 1 h 40 min and 55 min without a fault. |
| `40c32d5` | **Ray tracing shaders count rays only in diagnostics builds** (the six counting passes did a wave-wide vote and an atomic at 72 sites in every build; only diagnostics builds read them), and **every ray query skips procedural primitives** (254 queries; the runtime builds triangles only). After the idea of larp `91bd9f7` by xinsys, without its fp16 part. Not measured in game yet. |
| `eaed204` | **Frame generation's pacer thread and the submission thread no longer use the graphics queue at once**: one lock over every ExecuteCommandLists, Signal, Wait and Present on it, against a race in NVIDIA's driver (`nvwgf2umx.dll` crashes). larp `278c845` #5673 by larping-clanker. |
| `e8a7722` to `0215d1e` | Seven more fixes from larp, merged by hand where our code had moved: ray tracing builds in one batch that share scratch or destination memory get a barrier between them, and an update whose geometry or flags no longer match becomes a full build (gsucristo, #5464); shader cache files are synced before they are renamed into place, and a torn (empty) file is no longer moved into the shader pack (s3lverd, #4355, the pack check ours); pipelines kept by the commit guard sample the headroom when they finish (cjt42554-crypto, #4499); a relay keeps only what reached title memory (liam-mcelhaney122, #5122); the write-combined heap's locks and carded shadow copies (yaro, #5591, #5561); a twin copy's subresource range clamped (al-elessar, #5576). Not taken: #4726 (fixes a span cache we never took) and #5497 (marks the strides table static for the driver, but ours is written while lists run). |
| `c83ab3d` to `5341553` | Eight guards from larp: cross-queue ray tracing writes ordered against reads (gsucristo, #5507); the write-combined heap's locks kept balanced, shadows retired outside the buffer lock, table fills, texture subresource bounds and copy-back footprints checked (yaro, #5466, #5470, #5556, #5557, #5681); a periodic warning when dynamic descriptor slots run out (Saurabh Bhoir, #4967); queued retirements reported on a device loss (Youness El Alami, #5469). |
| `57f7afc`, `7b5825e`, `f3aa759` | A barrier before a copied acceleration structure is read (larp #5484 by yaro); rectangles' fourth vertex rounded to f16 ties-to-even (#5323 by Avttok); command allocators kept on the thread that reset them (#5573 by brutalizer69). |
| `8c33f40` | **A crash at a known title address says its cause and what helps** in the console and `crashes.log` (larp `4daa5d7` #5348 by bangforyourbuck-sudo; names and launchers made ours). |
| `68950a1` | The menu says ray-traced local shadows take effect at the next start, as they do (larp `f6ce6b9` #5260 by bangforyourbuck-sudo). |

## Tried and not taken

- **A faster mip-tail untiling** from an open upstream branch (2026-12-08): measured on the test PC
  (Ryzen 7 5800X3D), the small levels got 3.3x faster (1,001 to 301 ns at 64x64), but the full-size
  levels, which carry nearly all of a texture's bytes, got 2-4 % slower (2K RGBA8 mip 0: 437 to
  451 µs, three alternating rounds). A loss overall; dropped.
- **Ultrawide output and decal fix** from an AMD fork: only for output sizes other than 16:9.

## Tests

`cargo test --release --workspace` at `cffa400` (2026-12-11, RTX 4070 Ti, Rust 1.98.1, fat LTO):
**1285 passed, 0 failed**, 57 ignored (GPU benchmarks and machine-specific checks). Built with
the user folder remapped (`--remap-path-prefix`): the program names no user folder.

The runtime of 0.6.0 was played on the test PC: median 30.0 fps at the 30 cap with the
ray-traced shadows at their lowest, 32.9 at the 60 cap ([README](../../README.md#where-it-stands)).
First run of `19b8649` (2026-12-08): 45 minutes, no crash, the game held at 30.0 fps median with DLSS
frame generation 2x on a 60 Hz monitor, standing still in the world (nobody played).

## Playing it

[packaging/play](../../packaging/play/README.txt) and
[tools/assemble_play.py](../../tools/assemble_play.py) make a play folder: the runtime and its
replacement shaders from the build, DLSS / FSR / D3D12 copied from the upstream Windows package
(NonbigR does not ship NVIDIA's or AMD's files), `Play-NonbigR.cmd`, `options.ini`.
