# NonbigR's own runtime

NonbigR's runtime is **Darner** (TrustNo1, GPL-3.0-or-later, VIctory-NVIDIA under a new name since
2026-12-02, by the same author) with NonbigR's commits on top, renamed: crates `nonbigr-*`, program
`nonbigr-runtime.exe` (the launcher installs it as `NonbigR-Runtime.exe`), switches `NONBIGR_*`.

| Patch | Base | Commits | Status |
|---|---|---|---|
| `nonbigr-runtime-on-darner-8ac9e815.patch` | Darner `8ac9e815` (2026-12-06, `main` of its GitHub mirror `tyr0nsur/Darner`) | [`COMMITS-8ac9e815.txt`](COMMITS-8ac9e815.txt): 15 | the next runtime: built, clippy- and unit-tested (see Checked), **not yet run in the game**, not in a release |
| [`../victory-nvidia/`](../victory-nvidia/) | VIctory-NVIDIA `5fabb46e` | 44 | the runtime inside NonbigR 0.5.0 |

The patch is `git diff -M --binary 8ac9e815 <last commit>` (renames kept as renames, no author
lines). Applied to a clean `8ac9e815` it gives the branch's tree exactly (checked 2026-12-07, tree `fd0968ee`).
The earlier patch on `e6245bf5` (12 commits, 2026-12-03) is in this repository's history.

## Why the new base

Darner `main` was 689 commits past `e6245bf5` on 2026-12-07 (and none since, the same day). Among
them ([docs/engineering/EXTERNAL_RESEARCH.md](../../docs/engineering/EXTERNAL_RESEARCH.md)):

