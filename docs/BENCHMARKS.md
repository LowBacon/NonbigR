# Benchmarks

[← Performance](PERFORMANCE.md) · [Upstream comparison](LARPCITY_COMPARISON.md) · [Roadmap](OPTIMIZATION_ROADMAP.md)

Every figure here comes from a run log on the test PC and is named by its build. The details and
the logs' own lines are in [PERFORMANCE.md](PERFORMANCE.md); this page is the index.

## Test PC

| | |
|---|---|
| CPU | AMD Ryzen 7 5800X3D (8 cores, 16 threads) |
| GPU | NVIDIA GeForce RTX 4070 Ti 12 GB, driver 621.40 |
| RAM | 32 GB DDR4 |
| OS | Windows 11 Pro |
| Output | 2560x1440 in the runs of 12-07; since `b6144ea` the output fits the monitor. DLSS, Series X profile |

## In-game runs

| Date | Build | Settings | Kind | Median fps | Notes |
|---|---|---|---|---|---|
| 2026-12-07 | `c415aa5` | RT at the title's default, 60 cap | owner's play, 37 samples | 21.9 | Card 84-94 % busy: GPU-bound with RT on |
| 2026-12-07 | `c415aa5` | RT at its lowest | owner's play, 40 samples | 30.0 | Card 75 % busy; samples 26.5-31.8 at 4,000-5,300 draws |
| 2026-12-07 | 0.6.0 runtime | 1440p, DLSS balanced, RT shadows lowest, 60 cap | owner's play, 13.3 min | 32.9 | 30.0 at the 30 cap; [README](../README.md#where-it-stands) |
| 2026-12-08 | `19b8649` | DLSS frame generation 2x, 60 Hz monitor | 45 min standing in the world (nobody played) | 30.0 | No crash |
| 2026-12-08 | `f37bcd9` | as saved | `play-bench`, one run, hands off | 22.9 | 8,875 draws; p99 54.2 ms; longest 449.6 ms |
| 2026-12-08 | `ec1f632` | as saved | `play-bench`, one run, hands off | 26.75 | 6,722 draws; p99 48.6 ms; longest 79.5 ms |
| 2026-12-09 | `f37bcd9` + F7 removal | 30 cap, RT at its lowest, Kerosene loaded | owner's play, 40 min, 467 samples | 24.8 average | fps follows draws a frame: 29.5 under 2,000, 27.3 at 4-6k, 20.1 at 8-10k, 16.9 at 12-14k; the card 43-76 % busy throughout (CPU side); 1% low 10.1 fps; frames over 250 ms: 6 in the first minute, 3 later |

The two `play-bench` runs saw different scenes (32 % apart in draws): **no A/B figure** comes from
them. No run of `bf69300` or later yet.

## What limits the frame (from these runs and the 2026-12-08 profile)

- **RT at the title's default: the card.** 84-94 % busy; turning RT to its lowest gave about a
  quarter more fps at the same draw count.
- **RT at its lowest: the title's own threads.** The card 75 % busy, 12 of 16 CPU threads busy, the
  runtime's own work under a tenth of the CPU. The submitting thread mostly waits on the driver.
- **Spikes**: a first-met pipeline (left out with *draw later*), a world area loading, and any
  setting that makes the title rebuild its renderer (1-4 s, only when changed).

## Offline (no game)

| Date | Build | What | Result |
|---|---|---|---|
| 2026-12-09 | `3be1c81` | `cargo test --release --workspace` | 1232 passed, 0 failed, 56 ignored |
| 2026-12-09 | `b6ededf` | `cargo test --release --workspace` | 1232 passed, 0 failed, 56 ignored |
| 2026-12-09 | `b6ededf` | `translate --validate` with `NONBIGR_PAIRS` (host wave 32) | 25,694 of 25,694 validated: 25,623 alone, the 71 character effect mesh programs as linked pairs (156 of 156 pairs linked, validated and made into pipelines; 85 of 85 quad mask variants) |
| 2026-12-09 | `0762adb` | `cargo test --release --workspace` | 1228 passed, 0 failed, 56 ignored |
| 2026-12-09 | `0762adb` | `translate --validate` of the title's shaders (host wave 32) | 25,623 of 25,694 validated alone (vertex/pixel 14,247/14,247, compute 2,682/2,682, mesh 8,694/8,765) |
| 2026-12-09 | `c64912d` | `cargo test --release --workspace` | 1222 passed, 0 failed, 56 ignored |
| 2026-12-09 | `04ed925` | `cargo test --release --workspace` | 1214 passed, 0 failed, 56 ignored |
| 2026-12-09 | `826b283` | `cargo test --release --workspace` | 1163 passed, 0 failed, 54 ignored |
| 2026-12-08 | `0b5769d` | `cargo test --release --workspace` | 1115 passed, 0 failed, 52 ignored |
| 2026-12-08 | `c0d8e33` | `cargo test --release --workspace` | 1102 passed, 0 failed, 51 ignored |
| 2026-12-08 | `bf69300` | same | 1090 passed, 0 failed, 51 ignored |
| 2026-12-08 | `3d22e6a` | draw binding, heap pass | 2x to over 1,000x faster offline, same results by a randomized test |
| 2026-12-08 | `ec1f632` | reverb, AVX2 | 8 % faster at 8 partitions, 28 % at 32, 49 % at 64, bit-identical |

## How to compare two builds

`tools/play-bench.ps1` (see [PERFORMANCE.md](PERFORMANCE.md#measuring-a-setting-or-a-build-toolsplay-benchps1)):
each run starts from its own copy of a saved data folder, so the save and settings are the same.

1. Nobody at the PC: any input changes what is measured.
2. At least three runs of each build, alternating (A B A B A B), same settings and length.
3. Compare runs of similar draw counts; a run whose draws differ by more than about 10 % from the
   other build's saw another scene.
4. Report median fps, p99 frame time, frames over 50 and 100 ms, and the longest frame, per run.

The same rule holds for comparing against an upstream build: same game version, save, settings,
route and length.
