# Architecture

[← README](../README.md) · [Performance architecture](PERFORMANCE_ARCHITECTURE.md) ·
[Benchmarks](BENCHMARKS.md) · [Roadmap](OPTIMIZATION_ROADMAP.md)

How NonbigR is put together, 2026-12-08. The detailed walk through a frame, with measured costs,
is [PERFORMANCE_ARCHITECTURE.md](PERFORMANCE_ARCHITECTURE.md) (written for an earlier runtime: the
stages are the same, the module names now start `nonbigr-`).

## This repository

| Part | What it is |
|---|---|
| `patches/nonbigr-runtime-current/` | The runtime's source as a patch on its upstream base (`BASE.txt`), its commits (`COMMITS.txt`) and what each does. |
| `packaging/play/` | What the portable ZIP holds besides the runtime: `Play-NonbigR.cmd`, `HOW-TO-PLAY.txt`, licences, notices. |
| `tools/` | `assemble_play.py` (builds the ZIP), `play-bench.ps1` (hands-off benchmark), the progress board scripts. |
| `docs/` | Status, performance, benchmarks, findings. `progress.json` is the source of the progress board. |

The game is never in the repository or the ZIP: the player points the runtime at their own copy.

## The runtime (`patches/nonbigr-runtime-current`)

| Crate | Role |
|---|---|
| `nonbigr-runtime` (app) | Starts the title, its hooks, the F1 menu, the settings file. |
| `nonbigr-hle` | The console APIs the title calls, on Windows: memory, threads, files, DirectStorage, audio (APU, DSP), input, saves. |
| `nonbigr-gpu` | The console's D3D12 on the PC's: command lists, descriptor heaps, the fed heap, copies of title memory, textures, pipelines, ray tracing, present, DLSS / FSR. |
| `nonbigr-shader` | Translates the console's shader programs to DXIL. |
| `nonbigr-loader` | Runs the title's original x86-64 code natively, inside the runtime's process. |
| `nonbigr-game` | What is specific to this title: its container formats and build. |
| `nonbigr-pipeline` | Offline conversion of the player's game data into host formats. |
| `nonbigr-formats`, `nonbigr-pe`, `nonbigr-core`, `nonbigr-tracy` | Platform data formats (textures, detiling), read-only PE analysis, shared plumbing, the profiler hook. |

Pipelines made on the card, their blobs on disk and the warm manifest that lets a start pass over
made pipelines are in `nonbigr-gpu/src/pipeline/` (`make.rs`, `blobs.rs`, `manifest.rs`).

## A frame, short

1. The title's threads record command lists through the runtime's D3D12 (`nonbigr-gpu/src/draw.rs`):
   per draw, descriptor tables are resolved and bound; heap writes go through the fed heap
   (`heapfeed.rs`, now sharded).
2. The submitting thread (`host.rs`) brings title memory the GPU reads up to date, refreshes
   textures, and sends the lists to the card.
3. A pipeline met for the first time is made by background workers; with *draw later* its draws are
   left out until it is made, instead of the frame waiting.
4. Copy-back brings what the GPU wrote back into title memory for the title's threads that read it.
5. Present: DLSS / FSR, frame generation, pacing, the frame cap.

Audio: the title's Opus decode and reverb now run on the runtime's own worker threads
(`nonbigr-hle/src/modules/apu.rs`, `dsp.rs`), returning results through the API's "pending" answers.
