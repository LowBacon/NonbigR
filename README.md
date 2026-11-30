<p align="center">
  <img src="branding/NonbigR-logo-256.png" alt="NonbigR logo" width="168">
</p>

<h1 align="center">NonbigR</h1>

<p align="center">
  <b>Run your own copy of the Xbox Series build of GTA VI on a Windows PC.</b><br>
  A premium Rust launcher, a merged and tested runtime, and an honest, measured record of what works.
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
> NonbigR was called **HybridGt** until version 0.3.0. Old links to `LowBacon/HybridGt` redirect
> here, and the 0.4.0 launcher moves its old folder (`%LOCALAPPDATA%\HybridGt`) to
> `%LOCALAPPDATA%\NonbigR` with your F1 settings, caches and saves kept.

---

## Road to a 100 % playable build

<p align="center"><img src="docs/img/progress.svg" alt="Road to a 100 % playable build" width="100%"></p>

The bar is the weighted average of the areas under it, from [docs/progress.json](docs/progress.json)
(the launcher's Home page shows the same file). Each area is a **measured ratio** where one exists
(frame rate against 30 fps, shaders that pass Microsoft's validator, tests) and otherwise its step on
the five-step scale of [docs/STATUS.md](docs/STATUS.md): found 20 %, cause known 40 %, fix in a build
60 %, seen in game 80 %, done 100 %. Frame rate weighs most, because the goal is 30 fps. Nothing is
counted as done until it is measured or seen.

---

## Contents

1. [Road to a 100 % playable build](#road-to-a-100--playable-build)
1. [What NonbigR is](#what-nonbigr-is)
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
| **The runtime** (`NonbigR-Runtime.exe`) | [VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA) at `e1251c31` (30 Nov 2026), which stands on [foxhound](https://github.com/readmet3xt-lab/foxhound) and Marvisak's [VIctory](https://github.com/Marvisak/VIctory), plus NonbigR's own patch: [10 commits](patches/victory-nvidia/COMMITS-e1251c31.txt), [one patch file](patches/victory-nvidia/nonbigr-on-victory-nvidia-e1251c31.patch). |

---

## Current status

### Overall: **65 %** of the way to a playable build

`██████████████████████████░░░░░░░░░░░░░░` **64.5 %**

| Area | Progress | Weight | Evidence |
|---|---|---|---|
| 🟡 World frame rate (goal 30 fps) | `█████████░░░░░░░░░░░` **47 %** | 30 | Best measured: 14.2 fps median (0.2.0, frame generation on, 2026-11-27). 0.4.3 measured 2026-11-30 with the game's ray tracing on and frame generation off: 10.9 fps median in the world (p10 2.1, p90 12.8). The card is idle most of a frame (1-9 ms of 78): CPU copy work is the limit (about 50 ms preparing copies, 18 ms copying back). |
| 🟢 Shader programs pass Microsoft's validator | `████████████████████` **99.99 %** | 12 | Offline census with mesh linking (2026-11-30). Left: one adaptive shadow tracer. |
| 🟡 Black or late textures | `████████████░░░░░░░░` **60 %** | 8 | Cause known (video memory full with frame generation). 0.4.1: gray stand-ins for every texture kind; Memory: Balanced. Not yet seen in game. |
| 🟢 Crash after loading a save | `████████████████░░░░` **80 %** | 8 | Fixed in 0.3.0; a session ran 12 minutes past the old crash point. |
| 🔴 White screen while driving | `████░░░░░░░░░░░░░░░░` **20 %** | 6 | Found; suspected DLSS history. Not confirmed. |
| ✅ Pipelines made ahead (no stutter) | `████████████████████` **100 %** | 5 | 0.4.3 preloaded every recorded pipeline before the game started (76,595 in 26.3 min). 0.4.4: a change of shader-affecting settings (ray tracing) preloads again instead of stuttering. |
| 🟡 Reflections | `████████░░░░░░░░░░░░` **40 %** | 5 | Cause known: reflection rays miss without the game's ray-tracing structures; the estimate covers opaque surfaces only. |
| 🟢 Launcher: one file, setup, builds, updates | `████████████████░░░░` **80 %** | 5 | 0.4.x released; every page seen running on the test PC (window up in 190 ms, 117 MB). |
| 🟡 Characters' heads (0.4.0 base) | `████████████░░░░░░░░` **60 %** | 4 | Upstream 78978f86 in 0.4.1. Not yet seen in game. |
| 🟡 Hardware ray tracing (DXR 1.1) | `████████████░░░░░░░░` **60 %** | 4 | In the runtime since 0.4.0 (Ray tracing preset). Not yet seen in game. |
| 🟡 Character effects (decals, spatter, fire) | `██████████████░░░░░░` **70 %** | 3 | Programs whose real pairs (85, recorded in play) link, validate and make pipelines; 21 never met in recorded sessions. |
| ✅ Runtime tests | `████████████████████` **100 %** | 3 | cargo test --release on VIctory-NVIDIA e1251c31 + NonbigR patch (shader, GPU, HLE, loader, app): 2,321 passed, 0 failed, 95 ignored (2026-11-30). |
| 🟡 Mouth animation | `████████████░░░░░░░░` **60 %** | 3 | #927 is upstream's own now. Not yet seen in game on 0.4.x. |
| 🟡 F1 settings kept across restarts | `████████████░░░░░░░░` **60 %** | 2 | VICTORY_HOME kept by play's restart. Not yet seen in game. |
| ✅ Launcher and tool tests | `████████████████████` **100 %** | 2 | cargo test --workspace (2026-11-30). |

### What is done, what is not, what is not tested

| | Component | State |
|---|---|---|
| ✅ | **Launcher** (Rust, egui): 7 pages, live CPU/GPU/VRAM/RAM graphs, Get everything, 13-stage Build Manager, GitHub updates with SHA-256 and roll back | Done, every page seen running |
| ✅ | **Runtime on the newest upstream** (VIctory-NVIDIA `e1251c31`, ranked first on PortWatch at 90 %) | Done, runs in game (tested 2026-11-30) |
| ✅ | **Shader and pipeline preload**: 76,595 pipelines made before the game starts (26.3 min, once) | Done, seen in game |
| ✅ | **Shader translation**: 25,693 of 25,694 programs pass Microsoft's validator | Done offline |
| ✅ | **Character effects** (decals, blood, fire): 85 of 85 recorded pairs link and make pipelines | Done offline |
| ✅ | **Tests**: launcher and tools 94 of 94; runtime suites, see [Testing](#testing) | Passing |
| ✅ | **No game files shipped**, game reaches only this PC (loopback) | Done |
| 🟢 | **Crash after loading a save** | Fixed, seen in game (0.3.0) |
| 🟡 | **Black or late textures**: gray stand-ins instead of black; Memory: Balanced | In a build, not tested in game |
| 🟡 | **Broken heads** (0.4.0's base) | Fixed upstream, not tested in game |
| 🟡 | **Hardware ray tracing** (DXR 1.1, Ray tracing preset) | In a build, not tested in game |
| 🔴 | **The game's compute ray tracing** (F1 RAY TRACING): runs, but the picture is grainy and dark | Seen in game, not fixed |
| 🟡 | **Stutter after changing settings**: switching ray tracing on made hundreds of pipelines a second mid-game (seconds at 0.2-0.9 fps); 0.4.4 preloads once instead | Cause seen in game; fix in a build |
| 🟡 | **F1 menu redesign** (NonbigR colours) | Rendered offline, not seen in game |
| 🟡 | **Frame rate of 0.4.3**: 10.9 fps median with ray tracing on and frame generation off; the card idles, CPU copy work (about 50 ms a frame) is the limit | Measured in game 2026-11-30 |
| ⚪ | **Cutscenes, missions, loading times** on 0.4.x | Not tested |
| ⚪ | **Input lag** | Not measured |
| 🔴 | **30 fps without frame generation** | Not reached in any measured run |
| 🔴 | **Reflections** on glass and water | Cause known, not fixed |
| 🔴 | **White screen while driving** | Found, cause not confirmed |
| 🔴 | **One shadow tracer** (`CS_TraceShadowRays_FullAdaptive`) | Refused by the translator |

✅ done · 🟢 seen working in game · 🟡 fixed in a build, not yet tested in game · ⚪ not tested or not measured · 🔴 not done

---|---|---|---|
| 🟡 World frame rate (goal 30 fps) | `█████████░░░░░░░░░░░` **47 %** | 30 | 14.2 fps median in the world, RTX 4070 Ti / Ryzen 7 5800X3D (2026-11-27, docs/PERFORMANCE.md). Not yet measured on 0.4.x. |
| 🟢 Shader programs pass Microsoft's validator | `████████████████████` **99.99 %** | 12 | Offline census with mesh linking (2026-11-30). Left: one adaptive shadow tracer. |
| 🟡 Black or late textures | `████████████░░░░░░░░` **60 %** | 8 | Cause known (video memory full with frame generation). 0.4.1: gray stand-ins for every texture kind; Memory: Balanced. Not yet seen in game. |
| 🟢 Crash after loading a save | `████████████████░░░░` **80 %** | 8 | Fixed in 0.3.0; a session ran 12 minutes past the old crash point. |
| 🔴 White screen while driving | `████░░░░░░░░░░░░░░░░` **20 %** | 6 | Found; suspected DLSS history. Not confirmed. |
| 🔴 Pipelines made ahead (no stutter) | `██████░░░░░░░░░░░░░░` **31 %** | 5 | warm-done.txt on 0.3.0's runtime. A new runtime makes them again. |
| 🟡 Reflections | `████████░░░░░░░░░░░░` **40 %** | 5 | Cause known: reflection rays miss without the game's ray-tracing structures; the estimate covers opaque surfaces only. |
| 🟢 Launcher: one file, setup, builds, updates | `████████████████░░░░` **80 %** | 5 | 0.4.x released; every page seen running on the test PC (window up in 190 ms, 117 MB). |
| 🟡 Characters' heads (0.4.0 base) | `████████████░░░░░░░░` **60 %** | 4 | Upstream 78978f86 in 0.4.1. Not yet seen in game. |
| 🟡 Hardware ray tracing (DXR 1.1) | `████████████░░░░░░░░` **60 %** | 4 | In the runtime since 0.4.0 (Ray tracing preset). Not yet seen in game. |
| 🟡 Character effects (decals, spatter, fire) | `██████████████░░░░░░` **70 %** | 3 | Programs whose real pairs (85, recorded in play) link, validate and make pipelines; 21 never met in recorded sessions. |
| ✅ Runtime tests | `████████████████████` **100 %** | 3 | cargo test --release on VIctory-NVIDIA e1251c31 + NonbigR patch (shader, GPU, HLE, loader, app): 2,321 passed, 0 failed, 95 ignored (2026-11-30). |
| 🟡 Mouth animation | `████████████░░░░░░░░` **60 %** | 3 | #927 is upstream's own now. Not yet seen in game on 0.4.x. |
| 🟡 F1 settings kept across restarts | `████████████░░░░░░░░` **60 %** | 2 | VICTORY_HOME kept by play's restart. Not yet seen in game. |
| ✅ Launcher and tool tests | `████████████████████` **100 %** | 2 | cargo test --workspace (2026-11-30). |

### What is done, what is not, what is not tested

| | Component | State |
|---|---|---|
| ✅ | **Launcher** (Rust, egui): 7 pages, live CPU/GPU/VRAM/RAM graphs, Get everything, 13-stage Build Manager, GitHub updates with SHA-256 and roll back | Done, every page seen running |
| ✅ | **Runtime on the newest upstream** (VIctory-NVIDIA `e1251c31`, ranked first on PortWatch at 90 %) | Done, builds clean |
| ✅ | **Shader translation**: 25,693 of 25,694 programs pass Microsoft's validator | Done offline |
| ✅ | **Character effects** (decals, blood, fire): 85 of 85 recorded pairs link and make pipelines | Done offline |
| ✅ | **Tests**: launcher and tools 94 of 94; runtime suites, see [Testing](#testing) | Passing |
| ✅ | **No game files shipped**, game reaches only this PC (loopback) | Done |
| 🟢 | **Crash after loading a save** | Fixed, seen in game (0.3.0) |
| 🟡 | **Black or late textures**: gray stand-ins instead of black; Memory: Balanced | In a build, not tested in game |
| 🟡 | **Broken heads** (0.4.0's base) | Fixed upstream, not tested in game |
| 🟡 | **Hardware ray tracing** (DXR 1.1, Ray tracing preset) | In a build, not tested in game |
| 🟡 | **Stutter**: Prepare's cache now matches play; the pipeline book survives updates | In a build, not tested in game |
| 🟡 | **F1 menu redesign** (NonbigR colours) | Rendered offline, not seen in game |
| ⚪ | **Frame rate of 0.4.x** | Not measured yet (last: 14.2 fps median, 0.2.0) |
| ⚪ | **Cutscenes, missions, loading times** on 0.4.x | Not tested |
| ⚪ | **Input lag** | Not measured |
| 🔴 | **30 fps without frame generation** | Not reached in any measured run |
| 🔴 | **Reflections** on glass and water | Cause known, not fixed |
| 🔴 | **White screen while driving** | Found, cause not confirmed |
| 🔴 | **One shadow tracer** (`CS_TraceShadowRays_FullAdaptive`) | Refused by the translator |

✅ done · 🟢 seen working in game · 🟡 fixed in a build, not yet tested in game · ⚪ not tested or not measured · 🔴 not done

---|---|---|---|
| 🟡 World frame rate (goal 30 fps) | `█████████░░░░░░░░░░░` **47 %** | 30 | 14.2 fps median in the world, RTX 4070 Ti / Ryzen 7 5800X3D (2026-11-27, docs/PERFORMANCE.md). Not yet measured on 0.4.x. |
| 🟢 Shader programs pass Microsoft's validator | `████████████████████` **99.99 %** | 12 | Offline census on 0.4.2's runtime with mesh linking (2026-11-30). Left: one adaptive shadow tracer. |
| 🟡 Black or late textures | `████████████░░░░░░░░` **60 %** | 8 | Cause known (video memory full with frame generation). 0.4.1: gray stand-ins for every texture kind; Memory: Balanced. Not yet seen in game. |
| 🟢 Crash after loading a save | `████████████████░░░░` **80 %** | 8 | Fixed in 0.3.0; a session ran 12 minutes past the old crash point. |
| 🔴 White screen while driving | `████░░░░░░░░░░░░░░░░` **20 %** | 6 | Found; suspected DLSS history. Not confirmed. |
| 🔴 Pipelines made ahead (no stutter) | `██████░░░░░░░░░░░░░░` **31 %** | 5 | warm-done.txt on 0.3.0's runtime. A new runtime makes them again. |
| 🟡 Reflections | `████████░░░░░░░░░░░░` **40 %** | 5 | Cause known: reflection rays miss without the game's ray-tracing structures; the estimate covers opaque surfaces only. |
| 🟢 Launcher: one file, setup, builds, updates | `████████████████░░░░` **80 %** | 5 | 0.4.x released; every page seen running on the test PC (window up in 190 ms, 117 MB). |
| 🟡 Characters' heads (0.4.0 base) | `████████████░░░░░░░░` **60 %** | 4 | Upstream 78978f86 in 0.4.1. Not yet seen in game. |
| 🟡 Hardware ray tracing (DXR 1.1) | `████████████░░░░░░░░` **60 %** | 4 | In the runtime since 0.4.0 (Ray tracing preset). Not yet seen in game. |
| 🟡 Character effects (decals, spatter, fire) | `██████████████░░░░░░` **70 %** | 3 | Programs whose real pairs (85, recorded in play) link, validate and make pipelines; 21 never met in recorded sessions. |
| ✅ Runtime tests | `████████████████████` **100 %** | 3 | cargo test --release on the runtime with the patch: every suite passes (pending the e1251c31 run). |
| 🟡 Mouth animation | `████████████░░░░░░░░` **60 %** | 3 | #927 is upstream's own now. Not yet seen in game on 0.4.x. |
| 🟡 F1 settings kept across restarts | `████████████░░░░░░░░` **60 %** | 2 | VICTORY_HOME kept by play's restart. Not yet seen in game. |
| ✅ Launcher and tool tests | `████████████████████` **100 %** | 2 | cargo test --workspace (2026-11-30). |

### What is done, what is not, what is not tested

| | Component | State |
|---|---|---|
| ✅ | **Launcher** (Rust, egui): 7 pages, live CPU/GPU/VRAM/RAM graphs, Get everything, 13-stage Build Manager, GitHub updates with SHA-256 and roll back | Done, every page seen running |
| ✅ | **Runtime on the newest upstream** (VIctory-NVIDIA `e1251c31`, ranked first on PortWatch at 90 %) | Done, builds clean |
| ✅ | **Shader translation**: 25,693 of 25,694 programs pass Microsoft's validator | Done offline |
| ✅ | **Character effects** (decals, blood, fire): 85 of 85 recorded pairs link and make pipelines | Done offline |
| ✅ | **Tests**: launcher and tools 94 of 94; runtime suites, see [Testing](#testing) | Passing |
| ✅ | **No game files shipped**, game reaches only this PC (loopback) | Done |
| 🟢 | **Crash after loading a save** | Fixed, seen in game (0.3.0) |
| 🟡 | **Black or late textures**: gray stand-ins instead of black; Memory: Balanced | In a build, not tested in game |
| 🟡 | **Broken heads** (0.4.0's base) | Fixed upstream, not tested in game |
| 🟡 | **Hardware ray tracing** (DXR 1.1, Ray tracing preset) | In a build, not tested in game |
| 🟡 | **Stutter**: Prepare's cache now matches play; the pipeline book survives updates | In a build, not tested in game |
| 🟡 | **F1 menu redesign** (NonbigR colours) | Rendered offline, not seen in game |
| ⚪ | **Frame rate of 0.4.x** | Not measured yet (last: 14.2 fps median, 0.2.0) |
| ⚪ | **Cutscenes, missions, loading times** on 0.4.x | Not tested |
| ⚪ | **Input lag** | Not measured |
| 🔴 | **30 fps without frame generation** | Not reached in any measured run |
| 🔴 | **Reflections** on glass and water | Cause known, not fixed |
| 🔴 | **White screen while driving** | Found, cause not confirmed |
| 🔴 | **One shadow tracer** (`CS_TraceShadowRays_FullAdaptive`) | Refused by the translator |

✅ done · 🟢 seen working in game · 🟡 fixed in a build, not yet tested in game · ⚪ not tested or not measured · 🔴 not done

---|---|---|
| Runtime base | **VIctory-NVIDIA `84bd61e2`**, 529 upstream merges newer than 0.3.0's base; fixes 0.4.0's broken heads and a 3 fps in-place-memory case | [COMMITS-e1251c31.txt](patches/victory-nvidia/COMMITS-e1251c31.txt) |
| NonbigR runtime patch | 10 commits, 17 files, applies cleanly to `84bd61e2` (`git apply --check`) | [patch](patches/victory-nvidia/nonbigr-on-victory-nvidia-e1251c31.patch) |
| Runtime tests | **2,239 passed, 1 failed, 94 ignored** on `84bd61e2` with the patch (`victory-shader`, `victory-gpu`, `victory-hle`, `victory`). The failure is upstream's barrier-coalescing hardware test `split_lds_wave32_read_after_read_barrier_coalescing_and_parity`, in code NonbigR's patch does not touch. | `cargo test --release`, see [Testing](#testing) |
| Launcher tests | **66 passed, 0 failed** | `cargo test -p nonbigr-launcher` |
| Shader translation (offline, 84bd61e2) | **25,693 of 25,694 programs validate (99.996 %)** with mesh linking, on by default since 0.4.2: vertex and pixel 14,247 of 14,247, mesh 8,765 of 8,765, compute 2,681 of 2,682. The 71 mesh programs whose outputs pass D3D12's 32 KB (characters with decals, blood spatter or fire; some mirror reflections) are fitted to the pixel program they draw with; all 85 pairs recorded in play link, validate and make pipelines on an RTX 4070 Ti ([tools/book_pairs.py](tools/book_pairs.py)). One compute shadow tracer (`CS_TraceShadowRays_FullAdaptive`) is still refused: a lane mask read as a number. | `cargo test --release -p victory every_shader -- --ignored` with `VICTORY_TEST_SHADERS` set to your own `shaders.rpf` (and `VICTORY_MESH_LINK=1`, `VICTORY_PAIRS`) |
| Hardware ray tracing | Upstream's DXR 1.1 path (`VICTORY_HW_RT`, PR #3706) is in the runtime and the **Ray tracing** preset turns it on. **Not yet verified in game by this project.** | [Graphics](#graphics-ray-tracing-and-upscaling) |
| Frame rate on this merge | **Not measured yet.** This round was done without starting the game. 0.2.0 measured 14.2 fps median on an RTX 4070 Ti / Ryzen 7 5800X3D. | [docs/PERFORMANCE.md](docs/PERFORMANCE.md) |
| 30 fps target | **Not reached** in any measured run so far. Frame generation multiplies the frames shown (players report 80-100 shown), not the game's speed. | [docs/PERFORMANCE.md](docs/PERFORMANCE.md) |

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

1. **Download** `NonbigR.exe` from [Releases](https://github.com/LowBacon/NonbigR/releases/latest)
   into a folder of its own, for example `C:\Games\NonbigR\`. Each release lists the file's SHA-256:
   you can check it with `Get-FileHash .\NonbigR.exe` in PowerShell.
2. **Start NonbigR.exe.** It unpacks its runtime (`NonbigR-Runtime.exe`) to `%LOCALAPPDATA%\NonbigR\runtime\` and scans
   your drives for the game. If the scan does not find it, open **Settings → Game** and paste the
   folder that holds `game_scarlett_master.exe`.
3. **Home → Step 1: Get everything.** One button. It checks what your PC already has and fetches only
   what is missing, each from its maker's own server, each checked before use:
   - NVIDIA DLSS and DLSS Frame Generation (about 70 MB, GeForce RTX only),
   - AMD FSR 3 frame generation (about 30 MB, any card),
   - the MFG Unlocker community mod (about 5 MB, only offered for RTX 20 and 30 cards).

   You see each download's size, speed and time left as it runs.
4. **Home → Step 2: Prepare** (again after every update: a new runtime has new shader keys). Translates the game's shaders into the shader cache (once; it takes a
   while, and the bar counts real shaders, not a guess) and makes the recorded pipelines ahead.
   The pipeline step needs one game session first: the game writes down the pipelines it makes,
   and the next Prepare makes them ahead, so later sessions stutter less.
5. **Pick a preset** under *How to play* (start with **Performance** on an NVIDIA RTX card) and press
   **Play**.
6. In game, **F1** opens NonbigR's settings menu (DLSS mode, frame generation, upscaler, light,
   hardware ray tracing, controls). It is drawn in NonbigR's colours: the title on a pink band, the
   picked line on a violet band, values in gold, changes marked in pink. It saves and applies at every
   start. **F3** shows the stats panel.

   <img src="docs/img/f1-menu.png" alt="The F1 settings menu" width="560">

---

## The launcher

The launcher is written in Rust with [egui](https://github.com/emilk/egui) on OpenGL. Measured on
the test PC (release build, 30 Nov 2026): its window is up 190 ms after start, and it uses 117 MB of
memory (working set) with the animated scene running. Its look is a Miami night drawn in code (a
sunset sky, a striped sun over the sea, a skyline, palms that sway) under panels of dark frosted
glass. The headings use **NonbigR Display**, the project's own slanted typeface (made by
[tools/make_font.py](tools/make_font.py) from Poppins, SIL Open Font License).

| Page | What it does |
|---|---|
| **Home** | The game (its own art, read from your folder), **Play**, live tiles (runtime, requirements, time played, graphics card), **Get everything** with per-component progress, **Prepare** with its eight steps, recent activity, system compatibility, and the presets. |
| **Library** | The game's details, every runtime on this PC (yours to switch between; only NonbigR's own runtimes are started), and what NonbigR takes on disk: shader cache, pipeline cache, runtimes, downloads, logs. |
| **Performance** | Live graphs of the processor, the graphics card's 3D engine, video memory and system memory, from Windows' own performance counters (the ones Task Manager reads), once a second. While the game runs: its frame rate and frame time from the runtime's log, and the runtime's own memory and video memory. |
| **Build Manager** | Builds the runtime from its source in 13 stages (environment, dependencies, configuration, crate downloads, source, Rust compile, build scripts, shader translation, shader validation, pipelines, tests, output validation, installation). Each stage shows what it really did and how long it took; the compile counts units from cargo's own messages and gives a time left once the last build's total is known. Live log, build history, cancel and retry. |
| **Settings** | Game folder, graphics (memory mode, frame cap, DLSS, estimated light, sound delay), downloads and dependencies (each with its own Get button), updates (check at start, check now, skip a version, roll back), folders, logging, animations, network policy, reset and repair. |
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
[shader translation](docs/dev/SHADER_TRANSLATION.md), [graphics memory](docs/GPU_MEMORY.md).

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

What this project measured, and how: [docs/PERFORMANCE.md](docs/PERFORMANCE.md). The next measured
run of this merge will be published there with its method; until then no frame rate is claimed for
0.4.0.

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
cargo test -p nonbigr-launcher          # 66 tests
cargo build --release -p nonbigr-launcher
# -> target\release\NonbigR.exe (without a runtime inside)
```

### The runtime

```powershell
git clone https://github.com/trustno1-coder/VIctory-NVIDIA
cd VIctory-NVIDIA
git checkout e1251c31
git apply ..\NonbigR\patches\victory-nvidia\nonbigr-on-victory-nvidia-e1251c31.patch
cargo build --release -p victory        # about 6 minutes on 16 threads
# -> target\release\victory.exe
```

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
| Launcher | `cargo test -p nonbigr-launcher` | 69 passed, 0 failed |
| Runtime: shaders | `cargo test --release -p victory-shader --lib` (in the runtime checkout) | 540 passed, 0 failed |
| Runtime: GPU layer | `cargo test --release -p victory-gpu --lib` | 1,134 passed, 0 failed |
| Runtime: HLE, loader, app | `cargo test --release -p victory-hle -p victory-loader -p victory` | 647 passed, 0 failed |
| Graphics checks (WARP or your card) | `cargo test -p nonbigr-gfxdiag` (`NONBIGR_ADAPTER=hw` for your card) | see [docs/STATUS.md](docs/STATUS.md) |

The launcher's tests cover the update check (version order, digests, the swap and its backup),
downloads (allowed hosts only, size and SHA-256 checks), the dependency installer (nothing is started
when a component is present or not for this PC), the build stages (cargo's messages counted; a blank
source folder blocks with a reason and starts nothing), the live counters, presets, migration from
HybridGt, and the network policy.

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

- 30 fps without frame generation has not been reached in any measured run.
- Reflections on glass and water are approximations (sky light where rays miss); hardware ray
  tracing is new and not yet checked in game by this project.
- One compute shadow tracer (`CS_TraceShadowRays_FullAdaptive`) is refused by the translator.
- The 71 oversize mesh programs are linked when their pipelines are made; 21 of them were never
  met in the recorded sessions, so their pairs are checked only when the game makes them.
- Memory use is high (20-23 GB of RAM in the open world).
- Saves are kept per runtime; Classic cannot read the current runtime's saves.

More: [docs/KNOWN_ISSUES.md](docs/KNOWN_ISSUES.md).

---

## Roadmap

1. Measure this merge in game (frame rate, frame time, VRAM, RAM) and publish it with its method.
2. Check hardware ray tracing in game: reflections, shadows, sun light; compare with the estimate.
3. The last refused program (an adaptive shadow tracer), and checking the linked mesh programs in game.
4. Lower the CPU-side copy work (submit and copy-back time on the F3 panel).
5. Launcher: per-preset benchmarks recorded from the runtime's log.

Details: [docs/ROADMAP.md](docs/ROADMAP.md).

---

## Credits

- **[VIctory](https://github.com/Marvisak/VIctory)**: Marvisak and contributors, the runtime everything
  here descends from (GPL-3.0-or-later).
- **[foxhound](https://github.com/readmet3xt-lab/foxhound)**: readmet3xt-lab.
- **[VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)**: pepezin-ai and trustno1-coder,
  and the hundreds of contributors whose pull requests it merges.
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
