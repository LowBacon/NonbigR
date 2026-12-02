# Dependency audit

Audit date: 2026-12-02. Launcher at `9324793`; runtime branch `nonbigr/nvidia5` at `f46009f8`.
Read-only: nothing was built, nothing downloaded, no binary was copied.

**Method.** `cargo metadata --offline --filter-platform x86_64-pc-windows-msvc --format-version 1` in
each workspace (the unfiltered command failed offline: `failed to download errno v0.3.15`, a crate for
other platforms that is not in the local registry). Versions are the resolved ones from `Cargo.lock`;
licences are the `license` field `cargo metadata` reports (the crate's own declaration, not a legal
review). External crates listed are those reachable from a workspace member through normal or build
edges on the Windows target (dev-only edges of workspace members excluded). `Cargo.lock` holds more
packages than this (runtime: 102 `[[package]]` entries; launcher: 305) because it also records crates
for other platforms.

---

## 1. Workspace crates and internal dependencies

### 1.1 Runtime (`E:\GTA\NonbigR-work\victory-nvidia4`), all `GPL-3.0-or-later`

| Crate | Internal dependencies | Direct external dependencies |
|---|---|---|
| `victory` | victory-core, victory-formats, victory-game, victory-gpu, victory-hle, victory-loader, victory-pe, victory-shader | anyhow 1.0.104, blake3 1.8.7, clap 4.6.9, memchr 2.8.3, tempfile 3.27.0(dev), walkdir 2.5.1, windows-sys 0.61.2 |
| `victory-core` | - | anyhow 1.0.104, serde 1.0.229, tempfile 3.27.0(dev), thiserror 2.0.21, toml 1.2.2+spec-1.1.0, tracing-subscriber 0.3.23 |
| `victory-formats` | - | - |
| `victory-game` | victory-core, victory-formats, victory-loader | memchr 2.8.3, thiserror 2.0.21, tracing 0.1.44, windows-sys 0.61.2, zlib-rs 0.6.8 |
| `victory-gpu` | victory-formats, victory-pipeline, victory-shader | anyhow 1.0.104, blake3 1.8.7, mimalloc 0.1.52, tempfile 3.27.0, tracing 0.1.44, windows 0.62.2, windows-sys 0.61.2, zlib-rs 0.6.8 |
| `victory-hle` | victory-core, victory-formats, victory-gpu, victory-loader, victory-pe | opus-pure 0.2.4, tempfile 3.27.0(dev), tracing 0.1.44, tracing-subscriber 0.3.23(dev), windows 0.62.2, windows-core 0.62.2, windows-sys 0.61.2, zlib-rs 0.6.8 |
| `victory-loader` | victory-core, victory-pe | anyhow 1.0.104, blake3 1.8.7, tempfile 3.27.0(dev), thiserror 2.0.21, tracing 0.1.44, windows-sys 0.61.2 |
| `victory-pe` | - | object 0.41.0, thiserror 2.0.21 |
| `victory-pipeline` | victory-core | anyhow 1.0.104, blake3 1.8.7, tempfile 3.27.0(dev), tracing 0.1.44 |
| `victory-shader` | - | blake3 1.8.7, thiserror 2.0.21, windows 0.62.2, windows-sys 0.61.2, zlib-rs 0.6.8 |
| `xtask` | - | anyhow 1.0.104, clap 4.6.9, walkdir 2.5.1 |

Notes:
- `victory-hle` depends on `victory-gpu` (the GPU crate does not depend on HLE).
- `victory-gpu` enables the `host` feature of `victory-shader`; `apps/victory` enables it too.
- `victory-gpu` has a build dependency on `blake3` and features `diagnostics` and `ab`
  (`crates/victory-gpu/Cargo.toml`).
- The runtime's `victory-formats` is a workspace crate (the fork's own copy), not the upstream git
  crate the launcher uses.

### 1.2 Launcher (`E:\GTA\NonbigR`), all `GPL-3.0-or-later`

| Crate | Internal dependencies | Direct external dependencies |
|---|---|---|
| `nonbigr-gfxdiag` | nonbigr-texture | windows 0.62.2 |
| `nonbigr-launcher` | - | eframe 0.29.1, image 0.25.10, native-tls 0.2.18, serde 1.0.229, serde_json 1.0.154, sha2 0.10.9, ureq 2.12.1, windows-sys 0.61.2 |
| `nonbigr-texture` | - | victory-formats 0.1.0 |

