<p align="center">
  <img src="branding/NonbigR-logo-256.png" alt="NonbigR logo" width="168">
</p>

<h1 align="center">NonbigR</h1>

<p align="center">
  <b>Run your own copy of the Xbox Series build of GTA VI on a Windows PC.</b><br>
  One portable ZIP: extract, point it at your game, play. Built on larp, measured on real hardware.
</p>

<p align="center">
  <a href="https://discord.gg/g6FZ9XwW8j"><img src="https://img.shields.io/badge/Discord-Join%20the%20Community-5865F2?logo=discord&logoColor=white" alt="Discord"></a>
  <a href="https://fluxer.gg/Z36ZMTp9"><img src="https://img.shields.io/badge/Fluxer-Community-ff3ea5" alt="Fluxer"></a>
  <a href="https://github.com/LowBacon/NonbigR/releases/latest"><img src="https://img.shields.io/github/v/release/LowBacon/NonbigR?label=download&color=48e4bc" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-8b5cf6" alt="License"></a>
  <a href="docs/WINDOWS_COMPATIBILITY.md"><img src="https://img.shields.io/badge/Windows-10%201809%2B%20%7C%2011%20x64-2de2e6" alt="Platform"></a>
  <a href="#road-to-a-100--playable-build"><img src="docs/img/badge-playable.svg" alt="Playable build progress"></a>
</p>

<p align="center">
  <a href="https://github.com/LowBacon/NonbigR/releases/latest"><b>Download</b></a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#in-the-game">In the game</a> ·
  <a href="#current-status">Progress</a> ·
  <a href="#troubleshooting">Troubleshooting</a> ·
  <a href="https://discord.gg/g6FZ9XwW8j">Discord</a> ·
  <a href="https://fluxer.gg/Z36ZMTp9">Fluxer</a>
</p>

<p align="center"><sub>NonbigR contains <b>no game files</b> and never modifies, uploads or redistributes them. You need your own legally obtained copy of the game's Xbox Series files. NonbigR does not bypass DRM, encryption or licensing. It is an independent project, not made, endorsed or supported by the game's publisher or by Microsoft.</sub></p>

---

<h2 align="center">📈 Progress</h2>

## Current status

<!-- board:start -->
### Overall: **91 %** of the way to a playable build

`████████████████████████████████████░░░░` **90.8 %** (updated 2026-12-08)

| | Area | Progress | Weight |
|:-:|---|---|--:|
| 🟢 | World frame rate (goal 30 fps) | `███████████████████░` **97.7 %** (29.3 of 30) | 30 |
| ✅ | Shader programs pass Microsoft's validator | `████████████████████` **100 %** (25,694 of 25,694) | 12 |
| ✅ | Black or late textures | `████████████████████` **100 %** (done) | 6 |
| ✅ | GPU failure: host command list did not close (0x80070057) | `████████████████████` **100 %** (done) | 8 |
| 🟢 | GPU device removed mid-game (0x887A0005) | `████████████████░░░░` **80 %** (seen in game) | 6 |
| ✅ | Crash after loading a save | `████████████████████` **100 %** (done) | 4 |
| 🔴 | White screen while driving | `████░░░░░░░░░░░░░░░░` **20 %** (found) | 4 |
| ✅ | Pipelines made ahead (no stutter) | `████████████████████` **100 %** (88,516 of 88,516) | 5 |
| 🟢 | Reflections | `████████████████░░░░` **80 %** (seen in game) | 5 |
| 🟡 | Portable ZIP release (no launcher) | `████████████░░░░░░░░` **60 %** (fixed and waiting for a game test) | 5 |
| ✅ | Characters' heads | `████████████████████` **100 %** (done) | 4 |
| 🟢 | Hardware ray tracing (DXR 1.1) | `████████████████░░░░` **80 %** (seen in game) | 4 |
| 🟡 | Character effects (decals, spatter, fire) | `██████████████░░░░░░` **70.4 %** (50 of 71) | 3 |
| ✅ | Runtime tests | `████████████████████` **100 %** (1,054 of 1,054) | 3 |
| ✅ | Mouth animation | `████████████████████` **100 %** (done) | 3 |
| ✅ | F1 settings kept across restarts | `████████████████████` **100 %** (done) | 2 |
| ✅ | Tool tests | `████████████████████` **100 %** (129 of 129) | 2 |

<details>
<summary><b>Evidence for each area</b> (what was measured or seen, and when)</summary>

