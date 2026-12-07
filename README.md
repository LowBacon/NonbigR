<p align="center">
  <img src="branding/NonbigR-logo-256.png" alt="NonbigR logo" width="168">
</p>

<h1 align="center">NonbigR</h1>

<p align="center">
  <b>Run your own copy of the Xbox Series build of GTA VI on a Windows PC.</b><br>
  A portable ZIP with a merged and tested runtime (built on larp), and an honest, measured record of what works.
</p>

<p align="center">
  <a href="https://discord.gg/g6FZ9XwW8j"><img src="https://img.shields.io/badge/Discord-Join%20the%20Community-5865F2?logo=discord&logoColor=white" alt="Discord"></a>
  <a href="https://fluxer.gg/Z36ZMTp9"><img src="https://img.shields.io/badge/Fluxer-Community-ff3ea5" alt="Fluxer"></a>
  <a href="https://github.com/LowBacon/NonbigR/releases/latest"><img src="https://img.shields.io/github/v/release/LowBacon/NonbigR?label=download&color=ff3ea5" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-8b5cf6" alt="License"></a>
  <a href="docs/WINDOWS_COMPATIBILITY.md"><img src="https://img.shields.io/badge/Windows-10%201809%2B%20%7C%2011%20x64-2de2e6" alt="Platform"></a>
  <a href="docs/dev/DEVELOPMENT.md"><img src="https://img.shields.io/badge/Rust-2024%20edition-b7410e?logo=rust" alt="Rust"></a>
  <a href="#road-to-a-100--playable-build"><img src="docs/img/badge-playable.svg" alt="Playable build progress"></a>
</p>

<p align="center">
  <a href="https://github.com/LowBacon/NonbigR/releases/latest"><b>Download</b></a> ·
  <a href="https://discord.gg/g6FZ9XwW8j">Discord Community</a> ·
  <a href="https://fluxer.gg/Z36ZMTp9">Fluxer Community</a> ·
  <a href="#quick-start-players">Quick start</a> ·
  <a href="#build-from-source-developers">Build from source</a> ·
  <a href="#current-status">Status</a> ·
  <a href="docs/user/TROUBLESHOOTING.md">Troubleshooting</a> ·
  <a href="docs/README.md">All docs</a>
</p>

> [!IMPORTANT]
> NonbigR contains **no game files** and never modifies, uploads or redistributes them. You need
> your own legally obtained copy of the game's Xbox Series files. NonbigR does not bypass DRM,
> encryption or licensing. It is an independent project, not made, endorsed or supported by the
> game's publisher or by Microsoft.

> [!NOTE]
> NonbigR was called **HybridGt** until version 0.3.0. The 0.4.0 launcher moves its old folder
> (`%LOCALAPPDATA%\HybridGt`) to `%LOCALAPPDATA%\NonbigR`, with your F1 settings, caches and saves
> kept.