Notes:
- `nonbigr-texture` uses upstream VIctory `victory-formats` as a git dependency pinned to
  `ffe310eb2098e52169f4c44db5ffdabf43a72622` (`Cargo.toml` `[workspace.dependencies]`).
- `nonbigr-launcher` can embed a runtime executable at build time (`NONBIGR_RUNTIME_EXE`,
  `crates/nonbigr-launcher/build.rs`, unpacked by `src/main.rs:606-628`). A NonbigR.exe built that way
  also distributes the runtime and everything statically linked into it (section 4).

---

## 2. External crates

### 2.1 Runtime: 84 external crates on the Windows target

Licence summary (count of crates by declared licence string): `MIT OR Apache-2.0` 56; `MIT` 12;
`Apache-2.0 OR MIT` 6; `Unlicense OR MIT` 3; `Unlicense/MIT` 2; `Zlib` 1 (`zlib-rs`); `BSD-3-Clause` 1
(`opus-pure`); `CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception` 1 (`blake3`);
`CC0-1.0 OR MIT-0 OR Apache-2.0` 1 (`constant_time_eq`); `(MIT OR Apache-2.0) AND Unicode-3.0` 1
(`unicode-ident`). No crate lacks a licence field. No copyleft external crate.

Crates that compile C code into the runtime: `libmimalloc-sys 0.1.49` (MIT; mimalloc's C sources,
built with `cc 1.11.3`), pulled in by `mimalloc 0.1.52`, which `victory-gpu` sets as the global
allocator outside diagnostics builds (`crates/victory-gpu/src/lib.rs:38-44`).

