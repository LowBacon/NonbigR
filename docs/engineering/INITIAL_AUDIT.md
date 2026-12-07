# Initial audit (V1, Phase 0)

[Engineering index](README.md) · 2026-12-07 · commit `a484699` on `main`

What the repository is and how it stands before any V1 change, from the checkout and from
commands run on the test PC. Nothing here is estimated. Where a figure comes from an earlier
document, that document is named.

## Scope of V1 work in this repository

The V1 brief limits its own scope. It allows general-purpose launcher, build, storage, cache,
configuration, diagnostics, D3D12 and documentation work. It excludes title-specific mechanisms for
loading protected console software on Windows. In this repository that splits the work as follows:

| In scope for V1 changes | Outside V1 changes (documented, not extended) |
|---|---|
| `crates/nonbigr-launcher` (the launcher: UI, settings, Build Manager, downloads, updates, monitoring, diagnostics) | The runtime that loads the game: kept as patches (`patches/victory-nvidia`, `patches/nonbigr-runtime`) on upstream projects, not built in this workspace |
| `crates/nonbigr-gfxdiag` (D3D12 checks on WARP or the first hardware adapter, self-made workloads) | `crates/nonbigr-texture/src/bcpack.rs` (unpacking a console texture format) |
| `crates/nonbigr-texture/src/bc.rs` (public BCn reference decoding) | |
| Build scripts, CI, tools, docs | |

The project owner's standing rules also apply. Cargo builds and tests may run. The game and the
launcher are not started without the owner's go, which rules out screenshots of the running
launcher and in-game measurements in this phase.

## Environment

| | |
|---|---|
| Toolchain | rustc 1.100.0 (2026-11-09), cargo 1.100.0. The workspace asks for 1.88 or newer (`rust-version`), and CI pins 1.88 |
| OS | Windows 11 Pro (build 26300) |
| Test PC (from [PERFORMANCE_BASELINE.md](../PERFORMANCE_BASELINE.md)) | AMD Ryzen 7 5800X3D, NVIDIA RTX 4070 Ti (12 GB) |

## Baseline commands (2026-12-07)

| Command | Result | Time |
|---|---|---|
| `cargo fmt --all -- --check` | **fails**: 609 differences in all 30 source files. The repository has no `rustfmt.toml`, and the code is written wider than rustfmt's default of 100 columns (lines up to 303 characters) | 1 s |
| `cargo clippy --workspace --all-targets` | passes with **2 warnings**: `builds.rs:355` (a function with 8 arguments, the limit is 7) and `progress.rs:56` (a manual `is_multiple_of`) | 9 s (checked) |
| `cargo test --workspace` | **108 passed, 0 failed, 0 ignored**: launcher 81, gfxdiag 13 (D3D12 on WARP), texture 14 | 10 s |
| `cargo build --release -p nonbigr-launcher`, empty target folder | ok, 126 crates compiled | **34 s** |
| the same, nothing changed | ok, nothing rebuilt | 0 s |
| the same, one launcher source file touched | ok, the launcher crate rebuilt | 6 s |
| Output | `NonbigR.exe`, 7,245,312 bytes, without an embedded runtime | |

The clean build's per-crate timing report (`cargo build --timings`) was kept on the test PC. It is
not committed, because it is a generated HTML file of the build machine.

## Findings, most important first

1. **The public README had unresolved merge-conflict lines** from a commit on 2026-12-04. Fixed in
   `a484699` before this audit: the board is generated again from `docs/progress.json`.
2. **Formatting is not enforced.** `cargo fmt --check` fails everywhere and CI does not run it.
   [REDESIGN_PLAN.md](REDESIGN_PLAN.md) step 1 makes it pass and has CI check it.
3. **CI checks only the launcher, and only partly.** It runs `cargo check`, `cargo test` and a
   release build. Clippy is installed but never run. `nonbigr-gfxdiag` and `nonbigr-texture` are
   dropped because `victory-formats` (a git dependency on Marvisak/VIctory) cannot be fetched from
   GitHub (HTTP 451). `nonbigr-texture` depends on it directly and `nonbigr-gfxdiag` through
   `nonbigr-texture`. On the test PC they build from cargo's local git copy. See
   [BUILD_PIPELINE_AUDIT.md](BUILD_PIPELINE_AUDIT.md).
4. **One `unsafe` block lacks a safety comment** (`monitor.rs`: 11 `unsafe`, 10 comments). The
   workspace denies `unsafe_op_in_unsafe_fn`.
5. **Documentation overlaps.** `docs/` has 30 top-level documents, with status spread over
   STATUS, MASTER_STATUS, MISSION_REPORT, ENGINEERING_STATUS, PROGRESS, KNOWN_ISSUES and
   KNOWN_FAILURES. [REDESIGN_PLAN.md](REDESIGN_PLAN.md) proposes one source per fact.
6. **The cache view covers only some caches.** The launcher measures five folders and can clear
   only the shader cache. See [CACHE_AUDIT.md](CACHE_AUDIT.md).
7. **Three `windows-sys` versions** (0.52, 0.59, 0.61) are compiled, all pulled in by
   dependencies. See [DEPENDENCY_AUDIT.md](DEPENDENCY_AUDIT.md).
8. **No TODO, FIXME, `todo!` or `unimplemented!`** anywhere in the workspace.

## The documents of this audit

| Document | What it holds |
|---|---|
| [ARCHITECTURE_MAP.md](ARCHITECTURE_MAP.md) | crates, modules, threads, files on disk, how the launcher talks to the runtime |
| [EXISTING_FEATURES.md](EXISTING_FEATURES.md) | every feature with its place in the code, its tests and its state |
| [BUILD_PIPELINE_AUDIT.md](BUILD_PIPELINE_AUDIT.md) | local builds, CI, the Build Manager's 13 stages |
| [CACHE_AUDIT.md](CACHE_AUDIT.md) | every cache and data folder, its owner, its integrity rules |
| [DEPENDENCY_AUDIT.md](DEPENDENCY_AUDIT.md) | direct dependencies, licences, network use |
| [HARDWARE_COMPATIBILITY.md](HARDWARE_COMPATIBILITY.md) | what is detected and what has been tested |
| [REDESIGN_PLAN.md](REDESIGN_PLAN.md) | the ordered work, with what blocks each step |
| [../PERFORMANCE_BASELINE.md](../PERFORMANCE_BASELINE.md) | in-game performance baseline (existing; not duplicated here) |
| [../KNOWN_ISSUES.md](../KNOWN_ISSUES.md) | known issues (existing; not duplicated here) |

Memory baseline: the launcher used 92 MB at start and 113 MB after every page had been opened, on
0.5.0 (2026-12-03, `docs/progress.json`). The runtime's memory is in
[GPU_MEMORY.md](../GPU_MEMORY.md).
