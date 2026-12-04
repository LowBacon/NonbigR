# NonbigR's own runtime

NonbigR's runtime is **Darner** (TrustNo1, GPL-3.0-or-later, VIctory-NVIDIA under a new name since
2026-12-02, by the same author) with NonbigR's commits on top, renamed: crates `nonbigr-*`, program
`nonbigr-runtime.exe` (the launcher installs it as `NonbigR-Runtime.exe`), switches `NONBIGR_*`.

| Patch | Base | Commits | Status |
|---|---|---|---|
| `nonbigr-runtime-on-darner-e6245bf5.patch` | Darner `e6245bf5` (2026-12-02, `main`) | [`COMMITS-e6245bf5.txt`](COMMITS-e6245bf5.txt): 12 | the next runtime: built, unit-tested in part (see Checked), **not yet run in the game**, not in a release |
| [`../victory-nvidia/`](../victory-nvidia/) | VIctory-NVIDIA `5fabb46e` | 44 | the runtime inside NonbigR 0.5.0 |

The patch is `git diff -M e6245bf5 <last commit>` (renames kept as renames, no author lines).
Applied to a clean `e6245bf5` it gives the branch's tree exactly (checked 2026-12-03).

## Why Darner

VIctory-NVIDIA's GitHub repository answers HTTP 451 since 2026-12-01, and its work goes on as
Darner: about 64,000 changed lines between NonbigR 0.5.0's base `5fabb46e` and Darner's first
commit, and 352 commits after that. Darner's own measurements (its maintainer's RTX 5070, native
1440p DLAA, city flights): **16.3-16.7 fps against 14.1** before its write-watch and heap
changes, and 2.7-2.9 GB less committed memory from page buffers mode 3. Those are its figures on
its PC; NonbigR has not measured it on the test PC yet. No 19.4 fps figure is in Darner's
repository.

## The commits

One subject each, in order:

1. **audio**: `AUDIO_DELAY_MS` holds the game's sound back to meet late frames (off by default).
2. **fidelityfx**: the game's FSR calls answered by AMD's PC upscaler, only with AMD's files given
   (`FFX_DIR`).
3. **shader**: the last of the game's 25,694 shader programs translates and passes Microsoft's
   validator; switches that change no translation leave the cache key alone; the build script's
   folder read when it runs.
4. **gpu**: in-place copies move their destination back to COMMON (`PLACE_SETTLE`, on; 68,451
   D3D12 state errors in one run before); the views' thread count from VIctory-NVIDIA #4875.
5. **residency, port**: Arbor-mix's `FORCE_PRESSURE` and `PORT_L0` (off by default).
6. **shadow**: a benchmark of how submissions wake their helper threads.
7. **safety**: Darner moves `%LOCALAPPDATA%\victory` (the player's earlier saves) on its first
   start; NonbigR never does. Darner's update check off.
8. **play**: preload once per set of translator switches (ray tracing switched on no longer
   builds pipelines mid-game); a restart keeps the start's folders.
9. **name**: NonbigR in what players see; the F1 menu's last line keeps the credit:
   `GITHUB.COM/LOWBACON/NONBIGR - BUILT ON DARNER` (the line the launcher looks for).
10. **rename** (mechanical, by [`tools/to_nonbigr.py`](../../tools/to_nonbigr.py)).
11. **runtime**: its home is `%LOCALAPPDATA%\NonbigR\home` (the launcher's; `%LOCALAPPDATA%\nonbigr`
    would be the launcher's own folder to Windows); `VICTORY_` and `DARNER_` switches and settings
    files are read as `NONBIGR_`; the update check removed; a README of its own.
12. **rename fixes**: three spots where Darner's name had a length or a place (the device id's
    6-byte tag, the validator tool's folder switch, a test's folder path).

Made from NonbigR's earlier 44 commits, renamed and cherry-picked onto Darner one by one, then
regrouped by subject. **Left out, because Darner has its own:** the BC3-to-BC7 copy fix (Darner
copies through a buffer), the depth-state fix, the ray tracing index-buffer cap (Darner's
`MeshletCache`), the pipeline library trim. **Left out for now:** the ports of open
VIctory-NVIDIA pull requests (#4774, #4876, #4877, #4757, #4775, #4837, #4576, #4337, #4759,
#4693, #4144, #4347, #4535) and the scoped flush: Darner rewrote the write-watch and refresh code
they change, so each comes back alone, measured against Darner's own.

## Checked

Tests (2026-12-03/04, `cargo test --release`, the renamed tree): **nonbigr-core 32,
nonbigr-loader 94, nonbigr-runtime 126 passed** (3 ignored), 0 failed. The first full run of
`nonbigr-hle` and `nonbigr-gpu` found 15 failures caused by the rename (a 6-byte device-id tag that
became 7 bytes: 14 hle tests; a switch name that moved under the translator's prefix; a test's folder
path); commit 12 fixes them, and their re-run was stopped before it finished, so they are **not
re-checked yet**. Before the rename, on the same code (`darner-*` names): hle 486 passed (16
ignored), gpu 1,675 passed, shader 559 passed, app 127 passed. The launcher: 81 passed, 0 failed.

Three tests fail, and they fail the same on an unchanged Darner `e6245bf5` on the test PC, so they
are not NonbigR's: `emit::waterfall_tests::sampled_marks_restore_early_depth_only_when_safe_in_pixel_shaders`
(the validator: SV_Depth not written on every path), `emit::wave64_tests::lds_shared_atomic_add_producer_executes_wave32_on_hardware`
(wave size 64 recovered where 32 is expected) and `host::menu::tests::preload_restart_preserves_paths_and_working_directory`
(a restarted PowerShell script does not report within 30 s).

The source came from a mirror (`git.gtahub.st/github/codefloe.com--TrustNo1--Darner`); codefloe.com
itself sits behind a browser check. Before building, its build scripts, Cargo configuration,
dependency sources (crates.io only, no new outside crate since `5fabb46e`), network code and
process launches were read. With the update check removed, the runtime makes no network request
of its own; its `get-dlss`, `get-fsr` and `get-mfg` commands fetch only when asked.

## How to apply

```
git clone https://codefloe.com/TrustNo1/Darner
cd Darner
git checkout e6245bf5
git apply path/to/nonbigr-runtime-on-darner-e6245bf5.patch
cargo build --release -p nonbigr-runtime
```

The program is `target\release\nonbigr-runtime.exe`. Point the launcher's Settings > Runtime
source at the folder to build it from the Build Manager.