| Crate | Version | Licence | Source |
|---|---|---|---|
| aho-corasick | 1.1.5 | Unlicense OR MIT | crates.io |
| anstream | 1.0.0 | MIT OR Apache-2.0 | crates.io |
| anstyle | 1.0.14 | MIT OR Apache-2.0 | crates.io |
| anstyle-parse | 1.0.0 | MIT OR Apache-2.0 | crates.io |
| anstyle-query | 1.1.5 | MIT OR Apache-2.0 | crates.io |
| anstyle-wincon | 3.0.11 | MIT OR Apache-2.0 | crates.io |
| anyhow | 1.0.104 | MIT OR Apache-2.0 | crates.io |
| arrayvec | 0.7.8 | MIT OR Apache-2.0 | crates.io |
| blake3 | 1.8.7 | CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception | crates.io |
| cc | 1.11.3 | MIT OR Apache-2.0 | crates.io |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | crates.io |
| clap | 4.6.9 | MIT OR Apache-2.0 | crates.io |
| clap_builder | 4.6.7 | MIT OR Apache-2.0 | crates.io |
| clap_derive | 4.6.9 | MIT OR Apache-2.0 | crates.io |
| clap_lex | 1.1.2 | MIT OR Apache-2.0 | crates.io |
| colorchoice | 1.0.5 | MIT OR Apache-2.0 | crates.io |
| constant_time_eq | 0.4.2 | CC0-1.0 OR MIT-0 OR Apache-2.0 | crates.io |
| cpufeatures | 0.3.1 | MIT OR Apache-2.0 | crates.io |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | crates.io |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | crates.io |
| find-msvc-tools | 0.1.15 | MIT OR Apache-2.0 | crates.io |
| getrandom | 0.4.3 | MIT OR Apache-2.0 | crates.io |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | crates.io |
| heck | 0.5.0 | MIT OR Apache-2.0 | crates.io |
| indexmap | 2.14.2 | Apache-2.0 OR MIT | crates.io |
| is_terminal_polyfill | 1.70.2 | MIT OR Apache-2.0 | crates.io |
| lazy_static | 1.5.1 | MIT OR Apache-2.0 | crates.io |
| libmimalloc-sys | 0.1.49 | MIT | crates.io |
| log | 0.4.35 | MIT OR Apache-2.0 | crates.io |
| matchers | 0.2.0 | MIT | crates.io |
| memchr | 2.8.3 | Unlicense OR MIT | crates.io |
| mimalloc | 0.1.52 | MIT | crates.io |
| nu-ansi-term | 0.50.3 | MIT | crates.io |
| object | 0.41.0 | Apache-2.0 OR MIT | crates.io |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | crates.io |
| once_cell_polyfill | 1.70.2 | MIT OR Apache-2.0 | crates.io |
| opus-pure | 0.2.4 | BSD-3-Clause | crates.io |
| pin-project-lite | 0.2.18 | Apache-2.0 OR MIT | crates.io |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | crates.io |
| quote | 1.0.47 | MIT OR Apache-2.0 | crates.io |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 | crates.io |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 | crates.io |
| same-file | 1.0.6 | Unlicense/MIT | crates.io |
| serde | 1.0.229 | MIT OR Apache-2.0 | crates.io |
| serde_core | 1.0.229 | MIT OR Apache-2.0 | crates.io |
| serde_derive | 1.0.229 | MIT OR Apache-2.0 | crates.io |
| serde_spanned | 1.1.3 | MIT OR Apache-2.0 | crates.io |
| sharded-slab | 0.1.7 | MIT | crates.io |
| shlex | 2.0.1 | MIT OR Apache-2.0 | crates.io |
| smallvec | 1.16.6 | MIT OR Apache-2.0 | crates.io |
| strsim | 0.11.1 | MIT | crates.io |
| syn | 2.0.119 | MIT OR Apache-2.0 | crates.io |
| syn | 3.0.10 | MIT OR Apache-2.0 | crates.io |
| tempfile | 3.27.0 | MIT OR Apache-2.0 | crates.io |
| thiserror | 2.0.21 | MIT OR Apache-2.0 | crates.io |
| thiserror-impl | 2.0.21 | MIT OR Apache-2.0 | crates.io |
| thread_local | 1.1.10 | MIT OR Apache-2.0 | crates.io |
| toml | 1.2.2+spec-1.1.0 | MIT OR Apache-2.0 | crates.io |
| toml_datetime | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | crates.io |
| toml_parser | 1.1.6+spec-1.1.0 | MIT OR Apache-2.0 | crates.io |
| toml_writer | 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 | crates.io |
| tracing | 0.1.44 | MIT | crates.io |
| tracing-attributes | 0.1.31 | MIT | crates.io |
| tracing-core | 0.1.36 | MIT | crates.io |
| tracing-log | 0.2.0 | MIT | crates.io |
| tracing-subscriber | 0.3.23 | MIT | crates.io |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | crates.io |
| utf8parse | 0.2.2 | Apache-2.0 OR MIT | crates.io |
| walkdir | 2.5.1 | Unlicense/MIT | crates.io |
| winapi-util | 0.1.11 | Unlicense OR MIT | crates.io |
| windows | 0.62.2 | MIT OR Apache-2.0 | crates.io |
| windows-collections | 0.3.2 | MIT OR Apache-2.0 | crates.io |
| windows-core | 0.62.2 | MIT OR Apache-2.0 | crates.io |
| windows-future | 0.3.2 | MIT OR Apache-2.0 | crates.io |
| windows-implement | 0.60.2 | MIT OR Apache-2.0 | crates.io |
| windows-interface | 0.59.3 | MIT OR Apache-2.0 | crates.io |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | crates.io |
| windows-numerics | 0.3.1 | MIT OR Apache-2.0 | crates.io |
| windows-result | 0.4.1 | MIT OR Apache-2.0 | crates.io |
| windows-strings | 0.5.1 | MIT OR Apache-2.0 | crates.io |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | crates.io |
| windows-threading | 0.2.1 | MIT OR Apache-2.0 | crates.io |
| winnow | 1.0.5 | MIT | crates.io |
| zlib-rs | 0.6.8 | Zlib | crates.io |

### 2.2 Launcher: 139 external crates on the Windows target

