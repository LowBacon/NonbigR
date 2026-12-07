# Cache and storage audit

[Engineering index](README.md) · as of `a484699` (2026-12-07)

Every folder and file NonbigR's launcher reads or writes, who owns it, and how safely it is
written. The large caches (shaders, pipelines) are written by the runtime. The launcher only
measures them and can clear one.

## What exists

| Data | Location | Owner | Size control | How it is written |
|---|---|---|---|---|
| Launcher settings | `nonbigr-launcher.json` beside the exe, else `%LOCALAPPDATA%\NonbigR\` | launcher | small | atomic since step 3 (`store::write_atomic`); errors shown; a file that does not parse is kept as `.broken` |
| Activity, playtime, build history | `%LOCALAPPDATA%\NonbigR\{activity,playtime,builds}.json` | launcher | activity kept to 40 entries, builds to 20 | atomic since step 3 |
| Downloads (updates, rustup, Build Tools) | `%LOCALAPPDATA%\NonbigR\updates\` and the installer's folder | launcher | newest download kept (step 4); Settings deletes them | `<file>.part`, resumed, checked (size, SHA-256), then renamed: **atomic** |
| Launcher backup on update | `updates\NonbigR-<version>-backup.exe` | launcher | 2 newest kept (step 4) | rename, put back if the swap fails: **atomic** |
| Embedded runtime, unpacked | the runtime folder, with a fingerprint stamp written after it | launcher | one copy | written, then the stamp; a cut-short copy has no matching stamp and is written again |
| Runtime home: settings, logs, NVIDIA/AMD files | `%LOCALAPPDATA%\NonbigR\home\` | runtime | none | runtime's own |
| Shader cache | `<cache_dir>\shaders\` | runtime | none; cleared by hand | runtime's own; keyed by the translator's switches |
| Pipeline cache | `<cache_dir>\pipelines\` | runtime | none | runtime's own |
| Job logs | the logs folder | launcher (creates), runtime (writes) | 20 newest per kind (step 4); Settings deletes them | appended |
| Saves | `<data_dir>` | runtime | — | **the launcher never writes here** (checked: no write, copy or delete of `data_dir` in its code) |

## What the launcher can do with them

- **Measure:** the shaders, pipelines, logs, runtimes and downloads folders, walked on a
  background thread when a page that shows them opens (`App::measure_caches`). Nothing is walked
  every frame.
- **Clear:** only the shader cache (Settings → Reset and repair, two clicks).
- **Move:** cache, saves and logs folders are settings, chosen by the player or found by the scan.
  There is no check of free space or write access when a folder is chosen.

## Problems

1. **Settings could be lost** (correctness; **fixed in step 3**, 2026-12-07). A torn `nonbigr-launcher.json` is read as defaults,
   because `serde_json::from_str(..).unwrap_or_default()` swallows the parse error. The next save
   then overwrites it. The other records behave the same way, but losing them costs only history.
   Plan step 3: one write helper for all launcher files (temporary file, flush, rename over the
   old one, report errors), and a broken settings file kept beside as `.broken` with a message
   instead of being overwritten.
2. **No size limits** on logs and downloads (**fixed in step 4**, 2026-12-07). Old launcher backups
   and job logs accumulated. Now each job kind keeps its 20 newest logs (`jobs::LOGS_KEPT`), and the
   updates folder its 2 newest backups, newest replaced launcher and newest download
   (`update::trim_updates`, at every start).
3. **Only one cache could be cleared** (**fixed in step 4**). Settings → Reset and repair now also
   deletes the launcher's old logs (two clicks; a running job keeps its log) and downloaded updates
   (the backups stay, for a roll back).
   The pipeline cache is left alone: rebuilding it takes 26 minutes (76,595 pipelines,
   `docs/progress.json`).
4. **Folder choice was not validated** (**fixed in step 4** for writing). The cache and logs
   folders are made if missing and written to once (a small file, deleted) in the checks Home
   shows; one that cannot be written blocks Play with the reason. Free space was already checked
   where the shader cache lives. The saves folder is not probed: the launcher writes nothing there.

## What is not proposed

A unified content-addressed cache with its own index. The two large caches belong to the runtime,
which is outside V1's scope, and their format is the runtime's. Wrapping them in a launcher-side
cache manager would duplicate the runtime's own keys. The launcher's own data is a few small JSON
files, and the atomic-write helper is the measurable fix for those.
