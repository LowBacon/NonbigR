# V1 as one ZIP

[Engineering index](README.md) · decided 2026-12-07 from the owner's V1 brief ("remove the
graphical launcher from V1"; one ZIP with `Start.bat`).

## Decision

NonbigR V1 is a ZIP: the runtime, a start script, its configuration, licenses and notes. No
installer, no graphical launcher, nothing downloaded by the scripts. The launcher (0.5.0, `crates/
nonbigr-launcher`) stays in the repository and its releases stay where they are, but it is not
part of V1 and gets no new features for it. Everything the launcher did that V1 still needs is
done by the runtime itself (its F1 menu, `rig`, `config`, `zip-logs`, its preload) or by the two
scripts.

## What the ZIP holds

`NonbigR-<version>-win64.zip`, one folder of the same name:

| File | What it is | Made from |
|---|---|---|
| `Start.bat` | starts `NonbigR-Runtime.exe play` with the given options | [packaging/zip/Start.bat](../../packaging/zip/Start.bat) |
| `Diagnose.bat` | writes `config.txt` and `pc.txt` into `logs\`, runs `zip-logs` | [packaging/zip/Diagnose.bat](../../packaging/zip/Diagnose.bat) |
| `NonbigR-Runtime.exe` | the runtime (Darner + [patches/nonbigr-runtime](../../patches/nonbigr-runtime/README.md)) | built as below |
| `README.txt` | for players: needs, start, folders, removing, bug reports, licenses | [packaging/zip/README.txt](../../packaging/zip/README.txt) |
| `CHANGELOG.md` | this repository's | `CHANGELOG.md` |
| `config/nonbigr.toml` | the configuration `Start.bat` gives the runtime (`NONBIGR_CONFIG`): `[paths]` only | [packaging/zip/config](../../packaging/zip/config/nonbigr.toml) |
| `config/nonbigr.example.toml` | every line explained | the runtime tree's own |
| `logs/README.txt` | where the runtime's own logs are | packaging/zip |
| `licenses/` | the GPL, `THIRD_PARTY.md`, `RUST_CRATES.md`, `LICENSES/<crate>-<version>/` | the runtime's `LICENSE`, `cargo metadata`, each crate's own files |
| `SHA256SUMS.txt` | the SHA-256 of every other file | the script |

Beside the ZIP: `NonbigR-<version>-win64.zip.sha256`.

The brief's names map as follows: its `config/default.toml` is `config/nonbigr.toml` and its
`settings.example.toml` is `config/nonbigr.example.toml`, because that is the file name the runtime
already reads and documents. There is no second settings file. The game's options (DLSS, frame
cap, ray tracing, memory) are the F1 menu's, kept in `nonbigr-settings.txt` in the runtime's home. A
TOML copy of them would be a file of settings that does nothing.

## Start.bat

- Finds its own folder (`%~dp0`), so it works from any drive, a moved folder, a path with
  spaces, `&`, parentheses or non-ASCII letters (all checked, below).
- Checks `NonbigR-Runtime.exe` and `licenses\THIRD_PARTY.md`. If either is missing, it says
  which and what to do (extract the whole ZIP) and ends with **exit code 2**, starting nothing.
- Gives the runtime `config\nonbigr.toml` through `NONBIGR_CONFIG`, unless one was set before.
- Passes every argument to `play` (`Start.bat "D:\dump\game_scarlett_master.exe" --dlss
  balanced`) and ends with the **runtime's exit code**.
- On an error it says where the runtime's log is and pauses so a double-clicked window stays
  readable (`NONBIGR_NO_PAUSE=1` for scripts).
- Downloads and installs nothing. The runtime's own fetches (AMD's FSR files, Microsoft's
  Direct3D 12 runtime on Windows 10, the MFG Unlocker) each ask first, as before. README.txt
  says so.

`play` finds the game beside the program or in the current folder. For a ZIP neither is true,
so the runtime gets one more place to look: the configuration's `game_dir` (runtime commit 15).

## Building the runtime for the ZIP

The program must not carry anyone's user folder: Rust writes source paths into panic messages,
among them cargo's registry under `C:\Users\<name>\.cargo`. `package_zip.py` refuses such a
program. Build it with the paths remapped (PowerShell, in the runtime tree):

```powershell
$env:RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE\.cargo\registry\src=/cargo --remap-path-prefix=$PWD=/nonbigr"
cargo build --release --locked -p nonbigr-runtime
```

(A RUSTFLAGS change rebuilds everything once. `target\release\nonbigr-runtime.exe` is the
program.)

## Building and checking the ZIP

```powershell
python tools/package_zip.py build --runtime <runtime tree>\target\release\nonbigr-runtime.exe --runtime-src <runtime tree> --version 1.0.0
python tools/package_zip.py verify dist\NonbigR-1.0.0-win64.zip
```

`build` refuses a program that is not NonbigR's runtime, one naming a user folder, a crate with
no license file, and an existing ZIP of the same name. It also checks every required file, and
it runs `verify` on what it made.

## Validation

| Check (from the brief) | How | State |
|---|---|---|
| ZIP extracts clean, no unsafe names (`..`, absolute, drive letters) | `verify` | automated (`tools/test_package_zip.py`, CI `Package`) |
| Checksums: every file, nothing missing or extra; the ZIP's own | `verify` | automated |
| Licenses present: the GPL, every crate's license files | `verify` | automated |
| Paths with spaces and non-ASCII letters; a moved folder | `verify` extracts to such a path and runs the scripts in a moved copy with `&`, `( )`, accents and Japanese | automated, the scripts' early exits |
| Missing files give a clear message and exit code 2 | `Start.bat` and `Diagnose.bat` without the runtime, and with `licenses` incomplete | automated, nothing started (the runtime is absent or a text file) |
| Batch files have CRLF line ends | `verify`; `.gitattributes` | automated |
| No user name in any file | `build` and `verify` scan the program and the text files | automated |
| Start and shutdown; config read; corrupt config named; logging; restricted folders; missing Visual C++ runtime | start the real ZIP on the test PC | **waits for the owner's go** (no program or game is started until then) |
| Frame rate: average, median, p95, p99, variance against 33.33 ms and 16.67 ms | [MEASUREMENT_PLAN.md](MEASUREMENT_PLAN.md) | **waits for the owner's go** |

The runtime's configuration code already names a line it does not know and the file
(`deny_unknown_fields`, unit-tested in `nonbigr-core`), and keeps the cache and the saves in
separate folders. The settings of earlier runtimes (`victory-settings.txt`,
`darner-settings.txt`) are copied once into `nonbigr-settings.txt` and left as they were.

## Release gate

The ZIP is not published until:

1. the runtime it carries has run in the game on the test PC (the owner's go), with the
   measurement plan's step 0 against 0.5.0's runtime;
2. `Start.bat` has started and ended that game from an extracted ZIP once, and a broken
   `config\nonbigr.toml` has been tried;
3. `verify` passes on the exact file to be uploaded, and its `.sha256` goes with it.

No frame rate goes into the release notes that was not measured in those runs.

## What the brief rules out, and where NonbigR stands

The brief lists as out of scope "Unauthorized console service emulation", "Proprietary game
executable modification", DRM and authentication bypasses, and the distribution of copyrighted
game files. The ZIP carries no game files, keys or game code. NonbigR's own commits add no DRM,
license or authentication bypass. Darner's code as a whole has not been audited here for that.
The runtime does by its nature answer the title's calls to the console's system libraries on
Windows. Whether that is the "console service emulation" the brief means is the owner's call,
not this document's. It is named here so it is not overlooked.
