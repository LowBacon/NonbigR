# Development

[← README](../../README.md) · [Architecture](ARCHITECTURE.md) · [Shader translation](SHADER_TRANSLATION.md) · [Contributing](../../CONTRIBUTING.md)

NonbigR lives in two places:

| Repository | What you build there |
|---|---|
| **NonbigR** (this repository) | The launcher, `NonbigR.exe`; the diagnostic harness `nonbigr-gfxdiag`; the texture crate `nonbigr-texture`; the runtime patches |
| **VIctory-NVIDIA** at `5fabb46e` plus `patches/victory-nvidia` | The runtime, `victory.exe` (inside 0.5.0) |
| **Darner** at `8ac9e815` plus `patches/nonbigr-runtime` | NonbigR's own runtime, `nonbigr-runtime.exe` (the next one, not in a release yet) |

## Toolchain

| Tool | Version | Used for |
|---|---|---|
| Rust | 1.88 or later, MSVC toolchain, edition 2024 | Everything |
| Windows SDK 10.0.x | Any recent release | `rc.exe` (the launcher's icon and version details), `dxil.dll` (offline shader validation), `dxc.exe` (the harness's GPU checks and disassembly) |
| Git | Any | Applying the runtime patch |

All builds work offline once the dependencies are in Cargo's cache. Add `--offline` to any command
below to make sure nothing is fetched.

## Building the launcher

```powershell
cargo build --release -p nonbigr-launcher
```

The result is `target\release\NonbigR.exe`. `build.rs` draws the icon from `src/mark.rs`. It writes a
VERSIONINFO resource (product NonbigR, the crate version, GPL-3.0-or-later) and compiles both with the
Windows SDK's newest x64 `rc.exe`. Set `NONBIGR_RC` to use another `rc.exe`. Without the SDK the build
still succeeds, with a warning and no icon.

To put the runtime inside the launcher, as releases do, set `NONBIGR_RUNTIME_EXE` to a built
`victory.exe` before building. The launcher then unpacks the runtime on first start.

## Building the runtime

```powershell
# VIctory-NVIDIA answers HTTP 451 since 2026-12-01: use an existing clone that has 5fabb46e
cd VIctory-NVIDIA
git checkout 5fabb46e
git switch -c nonbigr
git apply ..\NonbigR\patches\victory-nvidia\nonbigr-on-victory-nvidia-5fabb46e.patch
cargo build --release -p victory
```

The patch holds 44 commits over 48 files, listed in
[`COMMITS-5fabb46e.txt`](../../patches/victory-nvidia/COMMITS-5fabb46e.txt); the patch's
[README](../../patches/victory-nvidia/README.md) says how each was checked. Earlier bases' patches
are in the repository's history. Release 0.5.0's runtime was built from these 44 commits with thin
LTO (`CARGO_PROFILE_RELEASE_LTO=thin`): the workspace's fat LTO has crashed rustc on this tree.

### NonbigR's own runtime (on Darner, the next one)

```powershell
git clone https://github.com/tyr0nsur/Darner
cd Darner
git checkout 8ac9e815
git switch -c nonbigr
git apply ..\NonbigR\patches\nonbigr-runtime\nonbigr-runtime-on-darner-8ac9e815.patch
cargo build --release --locked -p nonbigr-runtime
```

Crates `nonbigr-*`, program `nonbigr-runtime.exe`, switches `NONBIGR_*`; `VICTORY_X` and
`DARNER_X` are read as `NONBIGR_X`, so the launcher's presets work unchanged. Its tests:
`cargo test --release -p nonbigr-gpu --lib` (and `nonbigr-shader --lib`, `nonbigr-hle --lib`,
`nonbigr-runtime`, `nonbigr-loader`, `nonbigr-core`). What each commit does and what was left
out: [patches/nonbigr-runtime/README.md](../../patches/nonbigr-runtime/README.md). Update the
patch with `git diff -M --binary 8ac9e815 HEAD > ..\NonbigR\patches\nonbigr-runtime\nonbigr-runtime-on-darner-8ac9e815.patch`.
A new Darner base: rename it with `python tools/to_nonbigr.py` in a Darner checkout, then bring
the commits over.

The result on VIctory-NVIDIA is `target\release\victory.exe` (`nonbigr-runtime.exe` on NonbigR's
own, with the same commands). Its commands, as the launcher uses them:

| Command | What it does |
|---|---|
| `victory shaders <game folder> --jobs N` | Translates every shader into the cache ahead of time |
| `victory warm` | Makes the pipelines a previous session recorded (`cache\pipelines\known-pipelines.bin`) |
| `victory run <game folder>\<executable> [--console series-x\|series-s] --execute` | Runs the game without the F1 menu or F3 panel. The launcher uses `run` only for the *Classic* preset, which uses the earlier runtime (see below) |
| `victory play [<executable>] [--dlss off\|dlaa\|quality\|balanced\|performance] [--framegen 2-6] [--fps N] [--series-s] [--set NAME=VALUE]` | Runs the game with the F1 settings menu and F3 stats panel; the F1 settings are saved in `victory-settings.txt` in the home folder: `VICTORY_HOME` if set (the launcher sets `%LOCALAPPDATA%\NonbigR\home`), else `%LOCALAPPDATA%\victory`. Non-Classic presets start this way |
| `victory get-dlss` | Fetches NVIDIA's DLSS and frame generation files from NVIDIA's GitHub (about 70 MB) |
| `victory get-fsr` | Fetches AMD's FSR 3 frame generation files from AMD's GitHub (about 30 MB) |
| `victory get-mfg` | Fetches MFG Unlocker, someone else's MIT mod ([github.com/dashdogy/MFG-Unlocker](https://github.com/dashdogy/MFG-Unlocker), about 5 MB), for DLSS frame generation on RTX 20 and 30 cards. F1's MFG UNLOCKER option, which loads it, is off by default |

