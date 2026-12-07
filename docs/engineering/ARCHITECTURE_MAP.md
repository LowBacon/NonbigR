# Architecture map

[Engineering index](README.md) · as of `a484699` (2026-12-07)

How the code in this repository is laid out and how its parts talk to each other, read from the
source. The runtime's own history (VIctory → foxhound → VIctory-NVIDIA → Darner) is in
[dev/ARCHITECTURE.md](../dev/ARCHITECTURE.md).

## The workspace

One Cargo workspace (`resolver = "3"`, edition 2024, Rust 1.88 or newer, GPL-3.0-or-later) with
three crates:

| Crate | Kind | Lines | Depends on | Responsibility |
|---|---|---:|---|---|
| `nonbigr-launcher` | binary `NonbigR.exe`, version 0.5.0 | ~9,550 | eframe/egui 0.29 (glow), serde, ureq (native TLS), sha2, image, windows-sys | sets up, builds, updates and starts the runtime; monitors the PC; shows progress and diagnostics |
| `nonbigr-gfxdiag` | library + binary | ~1,500 | `nonbigr-texture`, `windows` 0.62 | D3D12 checks: small self-made GPU workloads read back and compared, on WARP by default (`NONBIGR_ADAPTER=hw` for the first hardware adapter) |
| `nonbigr-texture` | library | ~550 | `victory-formats` (git) | BCn reference decoding (`bc.rs`); BCPack unpacking adapters (`bcpack.rs`) |

The runtime is **not** in this workspace. It is kept as patches on upstream trees
(`patches/victory-nvidia`: 44 commits on VIctory-NVIDIA `5fabb46e`; `patches/nonbigr-runtime`: 15
commits on Darner `8ac9e815`). It reaches the launcher in one of two ways: built into
`NonbigR.exe` at compile time (`NONBIGR_RUNTIME_EXE`, see `build.rs`), or found on disk.

## The launcher's modules

| Area | Modules | What they do |
|---|---|---|
| Entry and state | `main.rs` | the `App` (one struct holding the config, system info, monitor, jobs, page state); unpacks an embedded runtime; navigation over 7 pages |
| Interface | `pages/` (`mod.rs`: Home and Library; `diagnostics.rs`: Diagnostics and About; `builds.rs`, `performance.rs`, `settings.rs`, `update.rs`), `style.rs`, `theme.rs`, `mark.rs` | egui drawing; themes are palettes held in atomics (`style::LIVE`) so drawing code reads them without passing state |
| Settings | `config.rs`, `presets.rs` | `Config` (serde, `#[serde(default)]`, lenient readers for old values), stored as JSON; presets turn settings into runtime switches |
| This PC | `system.rs`, `monitor.rs`, `deps.rs`, `scan.rs` | registry and Windows counters (CPU, GPUs, RAM, Windows, disk); PDH counters once a second; what the runtime needs; a bounded drive scan for the game and runtimes |
| Work | `jobs.rs`, `setup.rs`, `builds.rs`, `installer.rs` | child processes and their logs; the 8-step setup; the 13-stage Build Manager; "Get everything" |
| Network | `net.rs`, `update.rs`, `offline.rs` | the only network code (HTTPS to a fixed host list, resumable `.part` downloads, SHA-256); GitHub Releases updates with backup and roll back; the network policy, held by tests |
| Records | `activity.rs`, `library.rs`, `progress.rs`, `diagnostics.rs`, `store.rs` | recent activity, games and playtime, the progress board (`docs/progress.json` compiled in), log summaries; `store::write_atomic` writes every launcher file (temporary file, flush, rename) |

## How the launcher talks to the runtime

There is no IPC channel. The interface is a process start and files:

```
Launcher                                    Runtime (child process)
--------                                    -----------------------
presets::play_command  -- argv: play, --set NONBIGR_X=v ... -->  reads switches, its home
jobs::start            -- env: kept folder variables ------>     writes logs to its home
jobs::tail + parse_live / parse_shaders / parse_pipelines  <-- reads the log text
deps::is_ours          -- reads marker strings in the .exe to recognise a runtime
```

- Switches go as `--set` arguments, because the runtime's `play` clears its own environment
  except a kept list (`presets::KEPT`).
- Progress (shaders, pipelines, frame rate) is parsed from the runtime's log text by plain
  functions with unit tests (`jobs.rs` tests).
- The launcher can stop a job (`Job::stop`) and sees its exit status. It cannot ask the runtime
  anything while it runs.

## Threads

| Thread | Started by | Lifetime |
|---|---|---|
| UI (eframe) | `main` | the process |
| Monitor | `monitor::start` | the process; stopped by `Drop for Monitor` |
| Cache measuring | `App::measure_caches` | one walk, result over an `mpsc` channel |
| Downloads, update check, scan, setup and build steps | their pages | one task each, results over channels |

In all there are 8 `spawn` sites. Child processes (runtime, cargo, tests) are separate processes,
not threads.

## Files on disk

| Path | Written by | Contents |
|---|---|---|
| `nonbigr-launcher.json` beside the exe, else `%LOCALAPPDATA%\NonbigR\` | `config.rs` | settings (`Config`) |
| `%LOCALAPPDATA%\NonbigR\activity.json` | `activity.rs` | last 40 events |
| `%LOCALAPPDATA%\NonbigR\playtime.json` | `library.rs` | playtime per game |
| `%LOCALAPPDATA%\NonbigR\builds.json` | `builds.rs` | build history (stages, times, units) |
| `%LOCALAPPDATA%\NonbigR\home\` | runtime | runtime settings, logs, NVIDIA/AMD files |
| `%LOCALAPPDATA%\NonbigR\updates\` | `update.rs` | downloaded launchers and `NonbigR-<version>-backup.exe` |
| the cache folder the player chose (`cache_dir`) | runtime | `shaders\`, `pipelines\` |
| the saves folder the player chose (`data_dir`) | runtime | the game's saves; the launcher never writes here |

More detail on each folder, and on what may delete what, is in [CACHE_AUDIT.md](CACHE_AUDIT.md).
