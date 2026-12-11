# VODKA and NonbigR: what each does, what we took, what we measured

VODKA ([github.com/skuza-oss/vodka](https://github.com/skuza-oss/vodka), by skuza, GPL-3.0-or-later)
and NonbigR's runtime both start from the same upstream commit, larp `06c7b85`. Both are
GPL-3.0-or-later, so code moves between them with its notices and credit. This page compares
the two as of VODKA v0.5.5 (2026-12-11) and NonbigR runtime branch `nonbigr/runtime7`.

## The two test PCs are limited by different parts

| | VODKA's published benchmark | NonbigR's test PC |
|---|---|---|
| CPU | Ryzen 5 7600 (6 cores) | Ryzen 7 5800X3D (8 cores) |
| Card | RTX 3070 8 GB | RTX 4070 Ti 12 GB |
| Output | 1920x1080, DLSS Quality, Series S preset | 2560x1440, DLSS Performance, Series X preset with our rows |
| City median (native frames) | 30.4 fps (v0.4.0) | 33.4 fps (2026-12-11, runtime `556f726`) |
| Heaviest band | 29.8 fps at 8,400-9,100 draws | 28.5 fps at 8,000-10,000 draws; 27.6 at 10,000+ |
| CPU preparation a frame | 3.9 ms (v0.4.0) | 7.4 ms median, 10.1 ms at 8,000+ draws |
| Card busy | not published | 87 % median, 88 % at 8,000+ draws |
| Card memory over budget | 8 GB card, VRAM shields | never in 55 min (was 34 % of samples with raised settings) |

VODKA's runs are CPU-limited (6 cores, 1080p, low preset), and most of its work is CPU
preparation. NonbigR's runs are card-limited: the card is busy 87-88 % of the time and the CPU
prepares a frame in a quarter of it. So VODKA's CPU work helps us less than its numbers
suggest, and its GPU work (shaders, ray tracing) counts most. None of VODKA's numbers were
reproduced on its hardware here: we do not have that PC. Every number in the right column is
from this project's own logs (`tools/frame_report.py`), native frames, before frame generation.

## Per area

| Area | VODKA | NonbigR | Taken? |
|---|---|---|---|
| Hand-written replacement shaders | 21 more native HLSL 6.6 programs (depth of field, foliage G-buffer, terrain, deferred PBR, GI, MaterialMasks, clouds, hair, ped meshes, tiled light rects); `shaders/replace/`, commits `ebe88c9c`, `491d1312`, `7cc09805`, `5ffa8f60` | had none of the 21; all 21 run in our game (each in `created-pipelines.bin`) | **Yes**, `d905783`. Its retired foliage mesh programs are not taken. A replacement that does not fit our binding interface is refused at its first bind and the translation runs. |
| Ray-traced pass counters | removed from release (`d582f18f`) | counted at 72 sites in every build | **Yes**, our own version: counted only in diagnostics builds (`66847a1`) |
| Ray queries, triangles only | `RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES` (`d582f18f`) | missing on 254 queries | **Yes**, same commit |
| Alias pool overlap (water halos) | bounded to common console bytes (`poolheap.rs`, after larpcity #1816) | unbounded | **Yes**, `420f666` |
| Alias pool residency | heaps at `D3D12_RESIDENCY_PRIORITY_HIGH` (`poolheap.rs`, after larpcity #3789/#4650) | default priority | **Yes**, same commit |
| Fat LTO | reported with PGO, CPU prep halved (v0.3.0) | thin LTO | **Yes**, without PGO (`af83cb8`), to be measured alone |
| PGO | reported | none | Not yet: needs a recorded profile run of the game. |
| x86-64-v3 | not used | not used | Not taken: the release package must run on older CPUs. |
| Async compute lists, graphics-only states (#206, `0x887A0006`) | fixed in v0.5.3 | does not apply: every host list is a direct list (`queues.rs`, `COMPUTE_TYPE`) | No need |
| Red smoke shader bug (`narrow_guarded_selects`) | its own optimizer pass, fixed in v0.5.5 | we have no such pass | No need |
| DXIL optimizer passes (INT_RANGE, FAST_FP, guarded select elimination, -13,959 instructions) | `crates/larp-shader/src/emit/bitcode/opt.rs` | not present | Not yet: these caused VODKA's red smoke and water foam bugs, and change every translated program (a full retranslation). Each needs its own measured run. |
| Command-list coalescing (152 to 78 lists a frame), sharded hot maps, cached DispatchMesh List7, lock-free recording, sendprep, placeline, cullfirst, drivercache, LiveSlab | `host.rs`, `draw.rs`, `cardmem.rs`, `cullfirst.rs`, `drivercache.rs`, `rt.rs` | partly (List7 paths, heapfeed, ownedslab, mimalloc exist here) | Not yet: CPU-side, and our frames are card-limited. Worth it only after the card-side work, measured one at a time. |
| F9 performance HUD | `heap_events.rs`, `hooks.rs` | no in-game HUD of this kind; the log records fps, card busy, CPU preparation, draws and card memory every few seconds (`tools/frame_report.py` reads them), and `card_times = yes` in `options.ini` (`NONBIGR_CARD_TIMES`, `cardzones.rs`) sums the card's time by what ran | The log covers the measuring; `card_times` is how to find the pass that limits a frame. A HUD is not taken. |
| Offline shader prewarming (`prepare-shaders`) | yes | the shader pack plus kept pipelines | Not needed for fps. |

## Measured results

None of the taken items is measured in game yet. The next play session on `nonbigr/runtime7`
gives fps by draw band against the 2026-12-11 session on `556f726` (same settings), and
`shader replaced` / `shader replacement refused` lines show which of the 21 programs run.
A change that does not help is reverted on its own: each is a separate commit.

Not taken from the 2026-12-10 work: runtime `0215d1e` hung the card (`0x887A0006`) nine
minutes into play, with no device-removed data to say where. `nonbigr/runtime7` starts from
`556f726` instead and takes from that work only the ray tracing shader change, which removes
work and cannot wait on anything.
