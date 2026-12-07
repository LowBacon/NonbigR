# Dependency audit

[Engineering index](README.md) · from `cargo metadata --locked` and `Cargo.lock`, 2026-12-07

## Direct dependencies

| Crate | Version | Licence | Used by | For |
|---|---|---|---|---|
| eframe (egui) | 0.29.1 | MIT OR Apache-2.0 | launcher | the window and interface (glow backend, `default_fonts`) |
| image | 0.25.10 | MIT OR Apache-2.0 | launcher | PNG decoding (game art, backdrops) |
| ureq | 2.12.1 | MIT OR Apache-2.0 | launcher | HTTPS (`net.rs` only) |
| native-tls | 0.2.18 | MIT OR Apache-2.0 | launcher | TLS through Windows' Schannel: no bundled certificates, no C crypto build |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | launcher | download and update checks |
| serde, serde_json | 1.0.229, 1.0.154 | MIT OR Apache-2.0 | launcher | settings and records |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | launcher | registry, counters, file system, WinTrust |
| windows | 0.62.2 | MIT OR Apache-2.0 | gfxdiag | D3D12 |
| victory-formats | 0.1.0 (git `ffe310eb`) | GPL-3.0-or-later | texture | BCPack (outside V1); its GitHub repository answers HTTP 451, so a fresh machine cannot fetch it |

## All third-party packages

302 packages in all, every licence compatible with distribution under GPL-3.0-or-later: 135 MIT OR
Apache-2.0, 67 MIT, 18 Unicode-3.0, 12 Apache-2.0, the rest MIT/Apache/Zlib/BSD/ISC/BSL-1.0/
Unlicense combinations, and `victory-formats` (GPL-3.0-or-later).

Worth noting:

- **`epaint_default_fonts`** (pulled in by eframe's `default_fonts`): `(MIT OR Apache-2.0) AND
  OFL-1.1 AND LicenseRef-UFL-1.0`. Its fonts are embedded in `NonbigR.exe`, but
  [THIRD_PARTY.md](../../THIRD_PARTY.md) names only Poppins and NonbigR Display. Plan step 2 adds
  the notice.
- **Three `windows-sys` versions** (0.52, 0.59, 0.61), each from a different dependency.
  windows-sys 0.61 alone took 12 s of the clean build. They unify only when those dependencies
  update.
- **`image` 0.25** brings `moxcms` and `pxfm` (colour management, about 20 s of compile time)
  that PNG-only decoding does not need. See [BUILD_PIPELINE_AUDIT.md](BUILD_PIPELINE_AUDIT.md).

## Network and process use

| What | Where | Limits |
|---|---|---|
| HTTPS GET | `net.rs` only | fixed host list (`net::ALLOWED`), redirects must stay on it, generic user agent, no telemetry; held by `offline.rs` tests |
| Update check | `update.rs` | at start only when the player allows it (a setting), else on the button |
| Downloads | `net.rs` | `.part`, resumable, size and SHA-256 checked before the rename; rustup by its published SHA-256, Build Tools by Authenticode |
| Child processes | `jobs.rs`, `builds.rs`, `installer.rs` | the runtime, cargo, the checked installers; never the game directly |

No known-vulnerability scan (`cargo audit`) has been run; it needs the RustSec database over the
network. It is part of plan step 2, as a CI step.
