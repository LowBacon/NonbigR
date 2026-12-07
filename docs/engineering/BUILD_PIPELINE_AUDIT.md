# Build pipeline audit

[Engineering index](README.md) · measured 2026-12-07 on the test PC (rustc 1.100.0)

## Building this workspace

| Build | Time | Notes |
|---|---:|---|
| `cargo build --release -p nonbigr-launcher`, empty target folder | 34 s | 126 crates; dependencies already in cargo's download cache |
| the same, nothing changed | 0 s | cargo's fingerprints: nothing rebuilt |
| the same, one launcher source file touched | 6 s | only the launcher crate rebuilt |
| `cargo clippy --workspace --all-targets` | 9 s | |
| `cargo test --workspace` | 10 s | 108 tests |

The launcher builds quickly. Cargo already does what the V1 brief asks of a build cache here:
content and flag fingerprints, the toolchain in its keys, and incremental reuse. A second build
system on top of it would cost upkeep and save nothing measurable. Clean builds matter on CI, where
every run starts empty. The slowest units in the clean build's timing report (each crate's own
compile time; they run in parallel, 34 s wall clock in all):

| Crate | Time | Why it is built |
|---|---:|---|
| egui 0.29.1 | 13.0 s | the interface |
| windows-sys 0.61.2 | 12.0 s | the launcher's Windows calls |
| pxfm 0.1.30 | 10.8 s | colour-management maths, pulled in by `image` |
| image 0.25.10 | 9.7 s | decoding the game's PNG art and the backdrops |
| ttf-parser 0.25.1 | 9.2 s | egui's fonts |
| moxcms 0.8.1 | 9.1 s | ICC colour management, pulled in by `image` |
| zerocopy 0.8.66 | 6.2 s | dependencies' byte casts |
| nonbigr-launcher 0.5.0 | 6.0 s | this crate |

The launcher decodes only PNG files, but `image` 0.25 brings `moxcms` and `pxfm` (about 20 s of
compile time between them). Decoding through the `png` crate directly would drop both. That is
step 5 of the plan, to be measured again after the change.

`build.rs` does two offline things. It compiles the icon and version resource with the Windows
SDK's `rc.exe`, and goes on with a warning if `rc.exe` is missing. It also embeds a runtime when
`NONBIGR_RUNTIME_EXE` names one, re-running when that file or variable changes. Its inputs are
declared with `rerun-if-changed` / `rerun-if-env-changed`.

## The runtime's build (Build Manager)

The runtime is built by the launcher's Build Manager (`builds.rs`) from a source folder the player
chooses. It has 13 stages, each reporting what it did: environment, dependencies, configuration,
crate download, source, Rust compile, native compile, shader translation, shader validation,
pipelines, tests, output check, finalize. Progress is counted from cargo's JSON messages. A total
is shown only when the previous build's unit count is known, and a time left only after a tenth of
the work. The runtime's own build times are not measured in this audit, because its source is not
part of this workspace.

## Continuous integration

`.github/workflows/launcher.yml` (Windows, Rust 1.88):

| Step | Present |
|---|---|
| `cargo check -p nonbigr-launcher --all-targets` | yes |
| check with an embedded stand-in runtime | yes |
| `cargo test -p nonbigr-launcher` | yes |
| release build, artifact upload | yes |
| `cargo fmt --check` | **no** (it would fail today: 609 differences) |
| `cargo clippy` | **no** (installed, never run) |
| `nonbigr-gfxdiag`, `nonbigr-texture` | **no**: dropped, since `victory-formats` cannot be fetched (HTTP 451) |
| checksums of the artifact | **no** |
| triggers | only on changes under `crates/nonbigr-launcher/**` and the workflow |

## Problems, and what the plan does about them

1. No formatting standard: add `rustfmt.toml`, format once, check in CI ([REDESIGN_PLAN.md](REDESIGN_PLAN.md) step 1).
2. Clippy not run in CI, 2 warnings: fix them, then run clippy with `-D warnings` (step 2).
3. No checksum beside the CI artifact: add `NonbigR.exe.sha256` (step 2).
4. `nonbigr-texture` and `nonbigr-gfxdiag` are untested in CI. They need `victory-formats`, which
   GitHub no longer serves. Vendoring the one module used, or making it an optional feature, is
   step 6. It needs a licence check first (GPL-3.0-or-later, compatible).
