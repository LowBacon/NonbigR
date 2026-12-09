# Testing NonbigR

Three kinds of checks, from cheapest to most real:

1. **Unit and integration tests**: no game files, no game run.
2. **The shader census**: every shader program in your copy of the game, translated and checked by
   Microsoft's DXIL validator, without starting the game.
3. **The automated in-game bench**: the game itself, started, driven and closed with nobody at the
   keyboard; fps and frame times read from the runtime's own log.

A result is only written into `docs/progress.json` or the README once one of these has produced it.
Untested is marked untested.

## 1. Tests

| Suite | Where | Command |
|---|---|---|
| Launcher and tools | this repository | `cargo test --workspace` |
| Runtime: shader translator | runtime checkout | `cargo test --release -p victory-shader --lib` |
| Runtime: GPU layer | runtime checkout | `cargo test --release -p victory-gpu --lib` |
| Runtime: HLE, loader, app | runtime checkout | `cargo test --release -p victory-hle -p victory-loader -p victory` |
| Graphics checks | this repository | `cargo test -p nonbigr-gfxdiag` (`NONBIGR_ADAPTER=hw` for your card, WARP otherwise) |

The runtime checkout is VIctory-NVIDIA with `patches/victory-nvidia/*.patch` applied (see
[patches/victory-nvidia/README.md](../patches/victory-nvidia/README.md)). Tests marked `#[ignore]`
need game files or measure the machine; they are run on purpose, not by default.

Every fixed bug gets a test that fails without the fix. Example: the translator's
`mask_number_join_tests` reproduces the last refused shader's pattern and fails with the same
refusal when the fix is taken out.

## 2. Shader census

From the runtime checkout's build, with your game folder:

```powershell
$env:VICTORY_HOST_WAVE = "32"; $env:VICTORY_VIEW_LIMIT = "999999"; $env:VICTORY_MESH_LINK = "1"; $env:VICTORY_LOG = "warn"
.\victory.exe translate --validate --list --jobs 8 "<game folder>\shaders.rpf"
```

The summary block counts programs translated, structured, resource-tracked and emitted as DXIL,
and how many of those Microsoft's validator (`dxil.dll`) accepts. One line per program names any
refusal with its reason and the instruction offset.

To look at one program: `VICTORY_TRANSLATE_ONLY=<hash>` translates only it (seconds instead of
minutes), and the ignored test `disassemble_chosen_shaders` (`VICTORY_TEST_SHADERS=<shaders.rpf>
VICTORY_TEST_ONLY=<hash>`) prints its machine code.

What the census does not prove: that a translated program draws what the console draws. That is
checked in game, and the README says which programs have been seen working there.

## 3. In-game bench

```powershell
powershell -File tools\play-bench.ps1 -Label base -Trials 2 -Yes
powershell -File tools\play-bench.ps1 -Label odd075 -Set object_detail_distance=0.75 -Trials 2 -Yes
```

NonbigR presses no keys in the game. The bench starts the game from the play folder with its own
copy of the data folder; the person at the PC takes it from the start screen into the world, and
the measurement starts once the world is drawn (2,000+ draws a frame). The earlier hands-free bench
(`tools/bench.sh`, `tools/sweep.sh`), which pressed Enter and walked a route with real key presses
(`tools/press.ps1`), was removed on 2026-12-10 at the owner's request. Any play log can be read
afterwards with `tools/frame_report.py`.

What the earlier bench reported, read from the runtime's own log:

- **Status**:
  - `complete`: the whole measurement was taken and the bench closed the game;
  - `crashed`: the runtime reported a GPU failure, device removal or panic;
  - `ended`: the game went away without a failure line;
  - `no-world`: no world within 20 minutes of the game's first frame.
- **The process's exit code.**
- **Timings**: loading time and world seconds.
- **fps** (the runtime prints one average per 5 s): median, mean, p10, the slowest interval, and the intervals below 30.
- **Frame breakdown medians**: preparing, copies, textures, GPU time, copy-back, draws.
- **Frame times**: median, p99, the longest, and the frames over 50 ms and 100 ms.
- **Memory**: the most memory committed and the most video memory in use.

A run's log is the one the runtime names on its first output line, so a log from another run is
never read. A missing value is left empty, never filled in.

`DATA_DIR=<folder>` runs another save folder. An empty one starts a new game from the beginning,
with its opening cutscenes.
