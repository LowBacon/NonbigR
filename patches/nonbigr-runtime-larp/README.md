# NonbigR's runtime on larp

NonbigR's runtime is **larp renamed**. Since 2026-12-08 it is
[gamingwithhomie/larp](https://github.com/gamingwithhomie/larp) main at `37fa8a2` (2026-12-08;
GPL-3.0-or-later) plus 14 commits ([COMMITS-37fa8a2.txt](COMMITS-37fa8a2.txt)). Moved onto
newer larp twice on 2026-12-08: from `5fda31e` to `f288cf6` (180 larp commits), then to
`37fa8a2` (21 more: held queue waits keep their fence, ray-traced index buffers sized from every
block, a sampler record in a view heap read as a null view, a buffer view with no elements left
null, and other fixes).

| Commit | From | What |
|---|---|---|
| `4caf4ff` | [larp-amd](https://github.com/iceboerg00/larp-amd) `b2d5415` (from Zelbrad's VIda-LARP) | Even frame pacing, `NONBIGR_EVEN_PACING=1`: a frame begins at least one interval after the last and is never begun early to catch up; it uses the interval larp passes on from its next tick. Off in larp; on by default in NonbigR through its F1 row. |
| `1bb2dc3` | larp-amd `bcacee9` (from MrEikka's jaxe) | The performance panel (F3 / F9) gets CPU, RAM, GPU and session rows, ray tracing, the upscaler with its mode and resolution, and frame generation. |
| `b3e2837`, `b4f88e5` | NonbigR | Renamed by [tools/larp_to_nonbigr.py](../../tools/larp_to_nonbigr.py) (`nonbigr-runtime.exe`, `NONBIGR_*`, crates `nonbigr-*`; other projects' names and links kept), then by hand: `LARP_*` switches still read, default folders `%LOCALAPPDATA%\NonbigR\runtime-home\{cache,data}`, F1 opens the settings menu and F3 the panel (F10 / F9 still work), credits on top of the README. |
| `66f60ff` | NonbigR | 13 more F1 settings, taken at the next start: even frame pacing, pipeline wait per frame, HUD kept out of generated frames, compile threads, first-compile priority, keep drawn / world-load / every pipeline, prepare fade-in variants (Frames); streaming threads, kept texture levels (Memory); HDR10 (Display); mouse camera direct or as a stick (Controls). |
| `77b50a2` | NonbigR | `NONBIGR_PIPELINE_HOLD=0`: the game is not held at its first screen while the listed pipelines are made. The play folder's `options.ini` sets it with `wait_at_menu = no` (its default). |
| `706c70f` | NonbigR | A pace line once a minute while pipelines wait: how many were finished, the thread-seconds in the translator and in the driver ([measured](../../docs/PERFORMANCE.md): the driver takes 97 %). |
| `eed52cc`, `22b9bb1` | NonbigR | NonbigR's own look (F1 menu and F3 panel in graphite and mint, the window titled `NonbigR \| fps ms draws \| github.com/LowBacon/NonbigR`, fps coloured against 30). **Hold 30** was added and taken out of the menu after its measurement (2026-12-08, RTX 4070 Ti): each render-size step froze the picture 2.3-2.6 s and the smaller sizes did not raise the frame rate. |
| `8657cec` | NonbigR | The start line in play.log names NonbigR's runtime and where it is built from. |
| `cf24496` | NonbigR | Italian (added to larp later): NonbigR's 44 new rows in English until translated. |
| `33abbe9` | NonbigR | **Draw later** (`NONBIGR_PIPELINE_WAIT_MS=late`, F1 > Frames > Pipeline wait per frame): a draw whose graphics pipeline is met for the first time in play is left out until a worker has made it, and the frame goes on, instead of the frame holding 1-2 s for the compile (about ten such pipelines and four stalls over a second in each of the owner's sessions of 2026-12-08). Compute and bake pipelines still wait, and everything does while more than 64 pipelines are queued (a first start). The row's description, which said "off" skips draws, corrected in all eleven languages. |
| `fe5d60c` | NonbigR | The warm manifest (which lets a start pass over ~60,000 pipelines already on disk) no longer counts the frame cap, even pacing, the DLSS preset and paths, pad prompts and triggers, the data folder, the pipeline hold or Reflex in its identity: changing one in F1 or `options.ini` threw it away, and the next start described every pipeline again. Translator switches still count (tested). |
| `fbcdad9` | NonbigR | **F1 > Upscaling > DLSS model**: K (NonbigR's default), M (larp's) or L. Preset K runs 2-7 % faster than M on RTX 40 cards at the quality and balanced sizes in published tests (GameGPU on an RTX 4070 Ti, TechSpot, Wccftech), nearly as sharp there. And the menu's "draw later" now reaches the runtime. |

Apply: `git apply nonbigr-runtime-on-larp-37fa8a2.patch` in a checkout of larp `37fa8a2`
(`git diff --binary -M`, renames included).

## Why larp

The owner asked to merge NonbigR's runtime with the builds that reach 27-29 fps, larp among them.
The builds looked at, 2026-12-07 and 2026-12-08:

- **larp** main: the base. Its defaults (graphics heap fed to the card over the copy queue,
  hardware ray tracing, pooled textures, kept drawn pipelines) are what those builds run.
- **larp-amd** (iceboerg00, Bov3rs): most commits are AMD-only (FSR frame generation through
  AMD's swap chain, Anti-Lag 2, RDNA 2 shader paths) or already in larp main. The two above were
  taken. Its newer ultrawide output and decal fix (pull request 172) is for output sizes other
  than 16:9 only; not taken.
- **ReVictory-RDNA3** (VGLALALA): its speed-ups are already in larp main. No code taken.
- **Whiplash**, **El1xr**, **Grand-Theft-Ase-VI**, **Foxhound**: built on VIctory, a different
  code line from larp; their switches were read for ideas (pipeline stalls, memory trims), no
  code taken.

## Tests

On the test PC (RTX 4070 Ti, Rust 1.98.1), `cargo test --release --workspace` at `fbcdad9`
(2026-12-08): 1054 passed, 0 failed, 50 ignored (larp's GPU benchmarks and machine-specific
checks). Built with the user folder remapped (`--remap-path-prefix`): the program names no
user folder.

On the earlier base (`5fda31e`) the runtime was played on the test PC: median 30.0 fps at the
30 cap with the ray-traced shadows at their lowest, 32.9 at the 60 cap
([README](../../README.md#where-things-stand)). **The runtime on `37fa8a2` is not played
yet**; no figure is claimed for it.

## Playing it

[packaging/play](../../packaging/play/README.txt) and
[tools/assemble_play.py](../../tools/assemble_play.py) make a play folder: the runtime and its
replacement shaders from the build, DLSS / FSR / D3D12 copied from a larp FULL package (NonbigR
does not ship NVIDIA's or AMD's files), `Play-NonbigR.cmd`, `options.ini`; even pacing and the
rest are F1 settings.
