# NonbigR's runtime on larp

NonbigR's runtime is **larp renamed**. Since 2026-12-08 it is
[gamingwithhomie/larp](https://github.com/gamingwithhomie/larp) main at `f288cf6` (2026-12-07;
GPL-3.0-or-later; 180 commits newer than the earlier base `5fda31e`) plus 11 commits
([COMMITS-f288cf6.txt](COMMITS-f288cf6.txt)). The table names each commit by its hash on the
earlier base and, after the arrow, on `f288cf6`:

| Commit | From | What |
|---|---|---|
| `97ead4d` → `25f8b48` | [larp-amd](https://github.com/iceboerg00/larp-amd) `b2d5415` (from Zelbrad's VIda-LARP) | Even frame pacing, `NONBIGR_EVEN_PACING=1`: a frame begins at least one interval after the last and is never begun early to catch up. Off in larp; on by default in NonbigR through its F1 row (commit `8e8517a`). |
| `9518810` → `42df7ba` | larp-amd `bcacee9` (from MrEikka's jaxe) | The performance panel (F3 / F9) gets CPU, RAM, GPU and session rows, ray tracing, the upscaler with its mode and resolution, and frame generation. Ported onto larp's panel, which keeps its own sizes and widening. |
| `de6ab41` → `a1ed193` + `e5825cc` | NonbigR | Renamed by [tools/larp_to_nonbigr.py](../../tools/larp_to_nonbigr.py) (`nonbigr-runtime.exe`, `NONBIGR_*`, crates `nonbigr-*`; other projects' names and links kept). `LARP_*` switches still read. Default folders `%LOCALAPPDATA%\NonbigR\runtime-home\{cache,data}` (not the launcher's). F1 opens the settings menu and F3 the panel, as in NonbigR's earlier runtimes (F10 / F9 still work). Credits on top of the README. |
| `8e8517a` → `b806aa0` | NonbigR | 13 more F1 settings, taken at the next start: even frame pacing (on by default in NonbigR), pipeline wait per frame, HUD kept out of generated frames, compile threads, first-compile priority, keep drawn / world-load / every pipeline, prepare fade-in variants (Frames tab); streaming threads, kept texture levels (Memory); HDR10 (Display); mouse camera direct or as a stick (Controls). Labels and descriptions in all ten languages. |
| `d4eb3f5` → `6e79f25` | NonbigR | `NONBIGR_PIPELINE_HOLD=0`: the game is not held at its first screen while the listed pipelines are made; they are made beside it, and a draw whose pipeline is not made yet makes it on its own thread. The play folder's `options.ini` sets it with `wait_at_menu = no` (its default). Unset, larp's hold is kept. |
| `c415aa5` → `4c370f1` | NonbigR | A pace line once a minute while pipelines wait: how many were finished, and the thread-seconds in the translator and in the driver ([measured](../../docs/PERFORMANCE.md): the driver takes 97 %). |
| `a6080f5` → `da02a4a` | NonbigR | NonbigR's own look and **hold 30**. Upscaler mode `hold 30` (F1 > Upscaling > Upscaler mode, or `NONBIGR_UPSCALER_SCALE=hold 30`): the render size steps between 0.67 and 0.42 of the output by the 5 s frame report, down after two windows under 29 fps with the card 85 % busy or more, up after 40 s at the cap with the card under 65 % (each step is one of the game's frame resets; opt-in, not measured in game yet). Window title `NonbigR \| fps ms draws \| github.com/LowBacon/NonbigR`. F3 panel and F1 menu repainted: graphite and mint, NonbigR's name and the repo link, fps coloured against 30, the share of the last minute held at 30. |
| `390679f` → `b78a418` | NonbigR | Hold 30 taken out of the menu after its measurement (2026-12-08, RTX 4070 Ti): each render-size step froze the picture 2.3-2.6 s and the smaller sizes did not raise the frame rate (29.2 fps median at 0.50, 26.2 at 0.42, against 30.0 at 0.58). The controller stays in `dlss.rs`, unreachable. |
| `0f53f6a` | NonbigR | The start line in play.log names NonbigR's runtime and where it is built from. |
| `b1eb4e9` | NonbigR | Italian (added to larp after the earlier base): NonbigR's 44 new rows in English until translated; title NONBIGR. |

Apply: `git apply nonbigr-runtime-on-larp-f288cf6.patch` in a checkout of larp `f288cf6`
(`git diff --binary -M`, renames included). Moving onto `f288cf6` took three hand merges: even
pacing uses the frame interval larp now hands over from its next tick (larp `0e17413` removed
`clock_interval()`), F1 opens the menu beside larp's new per-window capture check, and the F1
menu's rows joined larp's newer locale rows.

## Why larp

The owner asked to merge NonbigR's runtime with the builds that reach 27-29 fps, larp among them.
The builds looked at, 2026-12-07:

- **larp** main: the base. Its defaults (graphics heap fed to the card over the copy queue,
  hardware ray tracing, pooled textures, kept drawn pipelines) are what those builds run.
- **larp-amd** (iceboerg00, Bov3rs): 85 commits not in larp main; most are AMD-only (FSR frame
  generation through AMD's swap chain, Anti-Lag 2, RDNA 2 shader paths) or already in larp
  main under other commits. The two above were taken.
- **ReVictory-RDNA3** (VGLALALA): larp v1.1.6 with its own launcher, overlay and cheats; its
  speed-ups (drawn pipelines kept, commit headroom counting the page file) are already in larp
  main. No code taken.
- **Whiplash** NVIDIA / AMD: built on VIctory, a different code line from larp (crates
  `victory-*`); merging means rewriting, not merging. No code taken.

## Tests

On the test PC (RTX 4070 Ti, Rust 1.98.1), `cargo test --release --workspace` at `b1eb4e9`
(2026-12-08): 1025 passed, 0 failed, 49 ignored (larp's GPU benchmarks and machine-specific
checks). Built with the user folder remapped (`--remap-path-prefix`): the program names no
user folder.

On the earlier base (`390679f`) the runtime was played on the test PC: median 30.0 fps at the
30 cap with the ray-traced shadows at their lowest, 32.9 at the 60 cap
([README](../../README.md#where-things-stand-2026-12-08)). **The runtime on `f288cf6` is not
played yet**; no figure is claimed for it.

## Playing it

[packaging/play](../../packaging/play/README.txt) and
[tools/assemble_play.py](../../tools/assemble_play.py) make a play folder: the runtime and its
replacement shaders from the build, DLSS / FSR / D3D12 copied from a larp FULL package (NonbigR
does not ship NVIDIA's or AMD's files), `Play-NonbigR.cmd`, `options.ini` (60 fps cap); even pacing and the rest are F1 settings.
