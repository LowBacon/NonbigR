<p align="center">
  <img src="branding/NonbigR-logo-256.png" alt="NonbigR logo" width="168">
</p>

<h1 align="center">NonbigR</h1>

<p align="center">
  <b>Run your own copy of the Xbox Series build of GTA VI on a Windows PC.</b><br>
  One portable ZIP: extract, point it at your game, play. Its own runtime, measured on real hardware.
</p>

<p align="center">
  <a href="https://discord.gg/g6FZ9XwW8j"><img src="https://img.shields.io/badge/Discord-Join%20the%20Community-5865F2?logo=discord&logoColor=white" alt="Discord"></a>
  <a href="https://fluxer.gg/Z36ZMTp9"><img src="https://img.shields.io/badge/Fluxer-Community-ff3ea5" alt="Fluxer"></a>
  <a href="https://github.com/LowBacon/NonbigR/releases/latest"><img src="https://img.shields.io/github/v/release/LowBacon/NonbigR?label=download&color=48e4bc" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-8b5cf6" alt="License"></a>
  <a href="docs/WINDOWS_COMPATIBILITY.md"><img src="https://img.shields.io/badge/Windows-10%201809%2B%20%7C%2011%20x64-2de2e6" alt="Platform"></a>
  <a href="#-road-to-100--playable"><img src="docs/img/badge-playable.svg" alt="Playable build progress"></a>
</p>

## 🎯 Road to 100 % playable

<!-- board:start -->
### Overall: **93 %** of the way to a playable build

`█████████████████████████████████████░░░` **93.4 %** (updated 2026-12-09)

| | Area | Progress | Weight |
|:-:|---|---|--:|
| 🟢 | World frame rate (goal 30 fps) | `██████████████████░░` **90.3 %** (27.1 of 30) | 30 |
| ✅ | Shader programs pass Microsoft's validator | `████████████████████` **100 %** (25,694 of 25,694) | 12 |
| ✅ | Black or late textures | `████████████████████` **100 %** (done) | 6 |
| ✅ | GPU failure: host command list did not close (0x80070057) | `████████████████████` **100 %** (done) | 8 |
| ✅ | GPU device removed mid-game (0x887A0005) | `████████████████████` **100 %** (done) | 6 |
| ✅ | Crash after loading a save | `████████████████████` **100 %** (done) | 4 |
| ✅ | Pipelines made ahead (no stutter) | `████████████████████` **100 %** (88,516 of 88,516) | 5 |
| 🟢 | Reflections | `████████████████░░░░` **80 %** (seen in game) | 5 |
| 🟡 | Portable ZIP release (no launcher) | `████████████░░░░░░░░` **60 %** (fixed and waiting for a game test) | 5 |
| ✅ | Characters' heads | `████████████████████` **100 %** (done) | 4 |
| 🟢 | Hardware ray tracing (DXR 1.1) | `████████████████░░░░` **80 %** (seen in game) | 4 |
| ✅ | Character effects (decals, spatter, fire) | `████████████████████` **100 %** (71 of 71) | 3 |
| ✅ | Runtime tests | `████████████████████` **100 %** (1,285 of 1,285) | 3 |
| ✅ | Mouth animation | `████████████████████` **100 %** (done) | 3 |
| ✅ | F1 settings kept across restarts | `████████████████████` **100 %** (done) | 2 |
| ✅ | Tool tests | `████████████████████` **100 %** (129 of 129) | 2 |

<details>
<summary><b>Evidence for each area</b> (what was measured or seen, and when)</summary>

