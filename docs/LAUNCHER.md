# NonbigR launcher (0.4.0)

[← Back to the README](../README.md)

One executable, `NonbigR.exe`, built from [`crates/nonbigr-launcher`](../crates/nonbigr-launcher). It
finds your own copy of the game, gets what the PC is missing, prepares the caches, builds the runtime
if you ask, updates itself, and starts the game on the NonbigR runtime. It carries no game data and
changes nothing in the game's folder.

## Modules

| Module | Job |
|---|---|
| `main.rs` | The window: backdrop, side panel, top bar, the page, the update window; polls the work |
| `style.rs` | The look: the procedural Miami scene, dark glass panels, liquid buttons, pills, rings, graphs, fonts |
| `pages/` | Home and Library (`mod.rs`), Performance, Build Manager, Settings, Diagnostics and About, the update window |
| `monitor.rs` | Live CPU, GPU 3D engine, video memory and memory from Windows' performance counters (PDH), once a second, on its own thread; the running runtime's own memory |
| `installer.rs` | Get everything: detect, download, verify, install, per component |
| `builds.rs` | The Build Manager's 13 stages, cargo's JSON messages, the build history |
| `update.rs` | GitHub Releases: check, compare, download, verify, swap with backup, roll back |
| `net.rs` | The only network code: HTTPS to listed hosts, resumable downloads, SHA-256 |
| `setup.rs` | Prepare: shader translation and pipelines ahead, with a report |
| `jobs.rs` | Processes the launcher starts, their logs and the progress their output gives |
| `deps.rs`, `scan.rs`, `system.rs`, `library.rs`, `presets.rs`, `config.rs`, `diagnostics.rs`, `activity.rs`, `offline.rs` | Requirements, finding things, this PC, the game, presets, settings (and the move from HybridGt), logs, recent activity, the network policy and its tests |

## Honest progress

Every bar shows a real fraction or a moving band that says "working" without a number:

- downloads: bytes received of the size the server gave; speed and time left only after three
  seconds of measured transfer;
- shader translation: shaders done of the count the last preparation found (no total the first time);
- the build: cargo units compiled; a total only from the last successful build, a time left only
  once a tenth of it is done;
- stages: settled stages of all stages, each "done", "not needed" (with why), "blocked" (with what
  would unblock it) or "failed" (with the log).

## Updates

At start (Settings → Updates, on by default) the launcher asks
`api.github.com/repos/LowBacon/NonbigR/releases/latest`. A release newer than the launcher with a
`NonbigR.exe` asset is offered in a window: both versions, the notes, the size. Installing:

1. downloads to `%LOCALAPPDATA%\NonbigR\updates\NonbigR-<version>.exe.part`, resumable;
2. checks the size and the SHA-256 against GitHub's digest of the asset (or a published
   `NonbigR.exe.sha256`); without either, it refuses;
3. checks it is a Windows program (MZ and PE headers);
4. copies the running launcher to `NonbigR-<old version>-backup.exe`, renames it aside, copies the
   new one in; if that fails, renames the old one back;
5. offers Restart. Settings → Updates → Roll back puts a backup back the same way.

## Network policy

Enforced by `offline.rs`'s tests: only `net.rs` uses the HTTP crates; every address in the code is
on `net::ALLOWED` or only shown to the player; no sockets, no browser opening. The game itself reaches
only this PC (the runtime's `victory-hle` network module).

## Screenshots without clicking

`NonbigR.exe --page performance` (or `home`, `library`, `builds`, `settings`, `diagnostics`, `about`)
opens on that page.
