# Third-party code

NonbigR is GPL-3.0-or-later. This file lists every outside project NonbigR uses or borrows from.

| Project | Licence | How it is used | Changes |
|---|---|---|---|
| [VIctory](https://github.com/Marvisak/VIctory) `victory-formats` at `ffe310eb2098e52169f4c44db5ffdabf43a72622` | GPL-3.0-or-later | A Cargo git dependency, pinned to that commit (BCPack decoder and its shipped format tables). No VIctory source is copied into this repository. | None |
| [victory-gta6](https://github.com/fxceless/victory-gta6) (fork of VIctory) at `9376fd6` | GPL-3.0-or-later | The runtime the game runs in. Not vendored: `patches/victory-gta6/` holds the commits NonbigR adds to it as `git am` patches. | Patches 0001–0022 |
| [ZTRX](https://github.com/Zettrox/ztrx) pull requests #10, #32, #36, #43, #51, #56 | GPL-3.0-or-later | Nine commits by ZTRX contributors (pgm1207 and FrancescoGelosoEterea: #36; S1M40: #32; "Z User": #43; and the authors of #10, #51, #56, kept in each patch), cherry-picked with `-x`; each patch keeps its author and source commit. ZTRX `main` itself is contained in victory-gta6 `a26859f`. | Merged onto the newer base (#36: depth-bounds mesh stream) |
| [VIctory](https://github.com/Marvisak/VIctory) at `ffe310e` | GPL-3.0-or-later | `patches/victory/` (superseded): NonbigR's earlier changes to upstream VIctory, as patches. | Patches 0001–0014 |
| AMD FidelityFX API (`ffx_api.h`) | MIT | The FidelityFX patches implement the API's entry points from the public headers. At run time they load AMD's signed PC DLLs (`amd_fidelityfx_loader_dx12.dll`, `amd_fidelityfx_upscaler_dx12.dll`) from `VICTORY_FFX_DIR`; the DLLs are not in this repository. | — |

## The launcher (0.4.0)

| Project | Licence | How it is used |
|---|---|---|
| [Poppins](https://github.com/itfoundry/Poppins) (Regular, SemiBold) | SIL Open Font License 1.1 | Embedded in `NonbigR.exe` for text. Licence: `crates/nonbigr-launcher/assets/fonts/OFL-Poppins.txt`. |
| NonbigR Display (Bold, SemiBold) | SIL Open Font License 1.1 | NonbigR's own face, a modified version of Poppins Bold and SemiBold (slanted 11 degrees, 4 % wider, tracked), made by `tools/make_font.py` and named apart from Poppins as the licence asks. |
| [egui / eframe](https://github.com/emilk/egui) 0.29 | MIT or Apache-2.0 | The interface. |
| egui's default fonts (`epaint_default_fonts` 0.29.1, through eframe's `default_fonts`): Hack Regular, Ubuntu Light, Noto Emoji, emoji-icon-font | Hack: MIT (with the Bitstream Vera licence for its Vera-derived parts); Ubuntu Light: Ubuntu Font Licence 1.0; Noto Emoji: SIL Open Font License 1.1; emoji-icon-font: MIT | Embedded in `NonbigR.exe` as egui's fallback faces (symbols, emoji, monospace). The licence texts ship in the crate's `fonts/` folder (`Hack-Regular.txt`, `UFL.txt`, `OFL.txt`, `emoji-icon-font-mit-license.txt`). |
| [ureq](https://github.com/algesten/ureq) 2, [native-tls](https://github.com/sfackler/rust-native-tls) | MIT or Apache-2.0 | HTTPS for the update check and the downloads, through Windows' Schannel. |
| [sha2](https://github.com/RustCrypto/hashes) | MIT or Apache-2.0 | SHA-256 checks of downloads. |
| [windows-sys](https://github.com/microsoft/windows-rs) | MIT or Apache-2.0 | Windows APIs (performance counters, WinVerifyTrust, registry). |
| [image](https://github.com/image-rs/image), [serde](https://serde.rs) | MIT or Apache-2.0 | PNG decoding, settings files. |

## Projects inspected but not used as code

| Project | Licence | Why no code is taken |
|---|---|---|
| [XCL](https://github.com/ivall/xcl) | GPL-2.0-only | GPL-2.0-only cannot be combined with GPL-3.0 code, and NonbigR depends on VIctory (GPL-3.0-or-later). XCL is a reference only: its behaviour and its public issues and PRs are studied, but none of its code is copied. |
| [OpenScarlett](https://github.com/californiaAlmonds/OpenScarlett) | MIT | Compatible. Not used yet. |
| [Leonida](https://github.com/ProjectLeonida/Leonida) | GPL-3.0 (see its LICENSE) | Compatible. Not used yet. |
| WinDurango | LGPL-3.0 | Not inspected. |

Licence note on upstreams (an observation, not legal advice): XCL's `crates/xcl/src/hle/bcpack/victory.rs` says it was "Ported from VIctory's victory-formats/src/bcpack.rs". That is GPL-3.0-or-later code inside a GPL-2.0-only project. NonbigR avoids the question by depending on VIctory directly.

## The runtime since 0.2.0

- **[VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)** by pepezin-ai (trustno1-coder),
  GPL-3.0-or-later, at `5fabb46e` (trustno1-coder's main, 30 Nov 2026): the runtime, with NonbigR's
  patch `patches/victory-nvidia/nonbigr-on-victory-nvidia-5fabb46e.patch` (commit list
  `COMMITS-5fabb46e.txt`). Earlier bases (`84bd61e2` for 0.4.1-0.4.4, `c71899d9` for 0.4.0,
  `df2daafe` for 0.3.0, `9d6300fa` for 0.2.x) and their patches are in this repository's history. Its
  README credits the many projects it was built from. NonbigR's F1 menu keeps the credit:
  "GITHUB.COM/LOWBACON/NONBIGR - BUILT ON VICTORY-NVIDIA".
  Since 2026-12-01 GitHub answers HTTP 451 (unavailable for legal reasons) for this repository and for
  Marvisak/VIctory.
- **Darner** by TrustNo1 (trustno1-coder, VIctory-NVIDIA's author), GPL-3.0-or-later, at `8ac9e815`
  (its `main`, 2026-12-06; mirrored at github.com/tyr0nsur/Darner): VIctory-NVIDIA under a new name, and the
  base of NonbigR's own runtime, which renames it NonbigR
  (`patches/nonbigr-runtime/nonbigr-runtime-on-darner-8ac9e815.patch`, built and unit-tested, not
  yet in a release). Its many contributors are listed in its `CREDITS.md`, which the runtime keeps,
  with Darner's README as `docs/README-darner.md`. NonbigR's F1 menu keeps the credit:
  "GITHUB.COM/LOWBACON/NONBIGR - BUILT ON DARNER".
- **Pull requests to VIctory-NVIDIA that the patch carries** (ported by NonbigR; each author's work,
  GPL-3.0-or-later like the runtime): #4774, #4775, #4757 by henriazz10; #4876, #4877 and the views' thread count of #4875 by Kenzim; #4759 by steven-seagull27;
  #4920 by xteral67;
  #4837 (in part) by Pototoooo; #4337 by harrisotiropoulos-jpg; #4693 by KruIN689; #4144 by
  steven-seagull27; #4347 by advxrsary (with #818 by Ahyildiz); #4535 by Lyrnc (re-landing work by
  dheerajc8073, Yoshi-233, yumaste and Gauss999); #4576 by Mikey970; and the helper-thread count from
  foxhound `f00857a4`. What each changes, and its own measurements, are in
  [docs/research/UPSTREAM_COMPARISON.md](docs/research/UPSTREAM_COMPARISON.md).
- **[Arbor-mix](https://github.com/0Arbor0/Arbor-mix)** by 0Arbor0, GPL-3.0-or-later (a fork of the same
  VIctory-NVIDIA): `VICTORY_FORCE_PRESSURE` and `VICTORY_PORT_L0` (the title's 32-bit graphics heap
  remade as a driver L0 heap at its own addresses; its `groom` and `remake` follow XCL's, which is a
  reference only), ported by NonbigR in 2026-12, both off by default. The launcher's Steady preset
  sends Arbor-mix's published profile. Details: [docs/research/PORT_L0_PLAN.md](docs/research/PORT_L0_PLAN.md).
- **Crates the runtime is built with** (from its `Cargo.lock`): mostly MIT or Apache-2.0; also
  `opus-pure` (BSD-3-Clause), `zlib-rs` (Zlib), `blake3` (CC0-1.0 or Apache-2.0), `unicode-ident`
  ((MIT or Apache-2.0) and Unicode-3.0), `mimalloc` (MIT). None is copyleft. The full list is in
  [docs/research/DEPENDENCY_AUDIT.md](docs/research/DEPENDENCY_AUDIT.md).
- **[foxhound](https://github.com/readmet3xt-lab/foxhound)** by readmet3xt-lab, GPL-3.0-or-later: the
  base VIctory-NVIDIA stands on (Series X at 1440p, the copy machinery that runs about twice as fast,
  DLSS and frame generation through NVIDIA Streamline, loaded at run time from a folder you supply).
- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and contributors, under all of them.
- NVIDIA Streamline, DLSS and Reflex, and AMD FidelityFX, are their makers'; nothing of them is in this
  repository or in NonbigR.exe: they are loaded from folders you supply. The runtime's `victory
  get-dlss` and `get-fsr` commands (also the launcher's "Get NVIDIA DLSS" and "Get AMD FSR 3" buttons)
  fetch them from NVIDIA's and AMD's own GitHub only when you ask (AMD's files are checked against
  SHA-256; NVIDIA's are checked for the sizes listed in NVIDIA's archive).
- **[MFG Unlocker](https://github.com/dashdogy/MFG-Unlocker)** by dashdogy, MIT: someone else's mod
  for RTX 20/30 cards, offered by VIctory-NVIDIA as an option that is off by default. It is not in this
  repository or in NonbigR.exe. The runtime fetches it from the author's own GitHub release, checked
  against the SHA-256 the author published, only when you ask: with `victory get-mfg` (the launcher's
  "Get MFG Unlocker (mod)" button), or at the next start after you turn on F1 > MFG UNLOCKER. The
  launcher's own network code (`crates/nonbigr-launcher/src/net.rs`) is the update check and the
  downloads you start, over HTTPS, checked against SHA-256.
- **`tools/vendor/`**: VIctory-NVIDIA's download scripts at `df2daafe`, GPL-3.0-or-later, with credit
  (see [tools/vendor/README.md](tools/vendor/README.md)). `get-nvidia-sdks.ps1` and `get-amd-fsr.ps1`
  are copied unchanged. The `Get-NVIDIA-DLSS.cmd` and `Get-AMD-FSR.cmd` wrappers are changed: new
  comment lines, the script beside them instead of in `scripts\`, and a `-To` folder under
  `%LOCALAPPDATA%\victory\`. They fetch NVIDIA's and AMD's files only when you run them.