- **World frame rate (goal 30 fps)**: Counted since 2026-12-09: the owner's latest whole play session in the world, frames averaged, at the 30 cap (a stable 30 everywhere is the goal, so dense areas count too). 2026-12-09 evening, the latest: runtime f37bcd9 with ViceHook and Kerosene, RT shadows at their lowest, RTX 4070 Ti, 2560x1440, DLSS performance then quality, frame generation 2x: 20,600 frames over 152 five-second world samples (about 13 minutes), 27.1 fps on average (the figure counted here), median 28.7, 54 samples at 29.5 or more; 1% low 8.7 fps over the whole session (the longest frame, 3.2 s, is the title rebuilding its renderer for a changed setting). By draws a frame: 30.0 under 2,000, 29.6 at 2,000-4,000, 29.3 at 4,000-6,000, 27.7 at 6,000-8,000, 24.2 at 8,000-10,000, 21.5 above 10,000; the runtime's preparing time grows from 6.8 to 12.5 ms a frame with the draws, while the card is 76-83 % busy at the 30 cap. An earlier session that evening with every picture setting at its highest (DLSS native, ultra, texture distances up to 128x) fell to about 2 fps with the game at 20 GB of RAM and was stopped; its log was overwritten. Before, 2026-12-09, runtime f37bcd9 with F7 left to mods, Kerosene loaded, RT at its lowest, RTX 4070 Ti, 2560x1440 DLSS: 57,758 frames over 40 minutes, 24.8 fps on average (the figure counted here), median 25.3 over 467 five-second samples, 153 of them at 29.5 or more; 1% low 10.1 fps. The frame rate follows the draws a frame: 29.5 under 2,000, 27.3 at 4,000-6,000 (27.8 in the 4,000-5,500 band counted before), 20.1 at 8,000-10,000, 16.9 at 12,000-14,000, while the card stays 43-76 % busy: the CPU is the limit, and the runtime's preparing time on the title's threads grows to about 14 ms a frame at 10,000 draws. Frames over 250 ms: 6 while the world loaded, 3 later. Runtime c64912d takes upstream work against that cost; not yet measured in game. Before: 2026-12-07, NonbigR's runtime c415aa5, the owner's own play (no fixed route), RTX 4070 Ti, 2560x1440, DLSS 1488x832: with the title's ray tracing at its lowest, median 30.0 fps over 40 five-second world samples, 29.3 fps mean at 4,000 to 5,500 draws a frame (the figure counted here); with the title's default ray tracing, median 21.9 and 23.4 at the same draw count. The card is 75 to 94 % busy: GPU-bound. Not a steady 30: heavy scenes 26 to 29, dips to 10 to 16 while areas load. Earlier hands-free bench (2026-12-01, 0.4.4 runtime): 13.7 to 20.5. 2026-12-08, runtime 19b8649 with DLSS frame generation 2x on a 60 Hz monitor: the game held at 30 (frame generation shows 60): median 30.0, mean 29.8, 435 of 460 five-second samples at 29.5 or more, lowest 20.8, over 38 minutes standing in the world (not counted here: no one was playing). No stall over 0.5 s in the world. The session also showed the output made at 2560x1440 on a 1920x1080 monitor (fixed in b6144ea). 2026-12-08, the owner's own play on the story save (runtime b6144ea, 60 cap, RT at its lowest, DLSS balanced, frame generation off): the frame rate follows the draws a frame, 35.3 fps at 4,000, 29.5 at 5,000, 25.7 at 7,000, 24.4 at 10,000; the CPU is the limit there (Reflex never held a frame back, the card 65 to 88 % busy), and the runtime's own work is under a tenth of it (docs/PERFORMANCE.md). The counted figure, at 4,000 to 5,500 draws, stands.
- **Shader programs pass Microsoft's validator**: translate --validate of the title's shaders.rpf by NonbigR's runtime b6ededf (2026-12-09, as for this PC's card: NONBIGR_HOST_MAX_WAVE=32, the wave size the runtime takes from an NVIDIA card; Microsoft's dxil.dll 10.0.26100): 25,694 of 25,694 programs validate. 25,623 validate alone (vertex and pixel 14,247 of 14,247; compute 2,682 of 2,682, 5 of them by our own replacement code; mesh 8,694 of 8,765). The other 71 are the character effect mesh programs (ped decals, spatter, fire). Alone, their outputs pass D3D12's 32 KiB even at the lane count (66 values a vertex for 128 vertices, 33,792 bytes). From b6ededf (after VIctory 8fdfef0e by mikey) the runtime makes each one again for the pixel shader it is drawn with, keeping only the outputs that pixel shader reads, and they validate in that form. The same run with NONBIGR_PAIRS: 156 pairs (the 85 met in play with their pixel shaders, and all 71 with none), 156 linked, 156 validated, 156 pipelines made; the 85 quad mask variants too. The linked form is not yet seen in game. Earlier: 25,694 of 25,694 on the previous runtime (VIctory-NVIDIA, with mesh linking, 2026-12-01); on this runtime 25,623 alone at 0762adb, and 25,538 at c64912d, before two signature fixes (entries ordered as the validator writes them, 78 programs; one interpolation mode per packed row, 3) and before the wave size was given (2 water programs).
- **Black or late textures**: Done. Cause known (video memory full with frame generation). 0.4.1: gray stand-ins for every texture kind; Memory: Balanced. Seen in game by the player (reported 2026-12-04): no black textures in their own play test.
- **GPU failure: host command list did not close (0x80070057)**: Done. Cause found 2026-12-01 with the D3D12 debug layer: a texture copy from BC3 into BC7, which D3D12 refuses; now copied through a buffer. The failure appears in one bench log only, the diagnostic run before the fix (13:01); the 17 complete runs after the fix (2026-12-01 13:33 to 2026-12-02) have none.
- **GPU device removed mid-game (0x887A0005)**: Done. Found 2026-12-07: both of the owner's sessions that evening ended with 'host GPU device removed' (0x887A0005) after 5-7 minutes, at 25-27 fps and 5,000-6,800 draws (data\7952987A\crashes.log, logs\play.log). At start the runtime's advisor said the NVIDIA shader heap was at the driver's default 512 MiB, and nonbigr-runtime.exe nv-profile confirmed it: the one-time fix had not been applied on this PC. Fix in a build: Play-NonbigR.cmd now checks the heap at each start and offers the fix (nv-profile --mb 2048, through Windows' Administrator prompt). Waiting for a game test with the heap raised. Seen in game 2026-12-08: with the heap raised to 2048 MiB (nv-profile, the owner's Administrator approval), the next session ran 7 minutes (past the 5-7 minutes where both earlier ones crashed) and was closed normally, no crash logged. A longer session will confirm it. 2026-12-08 (runtime 19b8649, heap 2048 MiB, DLSS frame generation 2x on): 45 minutes, 38 of them in the world (the character standing, no one playing), no device removal, no error in the log; closed by the session. An hour of real play will close it. Closed 2026-12-08: with the heap at 2048 MiB, about 75 minutes of the owner's own play on the story save in three sessions (14 and 37 minutes on runtime b6144ea, about 25 more after it, by the saves' times), besides the 45 minutes standing: no device removal in any of them. data\7952987A\crashes.log has no entry after the second crash of 2026-12-07 (23:08), and no saved session log names a removed device.
- **Crash after loading a save**: Done. Fixed in 0.3.0. On 2026-12-01 and 12-02, 32 hands-free bench runs loaded the frozen save and ran their full time in the world with no crash reported (bench/runs). Of the runs that stopped early, none crashed after a load: two ended when the title suspended itself, one stopped while loading with an experimental switch on (NEW_BATCH).
- **Pipelines made ahead (no stutter)**: 2026-12-07: all 88,516 listed pipelines made on the first start (the upstream pipeline lists reused), about 30 minutes; measured: the NVIDIA driver takes 97 % of the workers' time, the translator 2.5 %. The next start loaded 60,775 in its first minute. In play one pipeline the game had not used before stalled a frame for 1.9 s (loaded from its blob, the driver's own cache missed).
- **Reflections**: Seen in game 2026-12-07 (the owner's video, ray tracing at its lowest, DLSS balanced): water reflects the sky and the sun's glints, wakes and foam drawn; no broken or blocky reflection in the 35 frames looked at. Mirrors, car paint and glass not yet checked. 2026-12-08, frames of the owner's video looked at again: car paint takes the sky's highlights and the shading of its shape (a white sedan, an SUV); a G-class SUV's rear window is drawn solid black with no reflection in two frames, which may be the car's tint or a missing reflection (not yet compared with the console). Mirrors not seen. 2026-12-09 evening, the owner's screenshot (runtime f37bcd9, DLSS performance, RT shadows lowest): rain puddles reflect the stairs, the fence and the trees above them in place, soft at that render size. The 16 regions errors of that session came at the two moments the title rebuilt its renderer for a changed setting (the upscaler mode, then reflection and ray-tracing structure quality), not during play.
- **Portable ZIP release (no launcher)**: 2026-12-07: NonbigR-0.6.0-windows.zip, made by tools/assemble_play.py: the runtime, its replacement shaders, DLSS/FSR/D3D12/VC runtime from the upstream Windows package, Play-NonbigR.cmd, options.ini (30 fps cap), HOW-TO-PLAY.txt, licences. Played from the same files' folder on the test PC; the ZIP itself not yet tried on a clean PC. The launcher is no longer released (its 10 releases removed; tags kept). 2026-12-08: NonbigR-0.6.1-windows.zip released (runtime f37bcd9, 267 entries, 126 MiB): its files checked for personal paths, saves and game files (none), extracted whole to a folder path with spaces and an accented letter. Still not played from a clean PC.
- **Characters' heads**: Done. Seen in game 2026-12-07 on NonbigR's runtime (the owner's recorded play, 25 frames looked at): faces in the intro cutscene's close-ups and the characters in the truck and on the boat drawn whole, no broken or stretched heads. Earlier fix: upstream 78978f86 in 0.4.1.
- **Hardware ray tracing (DXR 1.1)**: Seen in game 2026-12-07: host ray tracing on (DXR tier 1.2), RT shadows at the title's default and at its lowest both run; lowering them is worth about 6 fps (23.4 to 29.3 at the same draw count). 2026-12-09, runtime 3be1c81 (not yet seen in game): three guards after MiniXS f8cf6cc (Androtim, found by the tester Sott): an inline ray whose start distance is below 0 (undefined in DXR) or whose direction has length 0 is skipped, and the structure build reads no vertex of a geometry with none (it read past the buffer).
- **Character effects (decals, spatter, fire)**: All 71 character effect mesh programs (ped decals, spatter, fire) translate, link to their pixel shaders, validate and make pipelines on runtime b6ededf (2026-12-09, translate with NONBIGR_PAIRS: 156 of 156 pairs, and 85 of 85 quad mask variants; see Shader programs). 50 of them are the ones the game creates pipelines with, and those were made in play (checked again 2026-12-09 against the play folder's record after a 40-minute session across the map: created-shaders.bin, 6,685 mesh programs, read by translate --list). The game never creates the other 21 (it builds its whole set while loading), so they were checked without a pixel shader. Drawn with one that cannot be linked, a pair is made as translated, which drivers take. The linked form is not yet seen in game. Earlier: checked 2026-12-07 against the preload's record (76,595 pipelines) and 2026-12-08 against created-pipelines.bin (88,663).
- **Runtime tests**: cargo test --release --workspace (2026-12-10) on NonbigR's runtime cffa400 (upstream base 06c7b85, 125 commits on it, most of them other projects' work taken with their authors, named in THIRD-PARTY-NOTICES.txt): 1285 passed, 0 failed (nonbigr-gpu 546, nonbigr-hle 328, nonbigr-runtime 96, nonbigr-shader 102, nonbigr-game 65, other crates 148: formats 53, core 32, loader 26, pe 10, pipeline 18, shader sources 3, idle LDS reads 2, sources 2, SSR pre-passes 1, tiled shadows 1). Ignored by design: 57 (GPU benchmarks and machine-specific checks).
- **Mouth animation**: Done. Seen in game on 0.4.4 (2026-12-01): the new-game intro's cutscenes play with mouth movement and sound in time (player's report), confirmed by the player again on 2026-12-04.
- **F1 settings kept across restarts**: Done. Seen in game 2026-12-07: the play folder's data\7952987A\settings.ini, written by the F1 menu in an earlier run (DLSS, balanced, sharpening 1), was read at the next start and put in at the title's first settings apply (logs\play.log: '11 of 103 options set ... ours put in').
- **Tool tests**: 2026-12-07: cargo test -p nonbigr-launcher 90 passed; cargo test -p nonbigr-gfxdiag 13 passed (WARP); cargo test -p nonbigr-texture 14 passed; python tools/test_package_zip.py 12 passed. 0 failed.

</details>
<!-- board:end -->

### What is left for 100 %

An area reaches 100 % only once it is measured or seen working in the game. Nothing is marked done
on a guess.

| Area | Now | What gets it to 100 % |
|---|--:|---|
| World frame rate (goal 30 fps) | 90.3 % | Counted over the latest whole play session (27.1 fps average, 2026-12-09 evening). A steady 30 in dense areas, where the CPU is the limit (about 20 fps at 8,000-10,000 draws a frame, the card not busy). Next: runtime `c64912d`'s lighter per-draw work and `list_threads`, measured in game |
| Reflections | 80 % | Mirrors, car paint and glass checked in game |
| Hardware ray tracing | 80 % | A long session at the game's ray tracing settings with no ray-tracing errors in the log |
| Portable ZIP release | 60 % | The ZIP played on a clean PC |
| Game imports | 99.3 % | All 587 are bound and none is missing. The 4 bound in part (working-set figures, the default heap's addresses, a late commit into a large-page reservation, the audio heap's limits) done in full, each checked in a game run, as they change what the game is told about its memory |

### Where it stands

| | |
|---|---|
| 🎮 **Latest release** | [0.6.1](https://github.com/LowBacon/NonbigR/releases/latest): one portable ZIP, runtime `f37bcd9` |
| 🧪 **Newest preview** | [0.6.4 preview 1](https://github.com/LowBacon/NonbigR/releases/tag/v0.6.4-preview1): runtime `6178170`, every build since 0.6.3 preview 1 (texture detail steps down when the card's memory is full, ray tracing's counters on the card, streamed textures made off the submitting thread, NVIDIA sun-shadow fix). 1261 of 1261 tests pass; not yet measured in game |
| 📊 **Measured** | **30.0 fps** median at the 30 cap, **32.9** at the 60 cap, 13 minutes with no crash (RTX 4070 Ti, 1440p, DLSS balanced, ray-traced shadows at their lowest) |
| 🆕 **New in 0.6.1** | 213 more upstream runtime commits, output sized to your monitor, **draw later** instead of 1-2 s freezes, DLSS frame generation 2x for 60 on screen, DLSS model K, faster draw binding. 1087 of 1087 tests pass. Played on the test PC: 45 minutes standing with frame generation (held 30, 60 on screen), about 75 minutes of the owner's own play, no crash |

<details>
<summary><b>Latest measurements</b> (test PC, 2026-12-08)</summary>

<br>

RTX 4070 Ti 12 GB, Ryzen 7 5800X3D, 32 GB, output 2560x1440 (shrunk to the 1920x1080 monitor, found 2026-12-08), DLSS balanced (rendering 1488x832). The owner's
own play, five-second samples from the runtime's log.

| Setting | Median fps | Mean fps (4,000-5,500 draws a frame) |
|---|---:|---:|
| The game's ray tracing at its default | 21.9 | 23.4 |
| The game's ray-traced shadows at their lowest | **30.0** | **29.3** |

| Session | Length | Median fps | Mean | Samples at 29.5+ | Crash |
|---|---:|---:|---:|---:|:-:|
| 30 cap, RT shadows lowest | 7 min | **30.0** | 29.1 | 30 of 39 | none |
| 60 cap, same settings | 13.3 min | **32.9** | 32.4 | 110 of 129 | none |
| Next build, frame generation 2x on a 60 Hz monitor, standing still | 38 min | **30.0** (held) | 29.8 | 435 of 460 | none |
| 2026-12-09, `f37bcd9` + Kerosene, 30 cap, RT lowest, played across the map | 40 min | **25.3** | 24.8 | 153 of 467 | none |
| 2026-12-09 evening, `f37bcd9`, 30 cap, RT lowest, DLSS performance then quality, frame generation 2x | 13 min | **28.7** | 27.1 | 54 of 152 | none |

- **The graphics card is the limit**: 75-94 % busy, 90 % median at the 60 cap. Lowering the
  ray-traced shadows is worth about 6 fps. Heavy scenes still drop to 26-29, and lower while areas load.
- **Stalls**: four of 1.1-1.7 s at the 30 cap, four over 0.5 s at the 60 cap. From the logs: about
  ten pipelines a session were first met in play and compiled while the whole frame waited. Draw
  later, in 0.6.1, is the fix.
- **First start**: the game's ~88,500 pipelines are compiled once, about 30 minutes; 97 % of that is
  NVIDIA's driver, 2.5 % NonbigR's translator. Later starts load 60,775 in their first minute.
- **Hold 30** (render size following the frame rate) was measured and taken out: each step froze
  the picture 2.3-2.6 s and the smaller sizes did not raise the frame rate.

How it was measured: [docs/PERFORMANCE.md](docs/PERFORMANCE.md).

</details>

<details>
<summary><b>New in 0.6.1</b> (2026-12-08)</summary>

<br>

- **Output sized to your monitor**: with resolution at `default` the game used its own 3840x2160 and every frame was shrunk to fit a smaller screen. Now it uses the largest 16:9 size that fits the monitor (1920x1080 on a 1080p screen). The test PC had been making 2560x1440 for a 1920x1080 monitor: 78 % more pixels than it shows. `NONBIGR_RESOLUTION_FIT=0` keeps the game's own.
- **Where heavy scenes lose time, measured** ([PERFORMANCE.md](docs/PERFORMANCE.md)): the fps follows the
  draws a frame (30-38 under 5,000, 23-25 at 8,000-12,000) and the CPU is the limit; the runtime's own
  work is under a tenth of it. Frame generation costs the game 15-30 % of its own frames there.
- **Reverb on AVX2**: the game's convolution reverb, on its busiest thread, runs eight lanes wide with
  the same samples; 28-49 % faster offline at 32-64 partitions. Not yet seen in game.
- **Faster draw binding**: the runtime finds which bound views a change to the game's memory meets by
  looking them up in start order instead of testing every one; 2x to over 1,000x faster offline, the
  same results. Not yet seen in game.
- **Benchmark figures and a safe bench**: 1% and 0.1% lows and counts of frames over 33.3/50/100 ms in
  the log (seen in game 2026-12-08); `tools/play-bench.ps1` measures a setting on its own copy of your
  data, never on it.
- **No false sound warning at exit**: closing the game no longer logs that it found no audio output.
- **Draw later** (F1 → Frames → Pipeline wait per frame): a draw whose pipeline is met for the first
  time in play is left out until a worker has made it, and the frame goes on, instead of the whole
  picture freezing 1-2 s. Compute and bake work still wait, and everything waits during a first start.
- **DLSS frame generation 2x with NVIDIA Reflex**: one generated picture between each two of the
  game's, so the screen can show about twice the game's rate (60+ from 30-33) with a little more
  input delay. RTX 40 and 50 cards.
- **DLSS model K by default** (F1 → Upscaling → DLSS model): 2-7 % faster than M on RTX 40 cards at
  quality and balanced in published tests, nearly as sharp. M and L are one click away.
- **Faster starts after a settings change**: the frame cap, pacing, DLSS model and other play
  switches no longer throw away the list that lets a start skip the ~60,000 pipelines on disk.
- **213 upstream runtime commits since 0.6.0**, among them empty command lists not submitted, repeated state
  skipped, held queue waits keeping their fence, ray-traced index buffers sized from every block,
  DLSS frame generation history resets, the `lod_scale` setting held for the whole session, and a
  pipeline cache file written by another worker read as a hit.
- Tried and dropped: a faster mip-tail untiling, measured 2-4 % slower on full-size texture levels.

</details>

<details>
<summary><b>Component by component</b></summary>

<br>

| | Component | State |
|:-:|---|---|
| 🟢 | **Runtime in 0.6.0** | Played: 30.0 fps median at the 30 cap with RT shadows lowest, 21.9 at the game's default |
| 🟢 | **0.6.1 runtime** (draw later, frame generation, DLSS K) | 1087 of 1087 tests pass; released as the ZIP; played on the story save, measured in [PERFORMANCE.md](docs/PERFORMANCE.md) |
| 🟡 | **Portable ZIP** | Played from the same files on the test PC; not tried on a clean PC |
| ✅ | **Pipelines made ahead**: 88,516 of 88,516 | Seen in game |
| ✅ | **Shader translation**: every program translates; 25,694 of 25,694 pass Microsoft's validator (25,623 alone; the 71 character effect mesh programs over D3D12's 32 KiB as made for their pixel shaders from `b6ededf`) | Checked offline, 2026-12-09 |
| ✅ | **Crash after loading a save**, **black or late textures**, **mouth animation**, **characters' heads**, **GPU failure `0x80070057`**, **F1 settings kept** | Seen in game |
| ✅ | **No game files shipped**; the game reaches only this PC | Done |
| ✅ | **GPU device removed (`0x887A0005`)** | Two crashes at the 512 MiB default heap; at 2048 MiB none in about 75 minutes of play and 45 standing (2026-12-08). The play script checks the heap at every start |
| 🟢 | **Reflections on water**, **hardware ray tracing** | Seen in game; mirrors, car paint and glass not checked |
| 🟡 | **F1 menu and F3 panel in NonbigR's look** | Built; rendered offline, not yet seen in game |
| 🔴 | **A steady 30 in heavy scenes** | Not reached: 23-25 at 8,000-10,000 draws a frame, where the CPU is the limit; lower while areas load |
| ⚪ | **AMD and Intel cards**, **missions**, **input lag** | Not tested |

✅ done · 🟢 seen working in game · 🟡 in a build, not yet tested in game · ⚪ not tested · 🔴 not done

</details>

[![progress map](docs/img/progress-map.svg)](docs/PROGRESS.md)

<sub>The overall figure is the weighted average of the areas in [docs/progress.json](docs/progress.json). Each area counts its measured ratio where one exists, otherwise its step on the scale of [docs/STATUS.md](docs/STATUS.md): found 20 %, cause known 40 %, fix in a build 60 %, seen in game 80 %, done 100 %. Frame rate weighs most, because the goal is 30 fps. [History](docs/PROGRESS_HISTORY.md) · [Roadmap](docs/ROADMAP.md) · [Changelog](CHANGELOG.md)</sub>

### Next steps

1. Play 0.6.1 at the monitor's own size (1920x1080, DLSS quality) with draw later on: frame rate, stalls (the log's `drawn_late_total`), the picture.
2. The ray-traced shadows' cost on the card, pass by pass, for a steady 30 where the card is the limit.
3. The draw-binding build (`3d22e6a`) against `ec1f632` in game, with `tools/play-bench.ps1`.
4. Mirrors, car paint and glass.
5. The 0.6.1 ZIP on a clean PC.

---

<p align="center">
  <a href="https://github.com/LowBacon/NonbigR/releases/latest"><b>⬇ Download</b></a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#-road-to-100--playable">Progress</a> ·
  <a href="#in-the-game">Keys and settings</a> ·
  <a href="#troubleshooting">Troubleshooting</a> ·
  <a href="#faq">FAQ</a> ·
  <a href="https://discord.gg/g6FZ9XwW8j">Discord</a> ·
  <a href="https://fluxer.gg/Z36ZMTp9">Fluxer</a>
</p>

<p align="center"><sub>NonbigR contains <b>no game files</b> and never modifies, uploads or redistributes them. You need your own legally obtained copy of the game's Xbox Series files. NonbigR does not bypass DRM, encryption or licensing. It is an independent project, not made, endorsed or supported by the game's publisher or by Microsoft.</sub></p>

---

<h2 align="center">▶️ Play</h2>

## Contents

| ▶️ Play | 🔧 Under the hood |
|---|---|
| [System requirements](#system-requirements) · [Quick start](#quick-start) | [What NonbigR is](#what-nonbigr-is) · [How it works](#how-it-works) |
| [In the game](#in-the-game) · [Troubleshooting](#troubleshooting) | [Graphics, ray tracing and upscaling](#graphics-ray-tracing-and-upscaling) |
| [Known limitations](#known-limitations) · [FAQ](#faq) | [Network, privacy and safety](#network-privacy-and-safety) |
| [Reporting a problem](#reporting-a-problem) | [Build from source](#build-from-source) · [Testing](#testing) · [Third party](#third-party) |

## System requirements

| | Minimum | Tested |
|---|---|---|
| Windows | Windows 10 version 1809 (build 17763), 64-bit | Windows 11 24H2 or later |
| Processor | 64-bit, 8 threads | AMD Ryzen 7 5800X3D (16 threads) |
| Graphics | Direct3D 12 with mesh shaders, Shader Model 6.6 and ray tracing, 8 GB | NVIDIA GeForce RTX 4070 Ti, 12 GB |
| Memory | 16 GB | 32 GB |
| Disk | About 10 GB free beside the ZIP for its caches, on an SSD | NVMe SSD |
| Game | Your own Xbox Series X\|S copy: a folder with `game_scarlett_master.exe` | |

NVIDIA cards are the tested ones. Others may run but are not tested by this project. Use a current
graphics driver.

## Quick start

1. **Download** `NonbigR-<version>-windows.zip` from
   [Releases](https://github.com/LowBacon/NonbigR/releases/latest). Check it against the SHA-256 on
   the release page: `Get-FileHash .\NonbigR-*-windows.zip`.
2. **Extract** it to a folder with about 10 GB free (not under Program Files).
3. **Open `game-dir.txt`** and replace its one line with your game folder, the one with
   `game_scarlett_master.exe` (for example `D:\Games\GTA6.Xbox`).
4. **Double-click `Play-NonbigR.cmd`** (`Play-NonbigR-SeriesS.cmd` on cards with 8 GB or less).
   On NVIDIA cards it checks the driver's shader memory at every start. While that is still at its
   default, it offers the one-time fix: answer **Y**, and Windows asks for Administrator rights once.
   Without the fix the game can stop with `0x887A0005` after a few minutes.

> [!NOTE]
> **The first start is slow, once.** Your graphics driver compiles the game's shader pipelines:
> about 30 minutes on a Ryzen 7 5800X3D with an RTX 4070 Ti. You can play during it, with stutters;
> a counter shows at the top. Later starts take about a minute. A new NonbigR version or a new
> graphics driver compiles again. NVIDIA Control Panel → Manage 3D settings → Shader Cache Size →
> **Unlimited** keeps them.

> [!TIP]
> **For 30 fps** on a card like the RTX 4070 Ti: F1 → Shadows → the ray-traced shadows at their
> lowest, and "Ray-tracing structure quality" at low.

> [!IMPORTANT]
> Back up the `data\` folder (your saves and settings) before trying a new version.

## In the game

| Key | What it does |
|---|---|
| **F1** (or F10) | Settings: display, controls, upscaling (DLSS / FSR, DLSS model), frames (frame generation, draw later, pacing), quality, shadows, textures, water, memory, HUD. Saved in `data\`. |
| **F3** (or F9) | Performance panel (small, medium, off): fps coloured against 30, frame time, the share of the last minute held at 30, 1 % and 0.1 % lows, a graph, CPU, GPU, RAM, VRAM, ray tracing, upscaler, pipelines. |
| **F7** | First person in 0.6.1 and 0.6.2-preview1. Later builds leave F7 to mods (Kerosene opens its menu with it); first person stays in F1 → Picture. |

<details>
<summary><b><code>options.ini</code> and the folder</b></summary>

<br>

`options.ini` is read at each start:

| Key | Default | What it does |
|---|---|---|
| `frame_rate` | `30` | Frames a second the game aims for: 30, 40 or 60. |
| `stream_budget` | `default` | The game's budget for streamed textures and geometry in MB; lower it for cards whose memory fills. |
| `wait_at_menu` | `no` | `yes` holds the game at its first screen until every pipeline is compiled. |

| Folder | What |
|---|---|
| `bin\` | The runtime, its replacement shaders, DLSS, FSR, Direct3D 12, `launch.ps1` |
| `cache\` | Translated shaders and compiled pipelines. May be deleted; it is made again, slowly |
| `data\` | The game's saves and NonbigR's settings: back it up |
| `logs\` | `play.log` of the last start: send it with a bug report |

</details>

## Troubleshooting

| Symptom | What to do |
|---|---|
| "no game at ..." | `game-dir.txt` does not point at the folder with `game_scarlett_master.exe`. |
| The game stops with `0x887A0005` | The NVIDIA shader heap is at its default. Answer **Y** when `Play-NonbigR.cmd` offers the fix, or once, in an Administrator PowerShell in the folder: `& ".\bin\nonbigr-runtime.exe" nv-profile --mb 2048` (`--mb 1024` on 8 GB cards). |
| Very slow first start, stutters | The pipelines are being compiled (the counter at the top), once. Set Shader Cache Size to Unlimited in the NVIDIA Control Panel so they are kept. |
| Under 30 fps | F1 → Shadows: the ray-traced shadows at their lowest. F1 → Upscaling: performance. |
| Black or late textures | Video memory is full: lower `stream_budget` in `options.ini`, or use `Play-NonbigR-SeriesS.cmd`. |
| Anything else | See [Reporting a problem](#reporting-a-problem). |

Full guide: [docs/user/TROUBLESHOOTING.md](docs/user/TROUBLESHOOTING.md).

## Known limitations

- A steady 30 fps is not reached in heavy scenes (26-29) or while areas load, and not with the
  game's default ray tracing (median 21.9). The graphics card is the limit.
- Holding 30 needs the ray-traced shadows below the console's own setting, so the picture is not
  yet 1:1 with the console.
- A pipeline the game has never used can stall a frame once while it compiles (draw later, in
  0.6.1, leaves that draw out until it is made instead).
- Only NVIDIA cards are tested. Mirrors, car paint and glass are not checked. The ZIP has not been
  tried on a clean PC.

More: [docs/KNOWN_ISSUES.md](docs/KNOWN_ISSUES.md).

## FAQ

**Does NonbigR include the game?** No. You need your own copy of the Xbox Series files. NonbigR
only reads them and writes nothing into the game folder.

**Is it emulation?** Not of the processor. The console's CPU is x86-64 like a PC's, so the game's
code runs directly. NonbigR stands in for the console's system and translates its graphics to
Direct3D 12 ([how it works](#how-it-works)).

**Why does the first start take 30 minutes?** The graphics driver compiles about 88,500 pipelines
for your card, once. 97 % of that time is inside the driver.

**Can I get 60 fps?** The game itself runs at 30-33 on the test PC. DLSS frame generation 2x (RTX 40
and 50) can show 60+ on screen: in 0.6.1 it held the game at 30 with 60 shown on a 60 Hz monitor
(45 minutes, 2026-12-08), but in heavy scenes it costs the game 15-30 % of its own frames.

**AMD or Intel?** They may run, but only NVIDIA is tested. FSR upscaling and FSR frame generation
are in the F1 menu.

**Where are my saves?** In `data\` beside `Play-NonbigR.cmd`. Back it up before a new version.

**Does it go online?** No. The runtime refuses every outside connection the game tries, and NonbigR
itself downloads and sends nothing.

## Reporting a problem

On [Discord](https://discord.gg/g6FZ9XwW8j) or [Fluxer](https://fluxer.gg/Z36ZMTp9), or as a
[GitHub issue](https://github.com/LowBacon/NonbigR/issues), send:

1. `logs\play.log` from the start that went wrong (and `data\7952987A\crashes.log` if there is one).
2. Your graphics card, its driver version, and the NonbigR version.
3. What you did just before, and what you saw.

---

<h2 align="center">🔧 Under the hood</h2>

## What NonbigR is

Xbox Series consoles have an x86-64 AMD processor, the same kind a PC has, so the game's own machine
code can run on a PC directly, with no CPU emulation. What a PC lacks is the console's operating
system and its GPU. A **runtime** fills that gap: it loads the game's executable, answers its calls
into the console's system libraries, and translates its graphics work, both commands and shaders,
to **Direct3D 12**.

NonbigR is that runtime, shipped as **one portable ZIP**:

| Part | What it is |
|---|---|
| **`nonbigr-runtime.exe`** | The runtime: the console's code run on the PC, its graphics on Direct3D 12 with ray tracing, DLSS, FSR and frame generation, even frame pacing, the F1 menu and the F3 panel. Source and every change: [patches/nonbigr-runtime-current](patches/nonbigr-runtime-current/README.md). |
| **`Play-NonbigR.cmd`** | Starts the game as a Series X (`Play-NonbigR-SeriesS.cmd`: as a Series S) with what `options.ini` says, after checking the NVIDIA shader heap. |
| **In the ZIP too** | The runtime's replacement shaders, NVIDIA DLSS, AMD FSR, the Direct3D 12 Agility SDK, the Visual C++ runtime, [HOW-TO-PLAY.txt](packaging/play/HOW-TO-PLAY.txt), licences and notices. |

No installer, nothing downloaded at start, nothing written outside the folder you extract to.

## How it works

```
 your game folder                 NonbigR folder (the ZIP)
 game_scarlett_master.exe  ──►    Play-NonbigR.cmd → bin\launch.ps1 (options.ini, game-dir.txt)
 *.rpf archives  (read only)                     │  starts
                                                 ▼
                                  bin\nonbigr-runtime.exe
   nonbigr-loader   loads the console executable, maps its sections, resolves its imports
   nonbigr-hle      answers the console's system calls (memory, files, threads, audio, input,
                    networking kept to this PC only), the F1 menu
   nonbigr-gpu      the console's D3D12.X command lists → Direct3D 12 on your card: resources,
                    descriptors, copies, ray tracing, DLSS / FSR, frame pacing, the F3 panel
   nonbigr-shader   console RDNA 2 shader machine code → DXIL, checked by Microsoft's
                    validator, cached in cache\
                                                 ▼
                                  Direct3D 12 → your graphics card
```

## Graphics, ray tracing and upscaling

- **Shaders.** The console's GPU programs are translated from RDNA 2 machine code to DXIL, and each
  one is checked by Microsoft's DXIL validator before it is cached. Your driver compiles the
  pipelines once and keeps them.
- **Ray tracing.** The game's own ray tracing runs on the card's RT cores (DXR). How much of it runs
  is the game's own setting (F1 → Shadows): the ray-traced shadows and the ray-tracing structure
  quality. They decide most of the frame rate.
- **Upscaling.** NVIDIA DLSS (models K, M, L) or AMD FSR in place of the game's own upscaler, from
  native to ultra performance, with NVIDIA Image Scaling sharpening under DLSS.
- **Frame generation.** DLSS (RTX 40 and 50), FSR or MVFG (any card), in F1 → Picture.
- **Frame pacing.** Even pacing, on by default: a frame begins at least one interval after the last
  and is never begun early to catch up.
- **Draw later.** A first-time pipeline compile no longer freezes the picture; that one draw waits
  for it instead.

## Network, privacy and safety

- **The game reaches only this PC.** The runtime refuses every outside connection and name lookup
  the game tries. This is always on; no switch turns it off.
- **NonbigR downloads nothing and sends nothing.** No telemetry, no accounts.
- **The game folder is only read.** Caches, saves and logs stay in the folder you extracted to.

## Build from source

You need Rust (stable, `x86_64-pc-windows-msvc`), the Visual Studio 2022 Build Tools with
*Desktop development with C++*, Git and Python 3.

**The runtime**: the upstream source (see [Third party](#third-party)) at the commit in
[BASE.txt](patches/nonbigr-runtime-current/BASE.txt), with NonbigR's patch:

```powershell
git clone <upstream repository from Third party> nonbigr-runtime
cd nonbigr-runtime
git checkout (Get-Content ..\NonbigR\patches\nonbigr-runtime-current\BASE.txt)
git apply ..\NonbigR\patches\nonbigr-runtime-current\nonbigr-runtime.patch
cargo build --release -p nonbigr-runtime
# -> target\release\nonbigr-runtime.exe
```

**The ZIP's folder**: the runtime, its replacement shaders, and the DLSS / FSR / D3D12 / Visual C++
files from the upstream Windows package, which this repository does not ship:

```powershell
python tools/assemble_play.py --tree <runtime checkout> --package <upstream Windows package folder> --out <new folder>
```

More: [docs/dev/DEVELOPMENT.md](docs/dev/DEVELOPMENT.md). The earlier launcher's source
(`crates/nonbigr-launcher`) stays here but is no longer released.

## Testing

Everything here runs without the game.

| Suite | Command | Last result |
|---|---|---|
| **The runtime**, whole workspace | `cargo test --release --workspace` in its checkout | ✅ 1232 of 1232, 0 failed, 56 ignored by design (GPU benchmarks, machine-specific checks), `3be1c81`, 2026-12-09 |
| ZIP packaging tool | `python tools/test_package_zip.py` | ✅ 12 of 12, 2026-12-08 |
| Graphics checks (WARP) | `cargo test -p nonbigr-gfxdiag` | ✅ 13 of 13, 2026-12-07 |
| Texture decoding | `cargo test -p nonbigr-texture` | ✅ 14 of 14, 2026-12-07 |
| Shader census (your game files) | `nonbigr-runtime translate --validate <game>\shaders.rpf` with `NONBIGR_HOST_MAX_WAVE=32` | 25,694 of 25,694 validated (25,623 alone, the 71 character effect programs as linked pairs: 156 of 156 pairs with `NONBIGR_PAIRS`), `b6ededf`, 2026-12-09 |
| Game imports (your game files) | `nonbigr-runtime run <game>\game_scarlett_master.exe` (binds, starts nothing); [tools/audit_imports.py](tools/audit_imports.py) | ✅ 587 of 587 bound, 0 missing; 583 in full, 4 in part, `0762adb`, 2026-12-09 |
| Shader census, programs one by one | `nonbigr-runtime.exe translate --validate <game>\shaders.rpf` | 26,084 of 26,084 translated, 25,540 validated alone, 2026-12-08. The rest are checked as linked pairs, which is what the game makes: all 88,516 listed pipelines were made in game with none failing |

## Third party

NonbigR's runtime is built on open-source work under the GPL-3.0-or-later. Everyone whose work is
in this build is named, with thanks, in
[THIRD-PARTY-NOTICES.txt](packaging/play/THIRD-PARTY-NOTICES.txt) (also in every ZIP). The base
commit and every change made on it: [patches/nonbigr-runtime-current](patches/nonbigr-runtime-current).

- **Darner**, **[VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)**,
  **[VIctory](https://github.com/Marvisak/VIctory)**, **[foxhound](https://github.com/readmet3xt-lab/foxhound)**:
  the runtimes NonbigR's earlier builds descend from, and their contributors.
- **[Arbor-mix](https://github.com/0Arbor0/Arbor-mix)** and
  **[victory-gta6](https://github.com/fxceless/victory-gta6)**: profiles and fixes NonbigR's earlier
  builds used.
- NVIDIA DLSS, AMD FidelityFX, the Direct3D 12 Agility SDK and the Visual C++ runtime: their makers,
  under their own licences ([THIRD-PARTY-NOTICES.txt](packaging/play/THIRD-PARTY-NOTICES.txt)).

## License

NonbigR is free software under the [GNU General Public License v3.0 or later](LICENSE). The logo is
the project owner's artwork. NVIDIA DLSS and AMD FidelityFX belong to their makers and are not part
of this repository.

<p align="center"><a href="https://github.com/LowBacon/NonbigR"><b>github.com/LowBacon/NonbigR</b></a> · <a href="https://discord.gg/g6FZ9XwW8j"><b>Join the NonbigR Discord</b></a> · <a href="https://fluxer.gg/Z36ZMTp9"><b>Join us on Fluxer</b></a></p>