`get-fsr`, `get-mfg` and `get-d3d12` check each download against a SHA-256. `get-dlss` checks only
each file's size against NVIDIA's archive. The launcher runs them only when its Settings buttons are
pressed. The launcher's own network code is `net.rs` alone (see the rules below). `play` can still fetch by itself. It runs
`victory get-d3d12` (Microsoft's newer Direct3D 12 runtime from nuget.org, for Windows 10) where
Windows' own is too old, without asking when it has no console, as when the launcher starts it. It also
fetches MFG Unlocker when F1's MFG UNLOCKER is on.

The runtime reads its folders and switches from environment variables (`VICTORY_GAME_DIR`,
`VICTORY_CACHE_DIR`, `VICTORY_DATA_DIR`, `VICTORY_HOME`, and the preset's switches in
[`presets.rs`](../../crates/nonbigr-launcher/src/presets.rs)). F1-owned settings go to `play` as its options,
not as `--set`.

The *Classic* runtime is built from fxceless's victory-gta6, as described in
[docs/user/BUILD.md](../user/BUILD.md).

## Tests

**In this repository:**

```powershell
cargo test --release -p nonbigr-launcher
```

The launcher's 80 unit tests (2026-12-03) cover settings and their migration, themes and the
appearance options, presets and their switches, setup progress, the update check (version order,
digests, the swap and its backup), downloads (allowed hosts, sizes and SHA-256), the output parsers,
reading this PC, PNG decoding and playtime. Two tests fail the build if a network crate other than
HTTPS through Windows' TLS appears, or if network code appears outside `net.rs`.

```powershell
cargo test --workspace
```

This adds `nonbigr-gfxdiag` and `nonbigr-texture`. The GPU checks run on WARP, the software adapter, by
default, so a broken check can't reset a real GPU driver. `NONBIGR_ADAPTER=hw` runs them on the first
hardware GPU, and `NONBIGR_D3D12_DEBUG=1` turns on the D3D12 debug layer. Without DXC, GPU checks print
`SKIPPED`. A skip doesn't count as tested.

**In the runtime checkout:**

```powershell
cargo test --release -p victory-gpu --lib -- --test-threads=4
cargo test --release -p victory-hle --lib
cargo test --release -p victory-shader --lib
cargo test --release -p victory-loader
cargo test --release -p victory
```

Run the crates one at a time: a whole-workspace run needs a lot of memory. The 44-commit build's
results (2026-12-03) are in the README's [Testing](../../README.md#testing) table. Tests that need a
title or a long run are ignored by design. Some GPU tests use the first hardware GPU as well as WARP,
so close games first. If the workspace's fat LTO crashes rustc, set `CARGO_PROFILE_RELEASE_LTO=false`
for tests.

Some `victory-gpu` write-watch tests (such as `a_late_fault_leaves_the_guard_taken_since`) can fail
when tests run in parallel, because they share the write-watch state; they pass run alone. For the
offline shader check against `dxil.dll`, see
[SHADER_TRANSLATION.md](SHADER_TRANSLATION.md#checking-it-yourself).

## Rules the code keeps

- **No game data in the repository, ever.** Not shaders, dumps, textures, logs with game paths, or
  screenshots of the game's art. The runtime's `victory-core` policy refuses to write game-derived
  output inside the source tree, and the offline shader test writes nothing.
- **The game folder is read only.** Nothing writes, renames or links into it.
- **Network only where asked.** The launcher's one network file, `net.rs`, makes HTTPS GETs to a
  fixed list of hosts: the update check (one request to api.github.com, a switch in Settings) and the
  downloads the player presses a button for. `offline.rs`'s tests enforce that. The runtime keeps the
  game to loopback. Only the runtime's `get-*` commands download, and `play`'s own fetch of the
  Direct3D 12 runtime and MFG Unlocker (see above).
- **Measure before claiming.** A change that is meant to be faster comes with a before-and-after run on
  the same route. A rendering fix counts as done only once it has been seen in the game (see
  [STATUS.md](../STATUS.md)).
- **Credit.** Code from another fork keeps its author (cherry-pick with `-x`) and is listed in
  [THIRD_PARTY.md](../../THIRD_PARTY.md). GPL-2.0-only code (XCL) is never copied.
- **Style.** `cargo fmt` with the repository's settings. `cargo clippy` clean on new code. Comments say
  why, in plain words. Switches that change behaviour are named `VICTORY_*` (runtime) and documented
  where they are read.

## Updating the runtime patch

After committing on the `nonbigr` branch of the runtime checkout:

```powershell
git diff 5fabb46e HEAD > ..\NonbigR\patches\victory-nvidia\nonbigr-on-victory-nvidia-5fabb46e.patch
git log --oneline 5fabb46e..HEAD > ..\NonbigR\patches\victory-nvidia\COMMITS-5fabb46e.txt
```

Use `git diff`, not `git format-patch`, so the patch carries no author lines. Earlier bases' patches
are in the repository's history.