Licence summary: `MIT OR Apache-2.0` 72; `Unicode-3.0` 18 (ICU4X: `icu_*`, `zerovec`, `yoke`, etc.,
through `url`/`idna` used by `ureq`); `MIT` 11; `Apache-2.0` 9; `Apache-2.0 OR MIT` 6;
`MIT OR Apache-2.0 OR Zlib` 3; `Zlib OR Apache-2.0 OR MIT` 2; `MIT OR Zlib OR Apache-2.0` 2;
`MIT/Apache-2.0` 2; `Unlicense OR MIT` 2; `BSL-1.0` 2 (`clipboard-win`, `error-code`);
`BSD-3-Clause OR Apache-2.0` 2; `ISC` 1 (`libloading`); `Zlib` 1 (`zlib-rs 0.6.9`);
`0BSD OR MIT OR Apache-2.0` 1; `BSD-2-Clause OR Apache-2.0 OR MIT` 1; `Apache-2.0 AND MIT` 1 (`dpi`);
`(MIT OR Apache-2.0) AND Unicode-3.0` 1; `(MIT OR Apache-2.0) AND OFL-1.1 AND LicenseRef-UFL-1.0` 1
(`epaint_default_fonts`, enabled by eframe's `default_fonts` feature); `GPL-3.0-or-later` 1
(`victory-formats`, git).

| Crate | Version | Licence | Source |
|---|---|---|---|
| ab_glyph | 0.2.32 | Apache-2.0 | crates.io |
| ab_glyph_rasterizer | 0.1.10 | Apache-2.0 | crates.io |
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | crates.io |
| ahash | 0.8.14 | MIT OR Apache-2.0 | crates.io |
| arboard | 3.7.0 | MIT OR Apache-2.0 | crates.io |
| autocfg | 1.5.1 | Apache-2.0 OR MIT | crates.io |
| base64 | 0.22.1 | MIT OR Apache-2.0 | crates.io |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | crates.io |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | crates.io |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT | crates.io |
| bytemuck_derive | 1.12.1 | Zlib OR Apache-2.0 OR MIT | crates.io |
| byteorder-lite | 0.1.0 | Unlicense OR MIT | crates.io |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | crates.io |
| cfg_aliases | 0.2.2 | MIT | crates.io |
| clipboard-win | 5.4.3 | BSL-1.0 | crates.io |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | crates.io |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 | crates.io |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | crates.io |
| cursor-icon | 1.2.0 | MIT OR Apache-2.0 OR Zlib | crates.io |
| digest | 0.10.7 | MIT OR Apache-2.0 | crates.io |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 | crates.io |
| document-features | 0.2.12 | MIT OR Apache-2.0 | crates.io |
| dpi | 0.1.2 | Apache-2.0 AND MIT | crates.io |
| ecolor | 0.29.1 | MIT OR Apache-2.0 | crates.io |
| eframe | 0.29.1 | MIT OR Apache-2.0 | crates.io |
| egui | 0.29.1 | MIT OR Apache-2.0 | crates.io |
| egui-winit | 0.29.1 | MIT OR Apache-2.0 | crates.io |
| egui_glow | 0.29.1 | MIT OR Apache-2.0 | crates.io |
| emath | 0.29.1 | MIT OR Apache-2.0 | crates.io |
| epaint | 0.29.1 | MIT OR Apache-2.0 | crates.io |
| epaint_default_fonts | 0.29.1 | (MIT OR Apache-2.0) AND OFL-1.1 AND LicenseRef-UFL-1.0 | crates.io |
| error-code | 3.4.0 | BSL-1.0 | crates.io |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 | crates.io |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | crates.io |
| form_urlencoded | 1.2.3 | MIT OR Apache-2.0 | crates.io |
| generic-array | 0.14.7 | MIT | crates.io |
| getrandom | 0.4.3 | MIT OR Apache-2.0 | crates.io |
| gl_generator | 0.14.0 | Apache-2.0 | crates.io |
| glow | 0.14.2 | MIT OR Apache-2.0 OR Zlib | crates.io |
| glutin | 0.32.3 | Apache-2.0 | crates.io |
| glutin-winit | 0.5.0 | MIT | crates.io |
| glutin_egl_sys | 0.7.1 | Apache-2.0 | crates.io |
| glutin_wgl_sys | 0.6.1 | Apache-2.0 | crates.io |
| icu_collections | 2.4.0 | Unicode-3.0 | crates.io |
| icu_locale_core | 2.4.0 | Unicode-3.0 | crates.io |
| icu_normalizer | 2.4.0 | Unicode-3.0 | crates.io |
| icu_normalizer_data | 2.4.0 | Unicode-3.0 | crates.io |
| icu_properties | 2.4.0 | Unicode-3.0 | crates.io |
| icu_properties_data | 2.4.0 | Unicode-3.0 | crates.io |
| icu_provider | 2.4.0 | Unicode-3.0 | crates.io |
| idna | 1.1.0 | MIT OR Apache-2.0 | crates.io |
| idna_adapter | 1.2.2 | Apache-2.0 OR MIT | crates.io |
| image | 0.25.10 | MIT OR Apache-2.0 | crates.io |
| itoa | 1.0.19 | MIT OR Apache-2.0 | crates.io |
| khronos_api | 3.1.0 | Apache-2.0 | crates.io |
| libloading | 0.8.9 | ISC | crates.io |
| litemap | 0.8.3 | Unicode-3.0 | crates.io |
| litrs | 1.1.0 | MIT OR Apache-2.0 | crates.io |
| lock_api | 0.4.14 | MIT OR Apache-2.0 | crates.io |
| log | 0.4.35 | MIT OR Apache-2.0 | crates.io |
| memchr | 2.8.3 | Unlicense OR MIT | crates.io |
| memoffset | 0.9.1 | MIT | crates.io |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 | crates.io |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | crates.io |
| moxcms | 0.8.1 | BSD-3-Clause OR Apache-2.0 | crates.io |
| native-tls | 0.2.18 | MIT OR Apache-2.0 | crates.io |
| nohash-hasher | 0.2.0 | Apache-2.0 OR MIT | crates.io |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | crates.io |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | crates.io |
| owned_ttf_parser | 0.25.1 | Apache-2.0 | crates.io |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 | crates.io |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 | crates.io |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | crates.io |
| pin-project-lite | 0.2.18 | Apache-2.0 OR MIT | crates.io |
| png | 0.18.1 | MIT OR Apache-2.0 | crates.io |
| potential_utf | 0.1.6 | Unicode-3.0 | crates.io |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | crates.io |
| pxfm | 0.1.30 | BSD-3-Clause OR Apache-2.0 | crates.io |
| quote | 1.0.47 | MIT OR Apache-2.0 | crates.io |
| raw-window-handle | 0.6.2 | MIT OR Apache-2.0 OR Zlib | crates.io |
| schannel | 0.1.30 | MIT | crates.io |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | crates.io |
| serde | 1.0.229 | MIT OR Apache-2.0 | crates.io |
| serde_core | 1.0.229 | MIT OR Apache-2.0 | crates.io |
| serde_derive | 1.0.229 | MIT OR Apache-2.0 | crates.io |
| serde_json | 1.0.154 | MIT OR Apache-2.0 | crates.io |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | crates.io |
| simd-adler32 | 0.3.10 | MIT | crates.io |
| smallvec | 1.16.6 | MIT OR Apache-2.0 | crates.io |
| smol_str | 0.2.2 | MIT OR Apache-2.0 | crates.io |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 | crates.io |
| static_assertions | 1.1.0 | MIT OR Apache-2.0 | crates.io |
| syn | 2.0.119 | MIT OR Apache-2.0 | crates.io |
| syn | 3.0.10 | MIT OR Apache-2.0 | crates.io |
| synstructure | 0.14.0 | MIT | crates.io |
| tinystr | 0.8.5 | Unicode-3.0 | crates.io |
| tracing | 0.1.44 | MIT | crates.io |
| tracing-core | 0.1.36 | MIT | crates.io |
| ttf-parser | 0.25.1 | MIT OR Apache-2.0 | crates.io |
| typenum | 1.20.1 | MIT OR Apache-2.0 | crates.io |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | crates.io |
| unicode-segmentation | 1.13.3 | MIT OR Apache-2.0 | crates.io |
| ureq | 2.12.1 | MIT OR Apache-2.0 | crates.io |
| url | 2.5.9 | MIT OR Apache-2.0 | crates.io |
| utf8_iter | 1.1.0 | Apache-2.0 OR MIT | crates.io |
| utf_types | 1.0.0 | Apache-2.0 OR MIT | crates.io |
| version_check | 0.9.5 | MIT/Apache-2.0 | crates.io |
| victory-formats | 0.1.0 | GPL-3.0-or-later | git+https://github.com/Marvisak/VIctory?rev=ffe310eb2098e52169f4c44db5ffdabf43a72622#ffe310eb2098e52169f4c44db5ffdabf43a72622 |
| web-time | 1.1.0 | MIT OR Apache-2.0 | crates.io |
| webbrowser | 1.2.7 | MIT OR Apache-2.0 | crates.io |
| winapi | 0.3.9 | MIT/Apache-2.0 | crates.io |
| windows | 0.62.2 | MIT OR Apache-2.0 | crates.io |
| windows-collections | 0.3.2 | MIT OR Apache-2.0 | crates.io |
| windows-core | 0.62.2 | MIT OR Apache-2.0 | crates.io |
| windows-future | 0.3.2 | MIT OR Apache-2.0 | crates.io |
| windows-implement | 0.60.2 | MIT OR Apache-2.0 | crates.io |
| windows-interface | 0.59.3 | MIT OR Apache-2.0 | crates.io |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | crates.io |
| windows-numerics | 0.3.1 | MIT OR Apache-2.0 | crates.io |
| windows-result | 0.4.1 | MIT OR Apache-2.0 | crates.io |
| windows-strings | 0.5.1 | MIT OR Apache-2.0 | crates.io |
| windows-sys | 0.52.0 | MIT OR Apache-2.0 | crates.io |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | crates.io |
| windows-targets | 0.52.6 | MIT OR Apache-2.0 | crates.io |
| windows-threading | 0.2.1 | MIT OR Apache-2.0 | crates.io |
| windows_x86_64_msvc | 0.52.6 | MIT OR Apache-2.0 | crates.io |
| winit | 0.30.13 | Apache-2.0 | crates.io |
| writeable | 0.6.4 | Unicode-3.0 | crates.io |
| xml-rs | 0.8.29 | MIT | crates.io |
| yoke | 0.8.4 | Unicode-3.0 | crates.io |
| yoke-derive | 0.8.4 | Unicode-3.0 | crates.io |
| zerocopy | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | crates.io |
| zerofrom | 0.1.8 | Unicode-3.0 | crates.io |
| zerofrom-derive | 0.1.8 | Unicode-3.0 | crates.io |
| zerotrie | 0.2.5 | Unicode-3.0 | crates.io |
| zerovec | 0.11.9 | Unicode-3.0 | crates.io |
| zerovec-derive | 0.11.7 | Unicode-3.0 | crates.io |
| zlib-rs | 0.6.9 | Zlib | crates.io |
| zmij | 1.0.23 | MIT | crates.io |

---

## 3. Native SDKs and binaries

Found by searching `E:\GTA\NonbigR`, `E:\GTA\NonbigR-work` (excluding `target/` and `.git/`) for the
DLL names the code loads. Sizes are bytes. Nothing was copied.

### 3.1 Found on disk

| Component | Path | Files (size) | Licence file present | Used by |
|---|---|---|---|---|
| NVIDIA Streamline + DLSS + DLSS-FG + Reflex | `E:\GTA\NonbigR-work\victory-nvidia\nvidia-sdk\Streamline\bin\x64\` (an older work tree, not `victory-nvidia4`) | `sl.interposer.dll` (652,928), `sl.common.dll` (843,904), `sl.dlss.dll` (422,016), `sl.dlss_g.dll` (637,056), `sl.reflex.dll` (388,736), `sl.pcl.dll` (360,064), `nvngx_dlss.dll` (58,956,912), `nvngx_dlssg.dll` (7,506,544) | `Streamline\license.txt` (NVIDIA, MIT-style header), `nvngx_dlss.license.txt`, `reflex.license.txt`, `nis.license.txt` | `victory-gpu/src/streamline.rs` (`VICTORY_STREAMLINE_DIR`, `:20`, `:53-55`); fetched by `scripts/get-nvidia-sdks.ps1` (file list `:19`) |
| AMD FidelityFX API PC DLLs | `E:\GTA\NonbigR-work\ffx-sdk\bin\` | `amd_fidelityfx_loader_dx12.dll` (39,184), `amd_fidelityfx_upscaler_dx12.dll` (57,664,272) | **No** licence file in `ffx-sdk\` (the headers in `ffx-sdk\include\` carry AMD's MIT text, e.g. `ffx_api.h:1-5`) | NonbigR's FidelityFX stand-in, `victory-hle/src/modules/ffx.rs` (`VICTORY_FFX_DIR`, `:233-237`) |
| AMD FidelityFX API headers | `E:\GTA\NonbigR-work\ffx-sdk\include\` | `ffx_api.h`, `ffx_api_dx12.h`, `ffx_api_types.h`, `ffx_upscale.h` | MIT header in each file | Reference for `ffx.rs` (THIRD_PARTY.md: "implement the API's entry points from the public headers") |
| AMD FSR 1 source | `E:\GTA\NonbigR-work\third-party-src\FidelityFX-FSR\` | `ffx-fsr\ffx_a.h`, `ffx_fsr1.h`, docs PDF, sample | `license.txt` (AMD, MIT) | Not referenced by any runtime `.rs` file found (*inferred*: reference only) |
| RenderDoc | `E:\GTA\NonbigR-work\renderdoc\` | `renderdoc.dll`, `renderdoc.pyd`, `renderdoccmd.exe` | none in that folder | Not referenced by runtime code (`grep renderdoc` found nothing); a debugging tool |
| `victory-tools.exe` | `E:\GTA\NonbigR-work\tools-bin\` | 1 file | - | Not traced |

### 3.2 Loaded by the code but not found in the trees

| Component | Where the code looks | Notes |
|---|---|---|
| DXC (`dxcompiler.dll`) | `VICTORY_DXC` (DLL or folder), beside the program, then `LoadLibrary` (`victory-gpu/src/hlsl.rs:200-237`) | Only for HLSL passes of our own (e.g. fallback paths); a DXC failure is logged (`hlsl.rs:51`, `:77`). Title shaders do not use DXC. |
| DXIL validator (`dxil.dll`) | `VICTORY_DXIL`, else the newest Windows SDK `bin\<ver>\x64\dxil.dll`, else `LoadLibrary` (`victory-shader/src/emit/validator.rs:1-6`) | Tests and offline batch only: "Translated shaders do not need it" (`validator.rs:2-3`); the container hash is computed by `emit/container.rs`. |
| D3D12 Agility SDK (`D3D12\D3D12Core.dll`) | Beside the runtime; version 614 exported (`apps/victory/src/main.rs:25-50`, `apps/victory/build.rs`) | Fetched on request from NuGet `Microsoft.Direct3D.D3D12` 1.614.1 by `scripts/get-d3d12.ps1` (`:2`, `:10`, SHA-256 pinned `:17`). |
| AMD FSR 3 frame generation | `amd_fidelityfx_loader_dx12.dll` + `amd_fidelityfx_framegeneration_dx12.dll` (`apps/victory/src/play.rs:51`; `victory-gpu/src/streamline/fsr.rs:11-41`, `VICTORY_FIDELITYFX_DIR`) | `ffx-sdk\bin` holds the upscaler DLL, not the frame-generation DLL. |
| DirectStorage (`dstorage.dll`, `dstoragecore.dll`) + `victory-dstorage-bridge.dll` | Beside the runtime executable, only with `VICTORY_DSTORAGE_IO=windows` (`victory-hle/src/modules/dstorage/native_dstorage.rs:1-2`, `:17-22`) | The bridge's C++ source is in the tree (`tools/native-dstorage-bridge/bridge.cpp`, built against DirectStorage SDK 1.4.0 per its README); no built bridge and no Microsoft DirectStorage DLLs were found. The README says "Do not deploy or enable until real-game parity ... are reviewed". The default path is the HLE's own Win32 reader. |
| MFG Unlocker (third-party mod) | `%LOCALAPPDATA%\victory\mfg-unlocker` (`apps/victory/src/play.rs:24-29`) | Downloaded only on request (`scripts/get-mfg-unlocker.ps1`). |

`%LOCALAPPDATA%` was not searched (outside the two trees named for this audit).

---

## 4. Third-party notices: present and missing

### 4.1 Present

| File | Covers |
|---|---|
| `NonbigR/LICENSE` | GPL-3.0 |
| `NonbigR/THIRD_PARTY.md` | VIctory (`victory-formats` git), victory-gta6, ZTRX PRs, VIctory-NVIDIA, foxhound, AMD FidelityFX API (MIT, headers), Poppins (OFL), egui/eframe, ureq, native-tls, sha2, windows-sys, image, serde; projects inspected but not used (XCL, OpenScarlett, Leonida) |
| `NonbigR/crates/nonbigr-launcher/assets/fonts/OFL-Poppins.txt` | Poppins and the derived NonbigR Display faces |
| `NonbigR/tools/vendor/README.md` | VIctory-NVIDIA download scripts (GPL-3.0-or-later) |
| `NonbigR/patches/victory-nvidia/README.md` | The runtime's lineage (VIctory-NVIDIA -> foxhound -> VIctory) |
| `victory-nvidia4/LICENSE` | GPL-3.0 |
| `victory-nvidia4/README.md` "Credits" (`:2176-2200`) | foxhound, VIctory, several forks, NVIDIA Streamline/DLSS/Reflex |
| `victory-nvidia4/docs/bcpack-third-party.md` | Xbox2Windows (MIT) BC2 tables and reconstruction in `victory-formats`; silicon-rans/Mandy lane scheduling |
| In-source credits | `victory-gpu/src/hwrt.rs:12-15` (Leslie-d-a/VIctory-NVIDIA-HWRT, dakisback2, GPL-3.0); `victory-gpu/src/ambient.rs:11-13` (Belobug, GPL-3.0-or-later); `victory-gpu/src/lib.rs:38-41` and `Cargo.toml` (HotScarlett, GPL-3.0; mimalloc MIT); `queue/behind.rs:4-5` (fxceless/victory-fork f85101b6) |

### 4.2 Missing or out of date (observed)

1. **`THIRD_PARTY.md` names an older runtime base.** It says NonbigR.exe carries VIctory-NVIDIA at
   `84bd61e2` with a 10-commit patch (`nonbigr-on-victory-nvidia-84bd61e2.patch`). The repository holds
   only `patches/victory-nvidia/nonbigr-on-victory-nvidia-5fabb46e.patch` and `COMMITS-5fabb46e.txt`
   (18 commits), and `patches/victory-nvidia/README.md` names `5fabb46e` as current. The branch
   `nonbigr/nvidia5` is now 37 commits past `5fabb46e` (`git log 5fabb46e..HEAD`), so the published
   patch does not contain the newer ports (#4337, #4347, #4535, #4693, #4757, #4759, #4775, #4837,
   #4144, #4576, the hwrt/reflect/perf2 merges and `f46009f8`).
2. **`THIRD_PARTY.md` contradicts itself on networking.** Its MFG Unlocker paragraph says "The
   launcher itself has no network code", while the launcher table lists ureq/native-tls for "the update
   check and the downloads" and `crates/nonbigr-launcher/src/net.rs:1` calls itself "The launcher's only
   network code".
3. **Runtime crate licences with notice requirements are not listed anywhere in NonbigR's notices**,
   although a NonbigR.exe built with `NONBIGR_RUNTIME_EXE` ships the runtime inside it:
   `opus-pure` (BSD-3-Clause: the notice must be reproduced in binary distributions), `mimalloc` /
   `libmimalloc-sys` (MIT, compiled C), `zlib-rs` (Zlib), `blake3`, `object`, `clap`, `tracing*`,
   `windows*`, `toml`, `serde`, `memchr`, `walkdir`, `tempfile`, `anyhow`, `thiserror`. The runtime's
   own README credits projects, not crates. There is no generated licence bundle (for example from
   `cargo about` or `cargo-bundle-licenses`) in either tree.
4. **Launcher crates not named in `THIRD_PARTY.md`:** the egui default fonts embedded by
   `epaint_default_fonts` (OFL-1.1 and Ubuntu Font Licence per its licence field), `BSL-1.0` crates
   (`clipboard-win`, `error-code`), `ISC` (`libloading`), `Unicode-3.0` ICU4X crates, `zlib-rs`,
   `glow`, `winit`-family crates. `THIRD_PARTY.md` lists the direct dependencies only.
5. **Third-party code in the runtime not listed in NonbigR's `THIRD_PARTY.md`:** Xbox2Windows (MIT,
   `docs/bcpack-third-party.md`), the HWRT port (Leslie-d-a, dakisback2), Belobug's ambient stand-in,
   HotScarlett, fxceless/victory-fork. They are credited inside the runtime tree (4.1) but not in the
   NonbigR repository that publishes the patch.
6. **AMD PC DLLs in `ffx-sdk\bin` have no licence file beside them** (the headers do). These are not
   redistributed by NonbigR (THIRD_PARTY.md: "the DLLs are not in this repository"); noted only for
   the work folder.
7. **DirectStorage:** if the native bridge is ever shipped, Microsoft's DirectStorage redistributable
   licence and the bridge itself would need notices; none exist yet (the feature is off and unshipped).

Not legal advice: these are observations of what files exist and what they say.