- **World frame rate (goal 30 fps)**: 2026-12-07, the larp-based runtime c415aa5, the owner's own play (no fixed route), RTX 4070 Ti, 2560x1440, DLSS 1488x832: with the title's ray tracing at its lowest, median 30.0 fps over 40 five-second world samples, 29.3 fps mean at 4,000 to 5,500 draws a frame (the figure counted here); with the title's default ray tracing, median 21.9 and 23.4 at the same draw count. The card is 75 to 94 % busy: GPU-bound. Not a steady 30: heavy scenes 26 to 29, dips to 10 to 16 while areas load. Earlier hands-free bench (2026-12-01, 0.4.4 runtime): 13.7 to 20.5.
- **Shader programs pass Microsoft's validator**: Offline census with mesh linking (2026-12-01): 25,694 of 25,694 programs emitted and validated by dxil.dll (vertex/pixel 14,247, compute 2,682, mesh 8,765). The last one, the adaptive shadow tracer CS_TraceShadowRays_FullAdaptive, was fixed in the translator (a lane mask joined with a number); validated offline, not yet seen in game.
- **Black or late textures**: Done. Cause known (video memory full with frame generation). 0.4.1: gray stand-ins for every texture kind; Memory: Balanced. Seen in game by the player (reported 2026-12-04): no black textures in their own play test.
- **GPU failure: host command list did not close (0x80070057)**: Done. Cause found 2026-12-01 with the D3D12 debug layer: a texture copy from BC3 into BC7, which D3D12 refuses; now copied through a buffer. The failure appears in one bench log only, the diagnostic run before the fix (13:01); the 17 complete runs after the fix (2026-12-01 13:33 to 2026-12-02) have none.
- **GPU device removed mid-game (0x887A0005)**: Found 2026-12-07: both of the owner's sessions that evening ended with 'host GPU device removed' (0x887A0005) after 5-7 minutes, at 25-27 fps and 5,000-6,800 draws (data\7952987A\crashes.log, logs\play.log). At start the runtime's advisor said the NVIDIA shader heap was at the driver's default 512 MiB, and nonbigr-runtime.exe nv-profile confirmed it: the one-time fix had not been applied on this PC. Fix in a build: Play-NonbigR.cmd now checks the heap at each start and offers the fix (nv-profile --mb 2048, through Windows' Administrator prompt). Waiting for a game test with the heap raised. Seen in game 2026-12-08: with the heap raised to 2048 MiB (nv-profile, the owner's Administrator approval), the next session ran 7 minutes (past the 5-7 minutes where both earlier ones crashed) and was closed normally, no crash logged. A longer session will confirm it.
- **Crash after loading a save**: Done. Fixed in 0.3.0. On 2026-12-01 and 12-02, 32 hands-free bench runs loaded the frozen save and ran their full time in the world with no crash reported (bench/runs). Of the runs that stopped early, none crashed after a load: two ended when the title suspended itself, one stopped while loading with an experimental switch on (NEW_BATCH).
- **White screen while driving**: Two hypotheses, neither confirmed: the descriptor heap cap (the game asks for 1,245,184 view slots, NVIDIA cards allow 1,000,000; the runtime logs 'title slot past the host heap' the first time a view past its share is used), or DLSS history after a bad frame. No bench log shows the heap message; none of them is a drive. 2026-12-08: in the owner's 13-minute session (larp-based runtime) the runtime's warning for a title view slot past the host heap ('a title slot past its end') never fired: the game used no slot past the 606,782 the NVIDIA heap leaves it, so the heap cap did not cut anything there.
- **Pipelines made ahead (no stutter)**: 2026-12-07: all 88,516 listed pipelines made on the first start (larp's lists reused), about 30 minutes; measured: the NVIDIA driver takes 97 % of the workers' time, the translator 2.5 %. The next start loaded 60,775 in its first minute. In play one pipeline the game had not used before stalled a frame for 1.9 s (loaded from its blob, the driver's own cache missed).
- **Reflections**: Seen in game 2026-12-07 (the owner's video, ray tracing at its lowest, DLSS balanced): water reflects the sky and the sun's glints, wakes and foam drawn; no broken or blocky reflection in the 35 frames looked at. Mirrors, car paint and glass not yet checked.
- **Portable ZIP release (no launcher)**: 2026-12-07: NonbigR-0.6.0-windows.zip, made by tools/assemble_play.py: the runtime, its replacement shaders, DLSS/FSR/D3D12/VC runtime from larp's package, Play-NonbigR.cmd, options.ini (30 fps cap), HOW-TO-PLAY.txt, licences. Played from the same files' folder on the test PC; the ZIP itself not yet tried on a clean PC. The launcher is no longer released (its 10 releases removed; tags kept).
- **Characters' heads**: Done. Seen in game 2026-12-07 on the larp-based runtime (the owner's recorded play, 25 frames looked at): faces in the intro cutscene's close-ups and the characters in the truck and on the boat drawn whole, no broken or stretched heads. Earlier fix: upstream 78978f86 in 0.4.1.
- **Hardware ray tracing (DXR 1.1)**: Seen in game 2026-12-07: host ray tracing on (DXR tier 1.2), RT shadows at the title's default and at its lowest both run; lowering them is worth about 6 fps (23.4 to 29.3 at the same draw count).
- **Character effects (decals, spatter, fire)**: Programs whose real pairs (85, recorded in play) link, validate and make pipelines; 21 never met in recorded sessions. Checked again 2026-12-07 against the preload's whole record (76,595 pipelines, cache-nvidia4): the same 50 of the 71 linked mesh programs are in it and the other 21 are not, so they move only when a game session draws them.
- **Runtime tests**: cargo test --release --workspace (2026-12-08) on NonbigR's runtime fbcdad9: larp main 37fa8a2 + NonbigR's 14 commits: 1054 passed, 0 failed (nonbigr-gpu 431, nonbigr-hle 303, nonbigr-runtime 75, nonbigr-game 64, nonbigr-shader 61, other crates 120: formats 53, core 32, loader 20, pe 10, pipeline 4, sources 1). Ignored by design: 50 (GPU benchmarks and machine-specific checks).
- **Mouth animation**: Done. Seen in game on 0.4.4 (2026-12-01): the new-game intro's cutscenes play with mouth movement and sound in time (player's report), confirmed by the player again on 2026-12-04.
- **F1 settings kept across restarts**: Done. Seen in game 2026-12-07: the play folder's data\7952987A\settings.ini, written by the F1 menu in an earlier run (DLSS, balanced, sharpening 1), was read at the next start and put in at the title's first settings apply (logs\play.log: '11 of 103 options set ... ours put in').
- **Tool tests**: 2026-12-07: cargo test -p nonbigr-launcher 90 passed; cargo test -p nonbigr-gfxdiag 13 passed (WARP); cargo test -p nonbigr-texture 14 passed; python tools/test_package_zip.py 12 passed. 0 failed.

</details>
<!-- board:end -->

### What is done, what is not, what is not tested

| | Component | State |
|---|---|---|
| 🟢 | **NonbigR's runtime** on larp `5fda31e` (0.6.0) | Played on the test PC (2026-12-07/08): median 30.0 fps at the 30 cap with the ray-traced shadows at their lowest (32.9 at the 60 cap), 21.9 at the game's default |
| 🟡 | **NonbigR's runtime on larp main `37fa8a2`** (201 larp fixes newer), with DLSS frame generation 2x, draw later and DLSS model K | Built, 1054 of 1054 tests pass, in the play folder; not played yet |
| 🟡 | **Portable ZIP** (`NonbigR-0.6.0-windows.zip`) | Played from the same files on the test PC; not yet tried on a clean PC |
| ✅ | **Pipelines made ahead**: 88,516 of 88,516 on the first start | Done, seen in game |
| ✅ | **Shader translation**: 25,694 of 25,694 programs pass Microsoft's validator | Done offline |
| ✅ | **Tests**: runtime 1054 of 1054 at `fbcdad9` (on larp main); ZIP tool 12 of 12 | All passing, 0 failed (2026-12-08) |
| ✅ | **No game files shipped**, the game reaches only this PC (loopback) | Done |
| ✅ | **Crash after loading a save**, **black or late textures**, **mouth animation**, **characters' heads**, **GPU failure 0x80070057** | Done, seen in game |
| ✅ | **F1 settings kept across restarts** | Done: written by F1 in one run, read and put in at the next start (2026-12-07) |
| 🟢 | **GPU device removed mid-game (`0x887A0005`)**: both sessions of 2026-12-07 ended this way after 5-7 minutes with the NVIDIA shader heap at its 512 MiB default | Heap raised to 2048 MiB: the next session (2026-12-08) ran 7 minutes and closed normally. The play script checks it at every start. A longer session will confirm it |
| ⚪ | **Hold 30** (render size following the frame rate) | Measured 2026-12-08: each step froze 2.3-2.6 s and did not raise the frame rate; taken out of the menu |
| 🟡 | **F1 menu and F3 panel in NonbigR's look**, window titled NonbigR | Built; the menu rendered offline, not yet seen in game |
| 🟢 | **Reflections on water** | Seen in game; mirrors, car paint and glass not checked |
| 🟢 | **Hardware ray tracing** (DXR) | Seen in game at the game's default and its lowest |
| 🔴 | **A steady 30 fps in heavy scenes** | Not reached: 26-29, lower while areas load |
| 🔴 | **White screen while driving** | Found in older builds, cause not confirmed; not seen on the larp-based runtime yet |
| ⚪ | **AMD and Intel cards**, **missions**, **input lag** | Not tested or measured |

✅ done · 🟢 seen working in game · 🟡 fixed in a build, not yet tested in game · ⚪ not tested or not measured · 🔴 not done

---

## What is left for 100 %

Every area on the board above reaches 100 % only once it is measured or seen working in game; none is
marked done on a guess. What each remaining one needs:

| Area | Now | What gets it to 100 % |
|---|--:|---|
| World frame rate (goal 30 fps) | 97.7 % | A session at a steady 30 in heavy scenes. Next try: the runtime on larp's newest main with draw later (no 1-2 s freezes) and DLSS model K |
| GPU device removed (0x887A0005) | 80 % | A long session (an hour or more) with no device removal at the 2048 MiB shader heap |
| White screen while driving | 20 % | Seen again with a log, so its cause can be found; not seen on the larp-based runtime yet |
| Reflections | 80 % | Mirrors, car paint and glass checked in game |
| Portable ZIP release | 60 % | The ZIP played from a clean PC |
| Hardware ray tracing | 80 % | A long session at the game's ray tracing settings with no ray-tracing errors in the log |
| Character effects (decals, spatter, fire) | 70.4 % | The other 21 of the 71 mesh programs met in a session (they have never been drawn in a recorded one), linked and seen working |

---

## Road to a 100 % playable build

[![playable*](docs/img/status-playable.svg)](docs/PROGRESS.md#playable-build) [![imports](docs/img/status-imports.svg)](docs/PROGRESS.md#game-imports) [![shaders](docs/img/status-shaders.svg)](docs/PROGRESS.md#shader-programs-validated) [![world fps*](docs/img/status-fps.svg)](docs/PROGRESS.md#world-frame-rate) [![tests*](docs/img/status-tests.svg)](docs/PROGRESS.md#tests-passed) [![runtime commits in 7 days](docs/img/status-week.svg)](docs/PROGRESS_HISTORY.md)

[![progress map](docs/img/progress-map.svg)](docs/PROGRESS.md)

[Progress history](docs/PROGRESS_HISTORY.md)

<sub>* Playable build: the weighted average of the areas in [docs/progress.json](docs/progress.json). Each area counts its measured ratio where one exists, otherwise its step on the five-step scale of [docs/STATUS.md](docs/STATUS.md): found 20 %, cause known 40 %, fix in a build 60 %, seen in game 80 %, done 100 %. Frame rate weighs most, because the goal is 30 fps; nothing counts as done until it is measured or seen. World fps: the owner's own play on one PC (RTX 4070 Ti, Ryzen 7 5800X3D, 2560x1440, DLSS). Map and badges: `python -I tools/make_progress_map.py`.</sub>

---

## Where things stand

<sub>Updated 2026-12-08.</sub>

Measured on the test PC (RTX 4070 Ti 12 GB, Ryzen 7 5800X3D, 32 GB, 2560x1440, DLSS Balanced
rendering 1488x832), the owner's own play, five-second samples from the runtime's log:

| Setting | Median fps | Mean fps (4,000-5,500 draws a frame) |
|---|---:|---:|
| The game's ray tracing at its default | 21.9 | 23.4 |
| The game's ray-traced shadows at their lowest | **30.0** | **29.3** |

| Session (2026-12-08) | Length | Median fps | Mean | Samples at 29.5+ | Crash |
|---|---:|---:|---:|---:|:-:|
| 30 cap, RT shadows lowest, DLSS balanced | 7 min | **30.0** | 29.1 | 30 of 39 | none |
| 60 cap, same settings | 13.3 min | **32.9** | 32.4 | 110 of 129 | none |

- **The graphics card is the limit** (75-94 % busy, 90 % median at the 60 cap). Lowering the ray-traced shadows is worth
  about 6 fps; heavy scenes still drop to 26-29, and areas that load dip lower. Stalls: four of 1.1-1.7 s at the 30 cap
  (one as the world loaded, DLSS set up), four over 0.5 s at the 60 cap.
- **Hold 30 measured and taken out**: each of its render-size steps froze the picture for
  2.3-2.6 s, and the smaller sizes did not help (median 29.2 fps at 0.50, 26.2 at 0.42, the card
  78-83 % busy throughout). Taken out of the menu in runtime `390679f`.
- **First start:** the game's ~88,500 pipelines are compiled once, about 30 minutes; 97 % of that
  time is in NVIDIA's driver, 2.5 % in NonbigR's translator. Later starts load 60,775 in their
  first minute. A pipeline the game has never used can still stall a frame once.
- **Runtime moved to larp's newest main** (`37fa8a2`, 2026-12-08): 201 larp fixes since the
  old base, among them empty command lists not submitted, repeated fixed-function state skipped,
  the frame interval reused, sparse unmaps, barrier scopes, a wave32 lane fix, DLSS frame
  generation's reprojection and history resets, held queue waits keeping their fence, and
  ray-traced index buffers sized from every block. NonbigR's commits are on top; 1054 of 1054
  tests pass. **Not played yet**, so no frame rate is claimed for it.
- **The 1-2 s stalls explained** (from the sessions' logs): about ten pipelines per session were
  met for the first time in play and compiled while the whole frame waited. New in F1 → Frames →
  Pipeline wait per frame: **draw later**, which leaves that one draw out until a worker has made
  its pipeline and lets the frame go on (compute and bake work still wait). On in the test PC's
  play folder; **not seen in game yet**.
- **DLSS model K by default** (F1 → Upscaling → DLSS model): 2-7 % faster than M on RTX 40 cards
  at the quality and balanced sizes in published tests, nearly as sharp there. M is one choice
  away.
- **Faster starts after a settings change:** changing the frame cap, even pacing, the DLSS model
  and other play switches no longer throws away the list that lets a start pass over the
  ~60,000 pipelines already on disk.
- **Frame generation on in the play folder** (F1 → Picture: frame generation 2x, DLSS, NVIDIA
  Reflex on). The card draws the game's frames as before; DLSS puts one generated picture between
  each two, so the screen can show about twice the game's rate (60+ from a 30-33 fps game) with a
  little more input delay. RTX 40 and 50 cards. **Not measured in game yet.**
- **Reflections:** water reflects the sky and the sun's glints, wakes and foam are drawn (seen in
  the owner's video). Mirrors, car paint and glass not checked yet.

How it was measured: [docs/PERFORMANCE.md](docs/PERFORMANCE.md).

---

## New in 0.6

| | What changed |
|---|---|
| 📦 **One ZIP** | Extract, write your game folder into `game-dir.txt`, double-click `Play-NonbigR.cmd`. |
| ⚙️ **Runtime on larp** | NonbigR's runtime is now larp renamed, with credit, plus NonbigR's own commits. |
| ▶️ **Play during the first compile** | The game no longer waits at its first screen until every pipeline is made (`wait_at_menu = no`). |
| 🎯 **30 fps cap with even pacing** | Every frame is shown 33.3 ms after the last; steadier than the 60 cap, under which the rate swung between 26 and 44. |
| 🛡️ **Crash check at start** | `Play-NonbigR.cmd` checks the NVIDIA shader heap at every start and offers the one-time fix. Both sessions of 2026-12-07 crashed with `0x887A0005` after 5-7 minutes at the default heap; the first session after the fix ran 7 minutes and closed normally. |
| 🎨 **NonbigR's own look** | The F1 menu and the F3 panel are repainted in graphite and mint, with NonbigR's name and the repo link; F3 colours the fps against 30 and shows how much of the last minute held 30. The window is titled **NonbigR**. |

Full list: [CHANGELOG.md](CHANGELOG.md).

---

## Roadmap

1. Play the runtime on larp main with DLSS frame generation 2x and draw later: frame rate shown and drawn, stalls (the pace line's `drawn_late_total`), picture.
2. The cost of the ray-traced shadows on the card, pass by pass (`NONBIGR_CARD_TIMES`).
3. A steady 30 where the graphics card is the limit: the ray-traced shadows' cost, render size.
4. Fewer first-use pipeline stalls in play.
5. Check reflections on mirrors, car paint and glass.
6. Try the ZIP on a clean PC; then the next release.

Details: [docs/ROADMAP.md](docs/ROADMAP.md).

---

## At a glance

| | |
|---|---|
| **Latest release** | [0.6.0](https://github.com/LowBacon/NonbigR/releases/latest): one portable ZIP, no launcher |
| **Measured** (RTX 4070 Ti, 1440p, DLSS balanced, RT shadows lowest) | **30.0 fps** median at the 30 cap, **32.9** at the 60 cap; 13 minutes with no crash |
| **In the next build** | Runtime on larp's newest main (200 more fixes), DLSS frame generation 2x for 60+ on screen, **draw later** instead of 1-2 s freezes when a new pipeline compiles, DLSS model K (faster): built and tested (1054 of 1054), **not played yet** |
| **Playable build** | **91 %** by the [progress board](#current-status) |
| **Help and news** | [Discord](https://discord.gg/g6FZ9XwW8j) · [Fluxer](https://fluxer.gg/Z36ZMTp9) |

## Contents

| 📈 Progress | ▶️ Play | 🔧 Under the hood |
|---|---|---|
| [Current status](#current-status) | [System requirements](#system-requirements) | [What NonbigR is](#what-nonbigr-is) |
| [What is left for 100 %](#what-is-left-for-100-) | [Quick start](#quick-start) | [How it works](#how-it-works) |
| [Road to a 100 % playable build](#road-to-a-100--playable-build) | [In the game](#in-the-game) | [Graphics, ray tracing and upscaling](#graphics-ray-tracing-and-upscaling) |
| [Where things stand](#where-things-stand) | [Troubleshooting](#troubleshooting) | [Network, privacy and safety](#network-privacy-and-safety) |
| [New in 0.6](#new-in-06) · [Roadmap](#roadmap) | [Known limitations](#known-limitations) | [Build from source](#build-from-source) · [Testing](#testing) |
| | | [Credits](#credits) · [License](#license) |

---

<h2 align="center">▶️ Play</h2>

## System requirements

| | Minimum | Recommended (what is tested) |
|---|---|---|
| Windows | Windows 10 version 1809 (build 17763), 64-bit | Windows 11 24H2 or later |
| Processor | 64-bit, 8 threads | AMD Ryzen 7 5800X3D (16 threads) |
| Graphics | Direct3D 12 with mesh shaders, Shader Model 6.6 and ray tracing, 8 GB of video memory | NVIDIA GeForce RTX 4070 Ti, 12 GB |
| Memory | 16 GB | 32 GB |
| Disk | About 10 GB free beside the ZIP for its caches, on an SSD | NVMe SSD |
| Graphics driver | A current one from your card's maker | |
| Game | Your own Xbox Series X\|S copy: a folder with `game_scarlett_master.exe` | |

NVIDIA cards are the tested ones. Other cards may run, but are not tested by this project.

---

## Quick start

1. **Download** `NonbigR-<version>-windows.zip` from
   [Releases](https://github.com/LowBacon/NonbigR/releases/latest) and check it against the SHA-256
   on the release page: `Get-FileHash .\NonbigR-*-windows.zip`.
2. **Extract** it to a folder with about 10 GB free (not under Program Files).
3. **game-dir.txt**: replace its one line with your game folder (the one with
   `game_scarlett_master.exe`), for example `D:\Games\GTA6.Xbox`.
4. **NVIDIA, once, in an Administrator PowerShell in that folder:**
   `& ".\bin\nonbigr-runtime.exe" nv-profile --mb 2048` (`--mb 1024` on 8 GB cards). It raises the
   driver's shader memory; without it the game can stop with `0x887A0005` after a few minutes.
   `Play-NonbigR.cmd` checks this at every start and, while it is not done, offers to do it for
   you (Windows asks for Administrator rights once). Recommended too: NVIDIA
   Control Panel → Manage 3D settings → Shader Cache Size → Unlimited (fewer stutters).
5. **Double-click `Play-NonbigR.cmd`** (`Play-NonbigR-SeriesS.cmd` on cards with 8 GB or less).

**The first start is slow, once.** Your graphics driver compiles the game's shader pipelines:
about 30 minutes on a Ryzen 7 5800X3D with an RTX 4070 Ti. You can play during it (with
stutters); a counter shows at the top. Later starts load them from the cache in about a minute. A
new NonbigR version or a new graphics driver compiles again.

**For 30 fps** on a card like the RTX 4070 Ti: F1 → Shadows → the ray-traced shadows at their
lowest, and "Ray-tracing structure quality" at low. `frame_rate` in `options.ini` sets the cap
(30, 40 or 60).

Back up the `data\` folder (your saves and settings) before trying a new version.

---

## In the game

| Key | What it does |
|---|---|
| **F1** (or F10) | Settings: display, controls, upscaling (DLSS / FSR, DLSS model), frames (frame generation, draw later, pacing), quality, shadows, textures, water, memory, HUD. Kept in `data\`. |
| **F3** (or F9) | Performance panel (small, medium, off): fps coloured against 30, frame time, the share of the last minute held at 30, 1 % and 0.1 % lows, a graph of the last frames, CPU, GPU, RAM, VRAM, ray tracing, upscaler, pipelines. |
| **F7** | First person. |

**`options.ini`** (read at each start):

| Key | Default | What it does |
|---|---|---|
| `frame_rate` | `30` | Frames a second the game aims for: 30, 40 or 60. |
| `stream_budget` | `default` | The game's budget for streamed textures and geometry in MB, lower for cards whose memory fills. |
| `wait_at_menu` | `no` | `yes` holds the game at its first screen until every pipeline is compiled. |

**The folder:**

| Folder | What |
|---|---|
| `bin\` | The runtime, its replacement shaders, DLSS, FSR, Direct3D 12, `launch.ps1` |
| `cache\` | Translated shaders and compiled pipelines (may be deleted; it is made again, slowly) |
| `data\` | The game's saves and NonbigR's settings: back it up |
| `logs\` | `play.log` of the last start: send it with a bug report |

---

## Troubleshooting

| Symptom | What to do |
|---|---|
| "no game at ..." | `game-dir.txt` does not point at the folder with `game_scarlett_master.exe`. |
| The game stops with `0x887A0005` (GPU device removed) | The NVIDIA shader heap is at its default: answer **Y** when `Play-NonbigR.cmd` offers the fix, or run the `nv-profile` command of the [Quick start](#quick-start) once, as Administrator. |
| Very slow first start, stutters | The pipelines are being compiled (the counter at the top); once only. Set Shader Cache Size to Unlimited in the NVIDIA Control Panel so they are kept. |
| Under 30 fps | F1 → Shadows: the ray-traced shadows at their lowest; F1 → Upscaling: performance. |
| Black or late textures | Video memory is full: lower `stream_budget` in `options.ini`, or Play-NonbigR-SeriesS.cmd. |
| Anything else | Send `logs\play.log` on [Discord](https://discord.gg/g6FZ9XwW8j). |

Full guide: [docs/user/TROUBLESHOOTING.md](docs/user/TROUBLESHOOTING.md).

---

## Known limitations

- Without the NVIDIA shader heap fix the game can stop with `0x887A0005` after a few minutes.
- A steady 30 fps is not reached in heavy scenes (26-29) or while areas load, and not at all with
  the game's default ray tracing (median 21.9): the graphics card is the limit.
- The picture is not yet 1:1 with the console at 30 fps: holding 30 needs the ray-traced shadows
  lowered below the console's own setting.
- A pipeline the game has never used before can stall a frame once while it compiles.
- Reflections on mirrors, car paint and glass are not checked yet.
- Only NVIDIA cards are tested.
- The ZIP has not yet been tried on a clean PC.

More: [docs/KNOWN_ISSUES.md](docs/KNOWN_ISSUES.md).

---

<h2 align="center">🔧 Under the hood</h2>

## What NonbigR is

Xbox Series consoles have an x86-64 AMD processor, the same kind of processor a PC has. The game's
own machine code can therefore run on a PC directly, with no CPU emulation. What a PC lacks is the
console's operating system and its GPU. A **runtime** fills that gap: it loads the game's
executable, answers its calls into the console's system libraries, and translates its graphics
work, both commands and shaders, to **Direct3D 12**.

NonbigR is that runtime, shipped as **one portable ZIP**:

| Part | What it is |
|---|---|
| **`nonbigr-runtime.exe`** | NonbigR's runtime: [larp](https://github.com/gamingwithhomie/larp) main at `37fa8a2` (2026-12-08, 201 commits newer than the base of 0.6.0's runtime) renamed, plus NonbigR's [14 commits](patches/nonbigr-runtime-larp/README.md): even frame pacing and the bigger performance panel (from larp-amd), 13 more F1 settings, play during the first compile, a compile pace line, draw later instead of compile freezes, the DLSS model row, and NonbigR's own look for the F1 menu, the F3 panel and the window title. Source and the exact changes: [patches/nonbigr-runtime-larp](patches/nonbigr-runtime-larp/README.md). |
| **`Play-NonbigR.cmd`** | Starts the game as a Series X (`Play-NonbigR-SeriesS.cmd`: as a Series S, for cards with 8 GB or less), with what `options.ini` says: 30 fps cap, streaming budget, whether to wait at the menu while shaders compile. |
| **In the ZIP too** | The runtime's replacement shaders, NVIDIA DLSS, AMD FSR, the Direct3D 12 Agility SDK and the Visual C++ runtime files (as larp's Windows package ships them), [HOW-TO-PLAY.txt](packaging/play/HOW-TO-PLAY.txt), licences and notices. |

No installer, nothing to download at start, nothing written outside the folder you extract to.

---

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

---

## Graphics, ray tracing and upscaling

- **Shaders.** The console's GPU programs are translated from RDNA 2 machine code to DXIL, and
  every translated program is checked by Microsoft's DXIL validator before it is cached. Pipelines
  are compiled by your graphics driver once and kept.
- **Ray tracing.** The game's own ray tracing runs on the card's RT cores (DXR). How much of it
  runs is the game's own setting, in F1 → Shadows: the ray-traced shadows (lowest: `low`, or
  `off` for some) and the ray-tracing structure quality. They decide most of the frame rate.
- **Upscaling.** NVIDIA DLSS (or AMD FSR) in place of the game's own upscaler, at native, ultra
  quality, quality, balanced, performance or ultra performance. Sharpening by NVIDIA Image
  Scaling under DLSS.
- **Frame generation.** DLSS frame generation (RTX 40 and 50), AMD FSR's or MVFG (any card) in
  F1 → Picture: 2x puts one generated picture between each two of the game's. The play folder of
  the test PC has DLSS 2x with NVIDIA Reflex on.
- **Frame pacing.** Even pacing (on by default): a frame begins at least one interval after the
  last and is never begun early to catch up.

---

## Network, privacy and safety

- **The game reaches only this PC.** The runtime refuses every outside connection and name lookup
  the game tries (always on; no switch turns it off).
- **NonbigR downloads nothing** and sends nothing. No telemetry, no accounts.
- **The game folder is only read.** Everything NonbigR writes (caches, saves, logs) stays in the
  folder you extracted the ZIP to.

---

## Build from source

You need Rust (stable, `x86_64-pc-windows-msvc`), the Visual Studio 2022 Build Tools with
*Desktop development with C++*, Git and Python 3.

**The runtime** (larp with NonbigR's commits):

```powershell
git clone https://github.com/gamingwithhomie/larp
cd larp
git checkout 37fa8a2
git apply ..\NonbigR\patches\nonbigr-runtime-larp\nonbigr-runtime-on-larp-37fa8a2.patch
cargo build --release -p nonbigr-runtime
# -> target\release\nonbigr-runtime.exe
```

**The ZIP's folder** (the runtime, its replacement shaders, and DLSS / FSR / D3D12 / Visual C++
files from larp's Windows package, which NonbigR does not ship from this repository):

```powershell
python tools/assemble_play.py --tree <runtime checkout> --larp <larp package folder> --out <new folder>
```

The earlier launcher's source (`crates/nonbigr-launcher`) stays in this repository; it is no longer
released. More: [docs/dev/DEVELOPMENT.md](docs/dev/DEVELOPMENT.md).

---

## Testing

Everything here runs without the game.

| Suite | Command | Last result |
|---|---|---|
| **NonbigR's runtime**, whole workspace | `cargo test --release --workspace` in its checkout | ✅ 1054 of 1054 passed, 0 failed, 50 ignored by design (GPU benchmarks, machine-specific checks) at `fbcdad9`, larp main `37fa8a2` + NonbigR's 14 commits (2026-12-08) |
| ZIP packaging tool | `python tools/test_package_zip.py` | ✅ 12 of 12 passed, 0 failed (2026-12-07) |
| Graphics checks (WARP) | `cargo test -p nonbigr-gfxdiag` | ✅ 13 of 13 passed, 0 failed (2026-12-07) |
| Texture decoding | `cargo test -p nonbigr-texture` | ✅ 14 of 14 passed, 0 failed (2026-12-07) |
| Shader census (your game files) | [docs/TESTING.md](docs/TESTING.md) | ✅ 25,694 of 25,694 validated with mesh linking on the earlier VIctory-based runtime (2026-12-01) |
| Shader census on NonbigR's larp-based runtime, programs one by one | `nonbigr-runtime.exe translate --validate <game>\shaders.rpf` | 26,084 of 26,084 translated; 25,540 validated on their own (2026-12-08, `fbcdad9`, 166 s). The other 544: mesh output over 32,768 (71, mostly the ped decal wraps), signatures checked only as linked pairs (80), resources not tracked (195) and a few others; in game the linked pairs are what is made, and all 88,516 listed pipelines were made with none failing (2026-12-07) |

---

## Credits

- **[larp](https://github.com/gamingwithhomie/larp)**: gamingwithhomie and contributors, the runtime
  NonbigR's runtime is built on (GPL-3.0-or-later).
- **[larp-amd](https://github.com/iceboerg00/larp-amd)**: iceboerg00 and Bov3rs (even frame pacing,
  from Zelbrad's VIda-LARP; the bigger performance panel, from MrEikka's jaxe).
- **Darner**, **[VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)**,
  **[VIctory](https://github.com/Marvisak/VIctory)**, **[foxhound](https://github.com/readmet3xt-lab/foxhound)**:
  the runtimes larp and NonbigR's earlier builds descend from, and their contributors.
- **[Arbor-mix](https://github.com/0Arbor0/Arbor-mix)** and
  **[victory-gta6](https://github.com/fxceless/victory-gta6)**: profiles and fixes NonbigR's earlier
  builds used.
- NVIDIA DLSS, AMD FidelityFX, the Direct3D 12 Agility SDK and the Visual C++ runtime: their makers,
  under their own licences ([THIRD-PARTY-NOTICES.txt](packaging/play/THIRD-PARTY-NOTICES.txt)).

Everything outside this repository, with versions and licences: [THIRD_PARTY.md](THIRD_PARTY.md).

---

## License

NonbigR is free software under the [GNU General Public License v3.0 or later](LICENSE). The logo is
the project owner's artwork. NVIDIA DLSS and AMD FidelityFX belong to their makers and are not part
of this repository.

<p align="center"><a href="https://github.com/LowBacon/NonbigR"><b>github.com/LowBacon/NonbigR</b></a> · <a href="https://discord.gg/g6FZ9XwW8j"><b>Join the NonbigR Discord</b></a> · <a href="https://fluxer.gg/Z36ZMTp9"><b>Join us on Fluxer</b></a></p>