> [!WARNING]
> **Upstream is blocked.** Since 2026-12-01, GitHub answers HTTP 451 (unavailable for legal
> reasons) for VIctory-NVIDIA and VIctory, the runtimes NonbigR builds on. NonbigR's runtime patch
> applies to VIctory-NVIDIA `5fabb46e`, which you need from an existing copy. Its author goes on
> as **Darner** on codefloe.com. NonbigR's next runtime is its own, built on Darner
> ([patches/nonbigr-runtime](patches/nonbigr-runtime/README.md)); see [where things stand](#where-things-stand-2026-12-03).

---

## Road to a 100 % playable build

[![playable*](docs/img/status-playable.svg)](docs/PROGRESS.md#playable-build) [![imports](docs/img/status-imports.svg)](docs/PROGRESS.md#game-imports) [![shaders](docs/img/status-shaders.svg)](docs/PROGRESS.md#shader-programs-validated) [![world fps*](docs/img/status-fps.svg)](docs/PROGRESS.md#world-frame-rate) [![tests*](docs/img/status-tests.svg)](docs/PROGRESS.md#tests-passed) [![runtime commits in 7 days](docs/img/status-week.svg)](docs/PROGRESS_HISTORY.md)

[![progress map](docs/img/progress-map.svg)](docs/PROGRESS.md)

[Progress history](docs/PROGRESS_HISTORY.md)

<sub>* Playable build: the weighted average of the areas in [docs/progress.json](docs/progress.json) (the launcher's Home page shows the same file). Each area counts its measured ratio where one exists, otherwise its step on the five-step scale of [docs/STATUS.md](docs/STATUS.md): found 20 %, cause known 40 %, fix in a build 60 %, seen in game 80 %, done 100 %. Frame rate weighs most, because the goal is 30 fps; nothing counts as done until it is measured or seen. World fps: medians of hands-free runs in the world on one PC (RTX 4070 Ti, Ryzen 7 5800X3D). Tests: NonbigR's runtime (larp `5fda31e` + 4 NonbigR commits, release build, 2026-12-07), plus the launcher's and tools' (2026-12-07). Map and badges: `python -I tools/make_progress_map.py`.</sub>

---

## Contents

1. [Road to a 100 % playable build](#road-to-a-100--playable-build)
1. [What NonbigR is](#what-nonbigr-is)
1. [New in 0.5.0](#new-in-050)
1. [Where things stand (2026-12-03)](#where-things-stand-2026-12-03)
2. [Current status](#current-status)
3. [System requirements](#system-requirements)
4. [Quick start (players)](#quick-start-players)
5. [The launcher](#the-launcher)
6. [Presets](#presets)
7. [How it works](#how-it-works)
8. [Graphics, ray tracing and upscaling](#graphics-ray-tracing-and-upscaling)
9. [Performance](#performance)
10. [Network, privacy and safety](#network-privacy-and-safety)
11. [Build from source (developers)](#build-from-source-developers)
12. [Testing](#testing)
13. [Troubleshooting](#troubleshooting)
14. [Known limitations](#known-limitations)
15. [Roadmap](#roadmap)
16. [Credits](#credits)
17. [License](#license)

---

## What NonbigR is

Xbox Series consoles have an x86-64 AMD processor, the same kind of processor a PC has. The game's
own machine code can therefore run on a PC directly, with no CPU emulation. What a PC lacks is the
console's operating system and its GPU. A **runtime** fills that gap: it loads the game's
executable, answers its calls into the console's system libraries, and translates its graphics
work, both commands and shaders, to **Direct3D 12**.

NonbigR is two things:

| Part | What it is |
|---|---|
| **NonbigR.exe** (the launcher) | One Rust program, about 24 MB, with the runtime inside. It finds your game, gets what your PC is missing (NVIDIA DLSS, AMD FSR 3), prepares the shader and pipeline caches, builds the runtime from source if you want, updates itself from GitHub Releases, shows live CPU, GPU, VRAM and RAM graphs, and starts the game with a tested preset. |
| **The runtime** (`NonbigR-Runtime.exe`) | VIctory-NVIDIA at `5fabb46e` (30 Nov 2026), which stands on foxhound and Marvisak's VIctory, plus NonbigR's own patch: [44 commits](patches/victory-nvidia/COMMITS-5fabb46e.txt) in [one patch file](patches/victory-nvidia/nonbigr-on-victory-nvidia-5fabb46e.patch), with 12 open VIctory-NVIDIA pull requests and two of Arbor-mix's changes ported (authors in [THIRD_PARTY.md](THIRD_PARTY.md)). `NonbigR.exe` 0.5.0 carries this runtime, built from all 44 commits. |

---

## New in 0.5.0

| | What changed |
|---|---|
| 🎨 **Your own look** | Settings in six sections (Appearance, Game & graphics, Downloads, Updates, Folders, Advanced). 8 themes plus a custom one from three colours, five backgrounds (aurora, neon grid, gradient, solid, the game's own art), four card styles, navigation as a side rail, top tabs or a dock, size, density and roundness. |
| ▶️ **Play page** | Rebuilt around one button that always shows the next step, with five status lights. |
| 🪶 **Lighter** | 92 MB at start, 113 MB after opening every page (test PC, 2026-12-03). Lite mode, memory given back when minimized, and a choice of minimize, stay or close when the game starts. |
| 🧪 **Steady preset** | Arbor-mix's published profile (31 fps on their RTX 5070 Ti). Not measured here as a whole; two of its switches ran slower in earlier single runs on this project's PC. |
| ⚙️ **New runtime inside** | VIctory-NVIDIA `5fabb46e` + 44 NonbigR commits (0.4.4 carried an older base): the GPU failure fix, 25,694 of 25,694 shaders validated, scoped flushes, 12 ported pull requests, D3D12 state fixes, and Arbor-mix's `VICTORY_FORCE_PRESSURE` and `VICTORY_PORT_L0` (both off by default). |

After updating, run **Home → Prepare** once more: a new runtime has new shader keys.

---

## Where things stand (2026-12-03)

**Frame rate.** In the world the game runs at **13.7 to 20.5 fps** (median of runs on one frozen
save, RTX 4070 Ti and Ryzen 7 5800X3D, native frames, no frame generation). 30 fps needs a 33 ms
frame; a frame takes 50-73 ms. The graphics card is not the limit: it idles 38-41 ms of every frame.
The limit is one CPU thread that prepares each frame's work for 45-61 ms:

| Where the time goes, per frame (bench run, 2026-12-01) | ms |
|---|---:|
| Bringing host copies of the console's memory up to date (about 7,700 refreshes in 43 flushes; 31 MB sent to the card) | ~25 |
| Copies into the card's memory | ~10 |
| Asking Windows which pages the game wrote (write watch) | 5-10 |
| Copying results back from the card (other threads, beside it) | 16-19 |

**Where the preparing thread's time goes** (sampling profile of a world run, 2026-12-01, share of
the thread's samples): waiting for its helper threads to finish their part of the refreshes
24.8 %, recording into the graphics driver 9.9 %, reading the game's memory 9.5 %, copies 8.2 %,
asking Windows which pages were written 8.2 %. A benchmark on the test PC's processor (2026-12-03)
found the runtime's fault-safe copy as fast as `memcpy` from 4 KiB up (32-34 GB/s at 4 KiB): the
copying is bound by memory, not by the copy routine.

**Built and unit-tested, not yet measured in the game** ([ENGINEERING_STATUS.md](ENGINEERING_STATUS.md)
keeps the evidence):

- A copy into the game's memory flushes only the pending refreshes it overlaps
  (`VICTORY_SCOPED_FLUSH`), aimed at those 43 flushes a frame.
- Ported VIctory-NVIDIA pull requests: early no-op refreshes (#4774), guards in one go (#4876),
  refreshes inside a run left out (#4877), fewer journal writes (#4757), copy-back of aliased
  sub-ranges only (#4775), the heap pass's view threads (part of #4875), and ray tracing and
  lighting fixes (#4337, #4693, #4144, #4347, #4535).
- D3D12 correctness: the depth texture's state after a shader read (25,322 debug-layer errors in
  one run) and buffers left in COPY_DEST by in-place copies (68,451 more).
- From [Arbor-mix](https://github.com/0Arbor0/Arbor-mix) (31 fps on its own RTX 5070 Ti):
  `VICTORY_PORT_L0`, which remakes the game's 185 MB graphics heap as the driver's own memory at
  the game's addresses, so the card stops reading it as imported memory (8-22 times slower on
  NVIDIA). Off by default; [the plan and its tests](docs/research/PORT_L0_PLAN.md).

**Next runtime: NonbigR's own** (built and unit-tested, not yet run in the game). It is
**Darner** `8ac9e815` (VIctory-NVIDIA under a new name, by the same author, since 2026-12-02;
its `main` of 2026-12-06 with larp's submission ports) with NonbigR's work on top in 15 commits of
one subject each, renamed NonbigR:
program `nonbigr-runtime.exe`, switches `NONBIGR_*`, home `%LOCALAPPDATA%\NonbigR\home`
([patches/nonbigr-runtime](patches/nonbigr-runtime/README.md)). Earlier `VICTORY_` and `DARNER_`
switches and settings files still work. Your `%LOCALAPPDATA%\victory` folder (your earlier saves)
is never moved, and the runtime makes no update request of its own. Darner's own measurements
(its maintainer's RTX 5070, 1440p DLAA): 16.3-16.7 fps against 14.1 before its write-watch and
heap changes (the graphics heap as watched memory with a twin on the card, 256-byte constant
buffers, the title's known write sites watched directly, askings joined by their cost) and
2.7-2.9 GB less committed memory. The 12 ported pull requests wait until each is measured against
Darner's rewrite of that code. Not in a release until it is measured on the test PC
(`bench/measure-next.sh nonbigr`: 0.5.0's runtime against it, alternating). Tests on that Darner base (2026-12-07): 3,608 passed, 0 failed ([details](patches/nonbigr-runtime/README.md)). Since then NonbigR's runtime moved to larp (below).

**Next measurements, prepared and waiting** (one game at a time, alternating runs): NonbigR's own
runtime against 0.5.0's; the Steady
preset against Fast; Steady with and without the L0 heap; the write-watch asking on its own thread
(`VICTORY_ASK_FIRST`); and `VICTORY_PASSES_HOT=0`, which a benchmark on this processor found
better than the current `1` with every core busy. Separate runs of one build ranged from 14
to 18 fps, so each change gets two runs a side, or an in-run A/B
([tools/ab_report.py](tools/ab_report.py)).

**Memory.** About 26 GB committed in the open world (5.5 GB of it host copies of the console's
memory, 5.3 GB shared with the card) and 8.7-9.1 GB of video memory of a 10.6 GB budget.

---

## Current status

<!-- board:start -->
### Overall: **89 %** of the way to a playable build

`███████████████████████████████████░░░░░` **89.0 %** (updated 2026-12-07)

| Area | Progress | Goal | Weight | Evidence |
|---|---|---|---|---|
| 🟢 World frame rate (goal 30 fps) | `███████████████████░` **97.7 %** (29.3 of 30) | 100 % | 30 | 2026-12-07, the larp-based runtime c415aa5, the owner's own play (no fixed route), RTX 4070 Ti, 2560x1440, DLSS 1488x832: with the title's ray tracing at its lowest, median 30.0 fps over 40 five-second world samples, 29.3 fps mean at 4,000 to 5,500 draws a frame (the figure counted here); with the title's default ray tracing, median 21.9 and 23.4 at the same draw count. The card is 75 to 94 % busy: GPU-bound. Not a steady 30: heavy scenes 26 to 29, dips to 10 to 16 while areas load. Earlier hands-free bench (2026-12-01, 0.4.4 runtime): 13.7 to 20.5. |
| ✅ Shader programs pass Microsoft's validator | `████████████████████` **100 %** (25,694 of 25,694) | 100 % | 12 | Offline census with mesh linking (2026-12-01): 25,694 of 25,694 programs emitted and validated by dxil.dll (vertex/pixel 14,247, compute 2,682, mesh 8,765). The last one, the adaptive shadow tracer CS_TraceShadowRays_FullAdaptive, was fixed in the translator (a lane mask joined with a number); validated offline, not yet seen in game. |
| ✅ Black or late textures | `████████████████████` **100 %** (done) | 100 % | 6 | Done. Cause known (video memory full with frame generation). 0.4.1: gray stand-ins for every texture kind; Memory: Balanced. Seen in game by the player (reported 2026-12-04): no black textures in their own play test. |
| ✅ GPU failure: host command list did not close (0x80070057) | `████████████████████` **100 %** (done) | 100 % | 8 | Done. Cause found 2026-12-01 with the D3D12 debug layer: a texture copy from BC3 into BC7, which D3D12 refuses; now copied through a buffer. The failure appears in one bench log only, the diagnostic run before the fix (13:01); the 17 complete runs after the fix (2026-12-01 13:33 to 2026-12-02) have none. |
| ✅ Crash after loading a save | `████████████████████` **100 %** (done) | 100 % | 4 | Done. Fixed in 0.3.0. On 2026-12-01 and 12-02, 32 hands-free bench runs loaded the frozen save and ran their full time in the world with no crash reported (bench/runs). Of the runs that stopped early, none crashed after a load: two ended when the title suspended itself, one stopped while loading with an experimental switch on (NEW_BATCH). |
| 🔴 White screen while driving | `████░░░░░░░░░░░░░░░░` **20 %** (found) | 100 % | 4 | Two hypotheses, neither confirmed: the descriptor heap cap (the game asks for 1,245,184 view slots, NVIDIA cards allow 1,000,000; the runtime logs 'title slot past the host heap' the first time a view past its share is used), or DLSS history after a bad frame. No bench log shows the heap message; none of them is a drive. |
| ✅ Pipelines made ahead (no stutter) | `████████████████████` **100 %** (88,516 of 88,516) | 100 % | 5 | 2026-12-07: all 88,516 listed pipelines made on the first start (larp's lists reused), about 30 minutes; measured: the NVIDIA driver takes 97 % of the workers' time, the translator 2.5 %. The next start loaded 60,775 in its first minute. In play one pipeline the game had not used before stalled a frame for 1.9 s (loaded from its blob, the driver's own cache missed). |
| 🟢 Reflections | `████████████████░░░░` **80 %** (seen in game) | 100 % | 5 | Seen in game 2026-12-07 (the owner's video, ray tracing at its lowest, DLSS balanced): water reflects the sky and the sun's glints, wakes and foam drawn; no broken or blocky reflection in the 35 frames looked at. Mirrors, car paint and glass not yet checked. |
| 🟡 Portable ZIP release (no launcher) | `████████████░░░░░░░░` **60 %** (fixed and waiting for a game test) | 100 % | 5 | 2026-12-07: NonbigR-0.6.0-windows.zip, made by tools/assemble_play.py: the runtime, its replacement shaders, DLSS/FSR/D3D12/VC runtime from larp's package, Play-NonbigR.cmd, options.ini (30 fps cap), HOW-TO-PLAY.txt, licences. Played from the same files' folder on the test PC; the ZIP itself not yet tried on a clean PC. The launcher is no longer released (its 10 releases removed; tags kept). |
| 🟡 Characters' heads (0.4.0 base) | `████████████░░░░░░░░` **60 %** (fixed and waiting for a game test) | 100 % | 4 | Upstream 78978f86 in 0.4.1. Not yet seen in game. |
| 🟢 Hardware ray tracing (DXR 1.1) | `████████████████░░░░` **80 %** (seen in game) | 100 % | 4 | Seen in game 2026-12-07: host ray tracing on (DXR tier 1.2), RT shadows at the title's default and at its lowest both run; lowering them is worth about 6 fps (23.4 to 29.3 at the same draw count). |
| 🟡 Character effects (decals, spatter, fire) | `██████████████░░░░░░` **70.4 %** (50 of 71) | 100 % | 3 | Programs whose real pairs (85, recorded in play) link, validate and make pipelines; 21 never met in recorded sessions. Checked again 2026-12-07 against the preload's whole record (76,595 pipelines, cache-nvidia4): the same 50 of the 71 linked mesh programs are in it and the other 21 are not, so they move only when a game session draws them. |
| ✅ Runtime tests | `████████████████████` **100 %** (913 of 913) | 100 % | 3 | cargo test --release --locked --workspace (2026-12-07) on NonbigR's runtime c415aa5: larp 5fda31e + NonbigR's 6 commits (even pacing, the bigger panel, the rename, 13 more F1 settings, play without waiting at the menu, the compile pace line): 913 passed, 0 failed. Ignored by design: 46 (GPU benchmarks and machine-specific checks). |
| ✅ Mouth animation | `████████████████████` **100 %** (done) | 100 % | 3 | Done. Seen in game on 0.4.4 (2026-12-01): the new-game intro's cutscenes play with mouth movement and sound in time (player's report), confirmed by the player again on 2026-12-04. |
| 🟡 F1 settings kept across restarts | `████████████░░░░░░░░` **60 %** (fixed and waiting for a game test) | 100 % | 2 | VICTORY_HOME kept by play's restart. Not yet seen in game. |
| ✅ Launcher and tool tests | `████████████████████` **100 %** (129 of 129) | 100 % | 2 | 2026-12-07: cargo test -p nonbigr-launcher 90 passed; cargo test -p nonbigr-gfxdiag 13 passed (WARP); cargo test -p nonbigr-texture 14 passed; python tools/test_package_zip.py 12 passed. 0 failed. |
<!-- board:end -->

### What is done, what is not, what is not tested

| | Component | State |
|---|---|---|
| ⚪ | **Launcher 0.5.0** (Rust, egui): source kept in this repository | Not released any more (2026-12-07): the 10 launcher releases were removed (their git tags stay). The release is the portable ZIP |
| ✅ | **Runtime on VIctory-NVIDIA `5fabb46e`** with 44 commits, inside 0.5.0 | Commits 1-37 ran the bench in game (2026-12-01), 38-41 one warm-up run (2026-12-02); 42-44 built and unit-tested only |
| 🟢 | **NonbigR's runtime** (`nonbigr-runtime.exe`): larp `5fda31e` renamed, with credit, plus even pacing and the bigger panel from larp-amd, 13 more F1 settings, play without waiting at the menu, a compile pace line, [patches/nonbigr-runtime-larp](patches/nonbigr-runtime-larp/README.md) | Played on the test PC (2026-12-07): median 30.0 fps with ray tracing at its lowest, 21.9 at the game's default (GPU-bound); in the 0.6.0 ZIP |
| ✅ | **Shader and pipeline preload**: 76,595 pipelines made before the game starts (26.3 min, once) | Done, seen in game |
| ✅ | **Shader translation**: 25,694 of 25,694 programs pass Microsoft's validator | Done offline |
| ✅ | **Character effects** (decals, blood, fire): 85 of 85 recorded pairs link and make pipelines | Done offline |
| ✅ | **Tests**: runtime 913 of 913; launcher 90 of 90; graphics checks 13 of 13; textures 14 of 14; ZIP tool 12 of 12, see [Testing](#testing) | All passing, 0 failed (2026-12-07) |
| ✅ | **No game files shipped**, game reaches only this PC (loopback) | Done |
| ✅ | **Crash after loading a save** | Done: fixed in 0.3.0; 32 complete bench runs loaded the save and ran their full time, none crashed (2026-12-01/02) |
| ✅ | **Black or late textures**: gray stand-ins instead of black; Memory: Balanced | Done: no black textures in the player's own play test (reported 2026-12-04) |
| 🔴 | **Stutter and frame drops while moving the character** | Reported by the player 2026-12-04; not measured, cause not known yet |
| 🟡 | **Broken heads** (0.4.0's base) | Fixed upstream, not tested in game |
| 🟡 | **Hardware ray tracing** (DXR 1.1, Ray tracing preset) | In a build, not tested in game |
| 🔴 | **The game's compute ray tracing** (F1 RAY TRACING): runs, but the picture is grainy and dark | Seen in game, not fixed |
| 🟡 | **Stutter after changing settings**: switching ray tracing on made hundreds of pipelines a second mid-game (seconds at 0.2-0.9 fps); 0.4.4 preloads once instead | Cause seen in game; fix in a build |
| 🟡 | **F1 menu redesign** (NonbigR colours) | Rendered offline, not seen in game |
| 🟡 | **Frame rate of 0.4.3**: 10.9 fps median with ray tracing on and frame generation off; the card idles, CPU copy work (about 50 ms a frame) is the limit | Measured in game 2026-11-30 |
| ✅ | **Mouth movement**: mouths move in time with speech in the cutscenes | Done: seen in game on 0.4.4 (2026-12-01), confirmed by the player 2026-12-04 |
| 🟢 | **Cutscenes** (new game from the start, 0.4.4): play in time, with sound right; some stutter and a few small details load late | Seen in game 2026-12-01 |
| ✅ | **GPU failure "host command list did not close" (0x80070057)**: a texture copy from BC3 into BC7, which D3D12 refuses; now copied through a buffer | Done: 17 complete bench runs after the fix, none failed (2026-12-01/02) |
| ⚪ | **Missions, loading times** on 0.4.x | Not measured |
| ⚪ | **Input lag** | Not measured |
| 🔴 | **30 fps without frame generation** | Not reached in any measured run |
| 🔴 | **Reflections** on glass and water | Cause known, not fixed |
| 🔴 | **White screen while driving** | Found, cause not confirmed |
| ✅ | **Every shader program of the title** translates and passes Microsoft's validator: 25,694 of 25,694 (the adaptive shadow tracer fixed 2026-12-01) | Done offline; that tracer not yet seen in game |

✅ done · 🟢 seen working in game · 🟡 fixed in a build, not yet tested in game · ⚪ not tested or not measured · 🔴 not done


---

## System requirements

| | Minimum | Recommended (what is tested) |
|---|---|---|
| Windows | Windows 10 version 1809 (build 17763), 64-bit | Windows 11 24H2 or later |
| Processor | 64-bit, 8 threads | AMD Ryzen 7 5800X3D (16 threads) |
| Graphics | Direct3D 12 with mesh shaders and Shader Model 6.6, 8 GB of video memory | NVIDIA GeForce RTX 4070 Ti, 12 GB |
| Memory | 16 GB | 32 GB (the runtime uses 20-23 GB in the open world) |
| Disk | The game's own size plus about 15 GB for caches and builds, on an SSD | NVMe SSD |
| Graphics driver | A current one from your card's maker | |
| Game | Your own Xbox Series X\|S copy: a folder with `game_scarlett_master.exe` and `MicrosoftGame.Config` | |

NVIDIA cards are the tested ones. AMD cards run on the same base (foxhound was made on an
RX 7900 XTX) but are not tested by this project. Hardware ray tracing needs a DXR 1.1 card
(GeForce RTX, Radeon RX 6000 or later, Intel Arc).

---

## Quick start (players)

The release is one ZIP, `NonbigR-<version>-windows.zip`, with
[HOW-TO-PLAY.txt](packaging/play/HOW-TO-PLAY.txt) inside. No installer, no launcher (the launcher
is not released any more; its source stays in this repository). The game is not in the ZIP:
you need your own copy.

1. **Download** the ZIP from [Releases](https://github.com/LowBacon/NonbigR/releases/latest) and
   check it against the SHA-256 on the release page: `Get-FileHash .\NonbigR-*-windows.zip`.
2. **Extract** it to a folder with about 10 GB free (not under Program Files).
3. **game-dir.txt**: replace its one line with your game folder (the one with
   `game_scarlett_master.exe`).
4. **NVIDIA, once, as Administrator:** `& ".\bin\nonbigr-runtime.exe" nv-profile --mb 2048`
   (`--mb 1024` on 8 GB cards). Without it the card can stop with `0x887A0005`.
5. **Play-NonbigR.cmd** (or **Play-NonbigR-SeriesS.cmd** on cards with 8 GB or less).

**The first start compiles the game's shader pipelines in your graphics driver once:** measured
about 30 minutes on a Ryzen 7 5800X3D with an RTX 4070 Ti (the driver takes 97 % of that time,
NonbigR's translator 2.5 %, see [docs/PERFORMANCE.md](docs/PERFORMANCE.md)). You can play during it,
with stutters. Later starts load them from the cache: 60,775 in the first minute.

In game: **F1** (or F10) settings, **F3** (or F9) performance panel, **F7** first person.
For 30 fps on a card like the RTX 4070 Ti: F1 → Shadows → the ray-traced shadows at their lowest
(measured: median 21.9 fps with the game's default ray tracing, 30.0 at its lowest). The ZIP caps the
game at 30 fps with even frame pacing (`frame_rate = 30` in `options.ini`).

---

## The launcher

The launcher is written in Rust with [egui](https://github.com/emilk/egui) on OpenGL. Measured on
the test PC (0.5.0 release build, 2026-12-03): 92 MB of memory (working set) at start, 113 MB after
opening every page (123 MB at its peak). Its default look is a Miami night drawn in code under
panels of dark frosted glass; Settings → Appearance changes the theme, background, card style,
navigation and density. The headings use **NonbigR Display**, the project's own slanted typeface (made by
[tools/make_font.py](tools/make_font.py) from Poppins, SIL Open Font License).

| Page | What it does |
|---|---|
| **Home** | The game (its own art, read from your folder), **Play**, live tiles (runtime, requirements, time played, graphics card), **Get everything** with per-component progress, **Prepare** with its eight steps, recent activity, system compatibility, and the presets. |
| **Library** | The game's details, every runtime on this PC (yours to switch between; only NonbigR's own runtimes are started), and what NonbigR takes on disk: shader cache, pipeline cache, runtimes, downloads, logs. |
| **Performance** | Live graphs of the processor, the graphics card's 3D engine, video memory and system memory, from Windows' own performance counters (the ones Task Manager reads), once a second. While the game runs: its frame rate and frame time from the runtime's log, and the runtime's own memory and video memory. |
| **Build Manager** | Builds the runtime from its source in 13 stages (environment, dependencies, configuration, crate downloads, source, Rust compile, build scripts, shader translation, shader validation, pipelines, tests, output validation, installation). Each stage shows what it really did and how long it took; the compile counts units from cargo's own messages and gives a time left once the last build's total is known. Live log, build history, cancel and retry. |
| **Settings** | Six sections. **Appearance**: themes (8 and a custom one), background, card style, navigation (rail, tabs or dock), headings, size, density, Lite mode. **Game & graphics**: game folder, memory mode, frame cap, DLSS, estimated light, sound delay, what the launcher does when the game starts. **Downloads**: each dependency with its own Get button. **Updates**: check at start, check now, skip a version, roll back. **Folders**. **Advanced**: logging, network policy, developer tools, reset and repair. |
| **Diagnostics** | Every requirement with what to do when it is missing, the last preparation, the last run's errors grouped by message, the game's log with an All / Warnings / Errors filter, and **Export a report** (a text file you can share; its path goes to the clipboard). |
| **About** | Version, links (GitHub, Releases, Discord) with copy buttons, credits and licences. |

**Updates.** When a newer release is on GitHub, the launcher shows a window with both versions, the
release notes and the download size. **Download and install** fetches `NonbigR.exe` from the release,
checks its size and its SHA-256 (GitHub's own digest of the uploaded file), keeps a backup of the
running launcher, and swaps the new one in. Your settings are in a separate file and are not touched.
If the swap fails, the old launcher is put back. **Settings → Updates → Roll back** restores the
backup.

**Where things are kept**

| Path | What |
|---|---|
| `nonbigr-launcher.json` beside `NonbigR.exe` (or in `%LOCALAPPDATA%\NonbigR`) | The launcher's settings |
| `%LOCALAPPDATA%\NonbigR\home` | The F1 menu's saved settings, DLSS, FSR and MFG files |
| `%LOCALAPPDATA%\NonbigR\cache` | Shader and pipeline caches |
| `%LOCALAPPDATA%\NonbigR\data` | The game's saves |
| `%LOCALAPPDATA%\NonbigR\logs` | Logs and reports |
| `%LOCALAPPDATA%\NonbigR\runtime`, `runtimes` | The unpacked runtime, and runtimes you built |
| `%LOCALAPPDATA%\NonbigR\updates`, `downloads` | Launcher updates (with backups), installers |

Command line: `NonbigR.exe --page <home|library|performance|builds|settings|diagnostics|about>` opens
on a page.

---

## Presets

| Preset | What it sets | Use it for |
|---|---|---|
| **Fast** | Series X profile at native 1440p, every speed switch the runtime offers | Any card, a first run |
| **Steady** | Fast, with [Arbor-mix](https://github.com/0Arbor0/Arbor-mix)'s published profile on top (31 fps on its RTX 5070 Ti; its submission split, thread counts, card windows and texture timing) | Trying it; not measured here as a whole, and two of its switches ran slower in single runs on this project's PC |
| **Performance** | Fast, plus DLSS Quality and DLSS Frame Generation 2x when the DLSS files are present, worker pools sized to your processor, the runtime at High priority | NVIDIA RTX cards: the best frame rate |
| **All in one** | Series S profile with AMD FSR 3.1, the game's compute ray tracer, the reflections stand-in | Experiments; slow with rays |
| **Series S + FSR 3.1** | 720p inside, AMD FSR 3.1 up to 1080p | Weaker or non-NVIDIA cards |
| **Ray tracing** | The game's traced light on the card's own RT cores (DXR 1.1, `VICTORY_HW_RT=1`) | Experimental, being measured |
| **Classic** | The earlier runtime (fxceless's victory-gta6), with its own saves | Comparison only |

---

## How it works

```
 your game folder                NonbigR.exe (launcher, Rust/egui)
 game_scarlett_master.exe  ──►   finds the game · gets DLSS/FSR · prepares caches · builds · updates
 *.rpf archives                          │  starts
                                         ▼
                                 victory.exe (runtime, Rust)
   victory-loader   loads the console executable, maps its sections, resolves its imports
   victory-hle      answers the console's system calls (memory, files, threads, audio, input,
                    networking kept to this PC only), FidelityFX and Streamline bridges
   victory-gpu      the console's D3D12.X command lists → Direct3D 12 on your card: resources,
                    descriptors, copies, ray tracing structures, frame pacing, F1 menu, F3 panel
   victory-shader   console RDNA 2 (GFX10) shader machine code → DXIL, checked by Microsoft's
                    validator (dxil.dll), cached on disk
                                         ▼
                                 Direct3D 12 → your graphics card
```

Deeper reading: [architecture](docs/dev/ARCHITECTURE.md),
[shader translation](docs/dev/SHADER_TRANSLATION.md), [graphics memory](docs/GPU_MEMORY.md),
[the V1 engineering audit and plan](docs/engineering/README.md).

---

## Graphics, ray tracing and upscaling

- **Shaders.** The console's GPU programs are translated from RDNA 2 machine code to DXIL, Direct3D
  12's shader format, and every translated program is checked by Microsoft's DXIL validator before it
  is cached. 64-lane console programs are fitted to 32-lane NVIDIA waves where their cross-lane code
  allows ([details](docs/NVIDIA_WAVE64_COMPATIBILITY.md)).
- **Ray tracing.** The game builds its own ray tracing structures for the console's hardware. The
  runtime can (a) leave rays unanswered and light the scene with an estimate (the default, fast), (b)
  run the game's own structure builder and traversal in compute (`VICTORY_BVH_BUILDER=1`, any card,
  slow), or, new in this merge, (c) rebuild the structures as **DXR 1.1** acceleration structures and
  run the traversal loops as `RayQuery` on the card's RT cores (`VICTORY_HW_RT=1`, the **Ray tracing**
  preset, also in the F1 menu as HARDWARE RAY TRACING). Shadow rays with no structure are now treated
  as occluded, which removes the grid of white dots in shade (upstream PR #3874).
- **Upscaling and frame generation.** NVIDIA DLSS Super Resolution and DLSS Frame Generation through
  NVIDIA Streamline; AMD FSR 3.1 through AMD's PC FidelityFX DLLs (the game's own FSR calls go to
  them); MFG Unlocker for RTX 20 and 30 cards. RTX 40 cards do 2x frame generation; more needs an
  RTX 50 card.

---

## Performance

What the merge brought (upstream's own measurements, not repeated here yet): particle light atlas
programs run as local waves (#3896, upstream measured indoor scenes on NVIDIA at 26-31 fps where they
were 4-8), page-mapping copies take their locks once per call (#3850, worst streaming frame 170-210 ms
where it was 300-555 ms), copies remember the ranges they took whole (#3818), copy-back by memory
class (#3838), residency priority for 8 GB cards (#3804), and a texture census on its own thread
(#3267).

What this project measured, and how: [docs/PERFORMANCE.md](docs/PERFORMANCE.md) and
[where things stand](#where-things-stand-2026-12-03). Upstream pull requests' own numbers come from
other hardware and are not claimed here.

---

## Network, privacy and safety

- **The game reaches only this PC.** The runtime refuses every outside connection and name lookup the
  game tries (always on; no switch turns it off).
- **The launcher's network code is one file** ([net.rs](crates/nonbigr-launcher/src/net.rs)): HTTPS
  through Windows' own TLS, to a fixed list of hosts, enforced by tests. At start it asks
  `api.github.com` for NonbigR's latest release (turn this off in Settings). Everything else is
  downloaded only when you press a button: updates (SHA-256 checked), rustup (SHA-256 checked),
  Visual Studio Build Tools (Authenticode signature checked), and DLSS, FSR and MFG Unlocker through
  the runtime's own `get-dlss`, `get-fsr` and `get-mfg` commands (from NVIDIA's, AMD's and the mod
  author's GitHub). No telemetry, no accounts, no personal data, a generic user agent.
- **Only NonbigR's runtimes are started.** The launcher reads a runtime file and starts it only if it
  carries NonbigR's mark; other builds of VIctory are listed but not run.

---

## Build from source (developers)

### What you need

| Tool | Why | How to install |
|---|---|---|
| **Rust** (stable, 1.88 or newer) | Compiles the launcher and the runtime | Run `rustup-init.exe` from [rustup.rs](https://rustup.rs) and accept the defaults (target `x86_64-pc-windows-msvc`). Or let the launcher do it: Settings → Developer tools on, then Home → Get everything. |
| **Visual Studio 2022 Build Tools** with the *Desktop development with C++* workload | The MSVC linker and the Windows SDK, which Rust uses on Windows | [Download the Build Tools](https://aka.ms/vs/17/release/vs_BuildTools.exe), tick *Desktop development with C++*. The launcher's Developer tools option installs exactly this workload. |
| **Windows SDK** (comes with the workload) | `rc.exe` puts the icon and version details in `NonbigR.exe` | Part of the workload above |
| **Git** | Fetches the source | [git-scm.com](https://git-scm.com/download/win) |
| Python 3 with Pillow, numpy, fontTools | Only to redraw the logo or the font | `pip install pillow numpy fonttools` |

### The launcher

```powershell
git clone https://github.com/LowBacon/NonbigR
cd NonbigR
cargo test -p nonbigr-launcher          # 90 tests
cargo build --release -p nonbigr-launcher
# -> target\release\NonbigR.exe (without a runtime inside)
```

### The runtime

```powershell
# VIctory-NVIDIA answers HTTP 451 since 2026-12-01: use an existing clone that has 5fabb46e
cd VIctory-NVIDIA
git checkout 5fabb46e
git apply ..\NonbigR\patches\victory-nvidia\nonbigr-on-victory-nvidia-5fabb46e.patch
cargo build --release -p victory        # about 6 minutes on 16 threads
# -> target\release\victory.exe
```

NonbigR's own runtime (the next one, not in a release yet):

```powershell
git clone https://github.com/tyr0nsur/Darner
cd Darner
git checkout 8ac9e815
git apply ..\NonbigR\patches\nonbigr-runtime\nonbigr-runtime-on-darner-8ac9e815.patch
cargo build --release --locked -p nonbigr-runtime
# -> target\release\nonbigr-runtime.exe (VICTORY_ and DARNER_ settings still work)
```

The Build Manager builds every layout (`apps\nonbigr-runtime`, `apps\darner`, `apps\victory`).

For in-run A/B measurements, build with `--features ab` and run with
`VICTORY_AB=<seconds>,<switch>,<switch>,...`; `python tools/ab_report.py <log>` sums it up.

Or point **Settings → Runtime source** at that folder and press **Build runtime** in the Build
Manager: it runs the same steps with live progress and installs the result.

### One file with the runtime inside (as released)

```powershell
cd NonbigR
$env:NONBIGR_RUNTIME_EXE = "C:\path\to\VIctory-NVIDIA\target\release\victory.exe"
cargo build --release -p nonbigr-launcher
```

More: [docs/dev/DEVELOPMENT.md](docs/dev/DEVELOPMENT.md) and the patch's
[README](patches/victory-nvidia/README.md).

---

## Testing

Everything here runs without the game.

| Suite | Command | Last result |
|---|---|---|
| Launcher | `cargo test -p nonbigr-launcher` | ✅ 90 of 90 passed, 0 failed (2026-12-07) |
| Graphics checks (WARP) | `cargo test -p nonbigr-gfxdiag` | ✅ 13 of 13 passed, 0 failed (2026-12-07) |
| Texture decoding | `cargo test -p nonbigr-texture` | ✅ 14 of 14 passed, 0 failed (2026-12-07) |
| ZIP packaging tool | `python tools/test_package_zip.py` | ✅ 12 of 12 passed, 0 failed (2026-12-07) |
| **NonbigR's runtime** (larp `5fda31e` + 6 commits, [patches/nonbigr-runtime-larp](patches/nonbigr-runtime-larp/README.md)) | `cargo test --release --locked --workspace` in its checkout | ✅ 913 of 913 passed, 0 failed, 46 ignored by design (GPU benchmarks, machine-specific checks) (2026-12-07): gpu 383, hle 260, game 63, shader 57, app 55, formats 49, core 28, loader 14, pipeline 3, sources 1 |
| 0.5.0's runtime: shaders | `cargo test --release -p victory-shader --lib` (in the runtime checkout) | ✅ 541 of 541 passed, 0 failed, 11 ignored (2026-12-03) |
| 0.5.0's runtime: GPU layer | `cargo test --release -p victory-gpu --lib` | ✅ 1,140 of 1,140 passed, 0 failed, 68 ignored benchmarks and machine-specific checks (2026-12-03) |
| 0.5.0's runtime: app | `cargo test --release -p victory` | ✅ 96 of 96 passed, 0 failed, 2 ignored (2026-12-03) |
| 0.5.0's runtime: HLE | `cargo test --release -p victory-hle --lib` | ✅ 473 of 473 passed, 0 failed (2026-12-03) |
| 0.5.0's runtime: loader | `cargo test --release -p victory-loader` | ✅ 80 of 80 passed, 0 failed (2026-12-03) |
| NonbigR's runtime on Darner (before larp) | `cargo test --release --workspace` in its checkout | ✅ 3,608 of 3,608 passed, 0 failed (2026-12-07) |
| Shader census (your game files) | `victory translate --validate` ([docs/TESTING.md](docs/TESTING.md)) | ✅ 25,694 of 25,694 validated (2026-12-01) |
| In-game bench (hands-free) | `bash tools/bench.sh` / `tools/sweep.sh` ([docs/TESTING.md](docs/TESTING.md)) | 10 complete runs, 2026-12-01 |

The launcher's tests cover the update check (version order, digests, the swap and its backup),
downloads (allowed hosts only, size and SHA-256 checks), the dependency installer (nothing is started
when a component is present or not for this PC), the build stages (cargo's messages counted; a blank
source folder blocks with a reason and starts nothing), the live counters, presets, migration from
NonbigR, and the network policy.

---

## Troubleshooting

| Symptom | What to do |
|---|---|
| Black screen at the first start | Pipelines are not made yet: play once, then Home → Prepare again, so the pipeline step makes them ahead. |
| "No runtime" in the top bar | Download `NonbigR.exe` again (it carries the runtime), or build it in the Build Manager. |
| Black or late textures | Video memory is full, often with frame generation on: Settings → Graphics → Memory: Balanced or Low. |
| White screen while driving | Turn DLSS off in F1 to see whether its history is the cause, and report it on Discord with a report from Diagnostics. |
| Stutter in new areas | Shaders and pipelines being made: Prepare again after playing. |
| The update check failed | Check your connection; or turn it off in Settings → Updates. |

Full guide: [docs/user/TROUBLESHOOTING.md](docs/user/TROUBLESHOOTING.md). Ask on
[Discord](https://discord.gg/g6FZ9XwW8j), and attach the report from **Diagnostics → Export a report**.

---

## Known limitations

- 30 fps without frame generation has not been reached in any measured run (13.7-20.5 fps).
- Reflections on glass and water are approximations (sky light where rays miss); hardware ray
  tracing is new and not yet checked in game by this project (an upstream report has it crash on
  an RTX 4070 Ti).
- The 71 oversize mesh programs are linked when their pipelines are made; 21 of them were never
  met in the recorded sessions, so their pairs are checked only when the game makes them.
- Memory use is high: about 26 GB committed in the open world on a 32 GB PC.
- The white screen while driving is not explained yet (descriptor heap cap or DLSS history).
- Saves are kept per runtime; Classic cannot read the current runtime's saves.

More: [docs/KNOWN_ISSUES.md](docs/KNOWN_ISSUES.md).

---

## Roadmap

1. The prepared game measurements, one game at a time: Steady against Fast; Steady with and
   without the L0 heap (`VICTORY_PORT_L0`); `VICTORY_ASK_FIRST`; `VICTORY_PASSES_HOT=0`. Then the
   in-run A/B of the 2026-12-02 refresh changes and one run on the game's own Series S profile.
2. Lower the preparing thread's 45-61 ms a frame toward 33 ms (30 fps): the helper-thread waits
   (24.8 % of its time) and the 185 MB graphics heap's refreshes first.
3. Check hardware ray tracing in game on this card: stability first, then reflections and light.
4. A debug-layer run to confirm the D3D12 state fixes, and a drive with logs for the white screen.
5. Memory: the snapshot and texture-pool changes (#4926, #4890) once they can be measured.

Details: [docs/ROADMAP.md](docs/ROADMAP.md).

---

## Credits

- **[VIctory](https://github.com/Marvisak/VIctory)**: Marvisak and contributors, the runtime everything
  here descends from (GPL-3.0-or-later). (The repository answers HTTP 451 since 2026-12-01.)
- **[foxhound](https://github.com/readmet3xt-lab/foxhound)**: readmet3xt-lab.
- **[VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)**: pepezin-ai and trustno1-coder,
  and the hundreds of contributors whose pull requests it merges; the authors of the pull requests
  NonbigR ported are named in [THIRD_PARTY.md](THIRD_PARTY.md). (HTTP 451 since 2026-12-01.)
- **[Arbor-mix](https://github.com/0Arbor0/Arbor-mix)**: 0Arbor0 (GPL-3.0-or-later): the measured profile
  behind the Steady preset, `VICTORY_FORCE_PRESSURE` and `VICTORY_PORT_L0`.
- **[victory-gta6](https://github.com/fxceless/victory-gta6)**: fxceless and contributors (Classic, the
  mouth fix #927).
- **Poppins**: Indian Type Foundry and Jonny Pinhorn, SIL Open Font License 1.1 (the launcher's text,
  and the base of NonbigR Display).
- **egui / eframe**, **ureq**, **native-tls**, **sha2**, **serde**, **image**, **windows-sys**: their
  authors (MIT or Apache-2.0).

Everything outside this repository, with versions and licences: [THIRD_PARTY.md](THIRD_PARTY.md).

## License

NonbigR is free software under the [GNU General Public License v3.0 or later](LICENSE). The logo is
the project owner's artwork. NVIDIA DLSS and Streamline, and AMD FidelityFX, belong to their makers
and are not part of this repository or of `NonbigR.exe`.

<p align="center"><a href="https://discord.gg/g6FZ9XwW8j"><b>Join the NonbigR Discord</b></a> · <a href="https://fluxer.gg/Z36ZMTp9"><b>Join us on Fluxer</b></a></p>
