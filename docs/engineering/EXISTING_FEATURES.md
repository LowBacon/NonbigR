# Existing features

[Engineering index](README.md) · as of `a484699` (2026-12-07)

Every feature of the code in this repository, where it is, how it is tested, and its state.

States: **Verified** (implemented, tested, and seen working where that matters) · **Tested**
(implemented, unit-tested, not yet seen end to end) · **Partial** · **Broken** · **Outside V1**
(kept, not extended, see [INITIAL_AUDIT.md](INITIAL_AUDIT.md#scope-of-v1-work-in-this-repository)).

"Seen running" for the launcher means the 0.5.0 check on the test PC (2026-12-03), where every page
was opened. Nothing was started for this audit.

## Launcher (`crates/nonbigr-launcher`)

| Feature | Where | Tests | State | Notes |
|---|---|---|---|---|
| Seven pages: Home, Library, Performance, Builds, Diagnostics, Settings, About | `main.rs` `PAGES`, `pages/` | 2 | Verified | seen running in 0.5.0 |
| Settings, saved as JSON, old layouts migrated | `config.rs`, `store.rs` | 8 + 2 | Tested | until step 3 (2026-12-07) a file cut short was read as defaults and overwritten; now writes are atomic, failures are shown, and a file that does not parse is kept as `.broken` and reported |
| Moving an install from the old "HybridGt" name | `config.rs` `migrate_old_install` | yes | Tested | |
| Presets (Fast, Steady, Classic …) turned into runtime switches | `presets.rs` | 12 | Verified | in-game effect measured in [PERFORMANCE_OPTIMIZATION.md](../PERFORMANCE_OPTIMIZATION.md) |
| This PC: CPU, GPUs, RAM, Windows, free space | `system.rs` | 3 | Verified | registry and counters only; nothing runs on the GPU |
| Live CPU, GPU 3D engine, VRAM, RAM, and the runtime's own memory, once a second | `monitor.rs` | 3 | Verified | a counter Windows lacks is shown as unavailable, never as a number |
| What the runtime needs (Windows, D3D12, VC++ runtime, VRAM, game folder, disk) | `deps.rs` | 3 | Verified | |
| Finding the game, runtimes and folders on all fixed drives | `scan.rs` | 2 | Verified | bounded: depth 5, 400,000 folders, 45 s |
| "Get everything": 7 components, downloads checked by SHA-256 or Authenticode | `installer.rs`, `net.rs` | 5 + 3 | Tested | the NVIDIA/AMD/MFG files are fetched by the runtime's own commands |
| One-click setup, 8 steps that each report what they did | `setup.rs` | 3 | Tested | |
| Build Manager: 13 stages, progress from cargo's JSON messages, history | `builds.rs`, `pages/builds.rs` | 5 | Tested | a total is shown only when known (the last build's unit count) |
| Updates from GitHub Releases: size and SHA-256 checked, backup, roll back | `update.rs`, `pages/update.rs` | 6 | Tested | no update install is recorded on the test PC |
| The only network code: HTTPS to a fixed host list, resumable downloads | `net.rs`, `offline.rs` | 3 + 4 | Verified | the policy is held by tests |
| Processes and their logs; progress parsed from the log text | `jobs.rs` | 3 | Verified | |
| Diagnostics: newest log of each kind, errors grouped, cache sizes, report | `diagnostics.rs`, `pages/diagnostics.rs` | 2 + 1 | Tested | |
| Cache sizes (shaders, pipelines, logs, runtimes, downloads), measured on demand | `main.rs` `measure_caches` | — | Tested | no unit test of the walk itself beyond `system::folder_size` |
| Clearing the shader cache (two clicks) | `pages/settings.rs` | — | Partial | the only cache that can be cleared; no test |
| Library: game title and art read from the game's own folder, playtime | `library.rs` | 5 | Verified | |
| Progress board from `docs/progress.json` | `progress.rs` | 2 | Verified | |
| Themes, layouts, motion, backdrops | `theme.rs`, `style.rs` | 5 + 5 | Verified | |
| Embedded runtime: unpacked on first start, fingerprint stamp | `build.rs`, `main.rs` | — | Verified | in 0.5.0 |
| Recent activity (last 40) | `activity.rs` | — | Tested | atomic writes since step 3 |

## Other crates

| Feature | Where | Tests | State |
|---|---|---|---|
| D3D12 checks with read-back (indirect draws with GPU-made counts, BC uploads, …) on WARP | `nonbigr-gfxdiag` | 13 (`tests/checks.rs`) | Verified on WARP (2026-12-07) |
| BCn reference decoding | `nonbigr-texture/src/bc.rs` | 5 | Verified |
| BCPack unpacking adapters | `nonbigr-texture/src/bcpack.rs` | 9 | Outside V1 |

## Tooling

| Tool | What it does | State |
|---|---|---|
| `tools/make_status_images.py`, `tools/make_progress_map.py` | README board, badges, PROGRESS.md from `docs/progress.json` | Verified (2026-12-07) |
| `tools/play-bench.ps1`, `frame_report.py`, `bench_report.py`, `ab_report.py`, `profile_report.py`, `hitch_causes.py` | in-game benchmarks and their reports (no key presses; `bench.sh`, `sweep.sh`, `press.ps1` removed 2026-12-10) | Outside V1 (they run the game) |
| `tools/to_nonbigr.py` | the runtime's mechanical rename | Outside V1 |
| `.github/workflows/launcher.yml` | CI: check, test, release build of the launcher | Partial: see [BUILD_PIPELINE_AUDIT.md](BUILD_PIPELINE_AUDIT.md) |
