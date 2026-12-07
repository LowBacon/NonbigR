# V1 plan

[Engineering index](README.md) · written 2026-12-07 from the Phase 0 audit

The order follows the V1 brief: correctness defects first, then the measured bottlenecks, then
features. Each step ends with tests, a CHANGELOG line and a push. A step marked **blocked** waits
for something only the project owner can give.

**2026-12-07: V1 is one ZIP, without the graphical launcher** ([V1_ZIP_PLAN.md](V1_ZIP_PLAN.md)).
The launcher steps below were done for 0.5.0's launcher and stay in it; V1's own steps are the
ZIP plan's.

| # | Step | Why (evidence) | Done when |
|---|---|---|---|
| 1 ✅ | `rustfmt.toml` (width 140, `use_small_heuristics = "Max"`, the closest to the existing style: 296 changes instead of 609), format once in a commit of its own | `cargo fmt --check` fails in all 30 files | `cargo fmt --check` passes; tests unchanged |
| 2 ✅ | Clippy's 2 warnings fixed; CI runs `fmt --check` and `clippy -D warnings`, writes a SHA-256 beside the artifact; the egui font notices in THIRD_PARTY.md | [BUILD_PIPELINE_AUDIT.md](BUILD_PIPELINE_AUDIT.md), [DEPENDENCY_AUDIT.md](DEPENDENCY_AUDIT.md) | clippy clean; CI file updated |
| 3 ✅ | **Atomic writes for every launcher file** (temporary file, flush, rename, error returned); a settings file that does not parse is kept as `.broken` and reported, never overwritten | torn settings are lost without a message ([CACHE_AUDIT.md](CACHE_AUDIT.md) problem 1) | regression tests: a torn file is kept and reported; a write never leaves a partial file |
| 4 ✅ | Storage: the 20 newest logs of each job kind kept; the updates folder kept to 2 backups, 1 replaced launcher, 1 download; the cache and logs folders checked for writing (a missing one is judged by its nearest existing parent, not made) among Home's checks, beside the free-space check that was there; Settings deletes old logs (two clicks) and downloaded updates (backups kept) | CACHE_AUDIT problems 2-4 | unit tests on temp folders; the tests no longer make folders in the player's `%LOCALAPPDATA%\NonbigR` |
| 5 ✖ | ~~PNG decoding through `png` instead of `image`~~ **dropped** | eframe 0.29.1 itself depends on `image` 0.25 with `png` on every non-web target (its Cargo.toml), so `image`, `moxcms` and `pxfm` stay in the build whatever the launcher uses: no compile time to gain | — |
| 6 | `victory-formats` out of the default build (an optional feature of `nonbigr-texture`) so CI can test `nonbigr-gfxdiag` and `bc.rs` | CI drops two crates today | CI runs the gfxdiag WARP checks |
| 7 | Hardware: physical cores and D3D12 feature level per adapter (through gfxdiag), shown on the Diagnostics page | [HARDWARE_COMPATIBILITY.md](HARDWARE_COMPATIBILITY.md) gaps | tests on parsing; values on the page |
| 8 | Documentation: one source per fact; the many status pages folded into README + STATUS + PROGRESS, with the others pointing there | 30 overlapping documents | no contradicting status tables |
| 9 | Launcher screenshots and a check that every control works | the brief asks for real screenshots | **blocked**: the launcher may not be started until the owner says so |
| 9b ✅ | **Runtime on current Darner**: NonbigR's 12 commits moved from `e6245bf5` onto Darner `main` (689 commits later, with larp's submission ports and a measured +16 % at DLSS Performance, [EXTERNAL_RESEARCH.md](EXTERNAL_RESEARCH.md)); built and unit-tested | the bench names CPU submission work as the limit; Darner measured gains on exactly that | done 2026-12-07: 15 commits on `8ac9e815`; 3,608 tests pass, 0 fail; patch refreshed and checked against the branch's tree |
| 10 | Performance and frame pacing in game, memory-refresh work in the runtime | the runtime is outside V1's scope; in-game runs need the game | **blocked**: the game may not be started until the owner says so |

## Not planned, and why

- **A new build orchestrator or build cache.** Cargo's fingerprints already rebuild only what
  changed (0 s with no change, 6 s for one file). Its cache keys already cover sources, flags,
  toolchain and features.
- **A unified cache manager or content-addressed store.** The large caches are the runtime's, in
  the runtime's format. The launcher's own data is a few JSON files, so step 3 is the fix that
  matters.
- **New crates per responsibility.** Three crates, with responsibilities already split by module
  (see [ARCHITECTURE_MAP.md](ARCHITECTURE_MAP.md)). Splitting further adds build units and nothing
  measured.
- **Custom allocators, lock-free queues, CPU affinity.** No measurement points at them.

## Release status

**NOT READY FOR RELEASE** as V1: gates G (every control seen working) and I (clean install and
start test) need the launcher started, and F (in-game frame pacing) needs the game started. Both
wait for the owner's go. The current public release stays 0.5.0.