- larp's submission ports, each behind its own switch and off by default: `HEAP_FEED`,
  `RECORD_THREADS`, `COMPUTE_QUEUE`, `SHARED_ALLOCATORS`, `LIST_REUSE`, `TEXHEAP`, `TABLEFILL` and
  others (Darner's `docs/larp-port.md`); `PIPELINE_RELEASE` on.
- `GPU_RO_SKIP`, **on by default**: uploads skipped for ranges the GPU only reads. Darner measured
  20.80 → 24.15 fps median (+16.1 %) at DLSS Performance on its PC.
- Player text in locale files (English and Chinese), and a preload that can resume where it
  stopped (`PRELOAD_RESUME`).

Those figures are Darner's, on its PC. NonbigR has not measured this runtime in the game; the
order of those runs is in [MEASUREMENT_PLAN.md](../../docs/engineering/MEASUREMENT_PLAN.md).

## The commits

One subject each, in order:

1. **audio**: `AUDIO_DELAY_MS` holds the game's sound back to meet late frames (off by default).
2. **fidelityfx**: the game's FSR calls answered by AMD's PC upscaler, only with AMD's files given
   (`FFX_DIR`).
3. **shader**: the last of the game's 25,694 shader programs translates and passes Microsoft's
   validator; switches that change no translation leave the cache key alone.
4. **gpu**: in-place copies move their destination back to COMMON (`PLACE_SETTLE`, on; 68,451
   D3D12 state errors in one run before).
5. **residency, port**: Arbor-mix's `FORCE_PRESSURE` and `PORT_L0` (off by default).
6. **shadow**: a benchmark of how submissions wake their helper threads.
7. **safety**: the folder of earlier runtimes (`%LOCALAPPDATA%\victory`, the player's saves) is
   never moved or linked; Darner's update check off.
8. **play**: preload once per set of translator switches (ray tracing switched on no longer builds
   pipelines mid-game); a restart keeps the start's folders. On the new base the preload key is
   Darner's translator id plus the switch values, since Darner removed the fingerprint function
   the first version used; Darner's resumable preload is kept and every mark is written.
9. **name**: NonbigR in what players see (now in `locales/en.json` and `zh-CN.json`, where Darner
   moved its text); the F1 menu's last line keeps the credit:
   `GITHUB.COM/LOWBACON/NONBIGR - BUILT ON DARNER` (the line the launcher looks for).
10. **rename** (mechanical, by [`tools/to_nonbigr.py`](../../tools/to_nonbigr.py)); `reference/`
    (larp's sources, kept by Darner for comparison) is left as its authors wrote it.
11. **runtime**: its home is `%LOCALAPPDATA%\NonbigR\home` (the launcher's; `%LOCALAPPDATA%\nonbigr`
    would be the launcher's own folder to Windows), also for Darner's newer language and log-zip
    code; `VICTORY_` and `DARNER_` switches and settings files are read as `NONBIGR_`; the update
    check removed (on this base it asked GitHub for Darner's releases); a README of its own.
12. **rename fixes**: four spots where Darner's name had a length or a place (the device id's
    6-byte tag, the validator tool's folder switch, a test's folder path, the DirectStorage
    cache's 16-byte header tag).
13. **clippy**: NonbigR's own modules (`ffx`, `audio_delay`, a test) pass clippy on Darner's
    toolchain (Rust 1.98.1).
14. **tests**: three tests follow the rename (two expected the old home folder; one checked
    names without case with `DARNER.exe`, which the rename turned into a different name).
15. **play**: a game not named, and neither beside the program nor in the current folder, is
    looked for in the configuration's `game_dir` (how V1's ZIP finds it,
    [V1_ZIP_PLAN.md](../../docs/engineering/V1_ZIP_PLAN.md)); a broken configuration is then an
    error, not "no game".

Left out, as on the first base, because Darner has its own: the BC3-to-BC7 copy fix, the
depth-state fix, the ray tracing index-buffer cap, the pipeline library trim; and the ports of
open VIctory-NVIDIA pull requests and the scoped flush, which wait to be measured against
Darner's rewritten write-watch code.

## Checked

**Tests** (`cargo test --release --workspace --locked`, test PC, 2026-12-07): 3,608 passed, 0
failed, 128 ignored (as marked in the source): shader 573, GPU 1,869, HLE 543, runtime 208,
loader 98, formats 94, game 68, core 51, PE 39, pipeline 16, xtask 11 and the smaller suites.
The first run found three failures, all from the rename (commit 14), plus Darner's own policy
test failing on D3D12 Memory Allocator's C++ files (also commit 14). The two shader tests that
failed on `e6245bf5` pass on this base. Nothing was run in the game.

**Clippy** (`cargo clippy --workspace --all-targets --locked`): 26 warnings, 25 of them in lines
Darner wrote (by `git blame`; eight lints: `needless_borrow`, `function_casts_as_integer`,
`collapsible_if`, `items_after_test_module`, `too_many_arguments`, `private_interfaces`,
`unnecessary_fold`, `manual_is_multiple_of`). The one in NonbigR's lines is fixed in commit 13; commits 14 and 15 add none.
With those eight allowed, `-D warnings` passes. Darner's own tree does not pass `-D warnings` on
its toolchain either, so the gate in its AGENTS.md is not met upstream.

**Before building**, Darner's new build scripts, dependencies and network code were read: every
dependency is from crates.io (new since `e6245bf5`: `iced-x86`, `itoa`, `serde_json`, `zmij`); the
build scripts read only files of the tree (locales, D3D12 Memory Allocator through `cc`, the
translator's switch list); `reference/larp` is not a workspace member. With the update check
removed, the runtime makes no network request of its own; `get-dlss`, `get-fsr`, `get-mfg` and
`get-d3d12` fetch only when asked.

## How to apply

```
git clone https://github.com/tyr0nsur/Darner
cd Darner
git checkout 8ac9e815
git apply path/to/nonbigr-runtime-on-darner-8ac9e815.patch
cargo build --release --locked -p nonbigr-runtime
```

The program is `target\release\nonbigr-runtime.exe`. Point the launcher's Settings > Runtime
source at the folder to build it from the Build Manager.
