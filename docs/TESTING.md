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

## 3. Automated in-game bench

```bash
bash tools/bench.sh <label> <runtime exe> [play options...]     # one run
bash tools/sweep.sh <runtime exe> <configs file>                 # one run per line: <label> <options>
```

What a run does, with no one at the PC:

- **Starts the game** through `play`. It uses copies of the saves only, never the originals.
- **Presses Enter** every 4 s from the game's first frame until the world draws (1,000+ draws a
  frame). Keys are real key presses into the game's window, brought to the front
  (`tools/press.ps1`): the game reads keys only while its window has focus.
- **Walks a fixed route** (walk, turn, walk, turn), the same every run so runs compare.
- **Measures** `WORLD_SECONDS` (default 180) of world, saving a picture every 30 s, then closes the
  game.
- **Writes** `bench/runs/<label>-<time>/`:
  - `result.json` (machine-readable);
  - `summary.txt` (for people);
  - the console output, the keys pressed and the pictures.

What a run reports, read from the runtime's own log:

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
