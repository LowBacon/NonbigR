# Reverse engineering in NonbigR

[← README](../README.md) · [Testing](TESTING.md) · [Known issues](KNOWN_ISSUES.md) · [Findings](findings/)

How NonbigR finds out what the console build expects and why the runtime gets it wrong, without guessing.
The method is adapted from the agent skills of
[Universal Modder](https://github.com/rehan-remade/universal-modder) (see [Credits](#credits)) and changed
for a compatibility runtime: we never change the game, we change the runtime until the game's own code
behaves on Windows as it does on the console.

**What NonbigR is, for this page:** the user's own, legitimately acquired Xbox Series build of the game,
run on Windows by a Rust runtime (a fork of VIctory-NVIDIA) that has four layers:

| Layer | Crates | What can be wrong there |
|---|---|---|
| PE loader | `victory-pe`, `victory-loader` | sections, imports, TLS, relocations, threads, memory views |
| HLE of the console OS libraries | `victory-hle` | an import's contract (arguments, return codes, timing, threading, memory) |
| GPU command stream → D3D12 | `victory-gpu` | packets, resource states, copies, descriptors, heaps, queues, sync, memory coherence |
| RDNA2 (GFX10) shaders → DXIL | `victory-shader` | instruction semantics, wave64 on 32-lane hardware, scalar/vector memory, refused patterns |

Plus the host itself: the D3D12 runtime, the driver and the GPU.

## 1. What carries over from modding, and what does not

| Universal Modder technique | For NonbigR | Why |
|---|---|---|
| Search notes before starting (knowledge base first) | **Yes** | Our notes are `docs/KNOWN_ISSUES.md`, `docs/KNOWN_FAILURES.md`, `docs/findings/`, the upstream issues and the runtime's `AGENTS.md`. Most problems were seen before. |
| A journal kept during the work (`MODLOG.md`) | **Yes** | A dated entry in `docs/findings/` (template in section 4). What is not written down is lost at the next context compaction. |
| Recon: fingerprint first, write the plan | **Yes, changed** | We fingerprint the *failure* (which layer, which frame, which shader hash, which command), not the engine. |
| "Read the real thing, don't guess" | **Yes, central** | The spec is the runtime's source, its logs, the debug layer's message, a GPU capture, the ISA manual. A belief about the console is a hypothesis until one of those says so. |
| Oracles: a mechanical right/wrong after every change | **Yes, central** | Unit test that fails without the fix, DXIL validator census, synthetic GPU test, in-game bench, in-run A/B (section 3). |
| Round trip for a format | **Yes** | Texture formats, shader binaries, packets: decode → encode → decode, or translate → validate → run against a reference result. |
| Trace replay | **Yes** | Record what the title asked for (packets, read-backs) and replay it against the runtime's answer offline. |
| Prove the oracle can fail | **Yes** | Take the fix out; the test must fail. A frozen screenshot or a stale log can "pass" anything. |
| Circuit breaker (about 3 identical failures, then change approach) | **Yes** | Same rule for bench runs and for a translator refusal that does not move. |
| Measure noise before claiming a gain | **Yes** | Two baselines on the frozen save read 20.5 / 19.7 fps: under ~1 fps is noise. |
| Archive-aware web research, sources dated, credibility ranked | **Yes** | Public docs, upstream issues and PRs, driver release notes. Never leaked SDKs (section 6). |
| Game automation (launch, screenshots, PID kills) | **Yes, limited** | `tools/play-bench.ps1`, `tools/shot.ps1`, only when the user allows a run; never while they use the PC. No key presses: the key-pressing tools were removed on 2026-12-10 at the owner's request. |
| Field notes shared publicly | **Yes, own repo** | Findings go into this repository in our own words; nothing from the game is quoted. |
| Decompilers (Ghidra) | **Limited** | Offline, on a copy, to learn an import's contract or what a code path expects. Never to patch the title (section 6). |
| Memory scanning (Cheat Engine, "find what writes"), trainers | **No** | We do not change game state or values. A value in the title's memory is evidence only, read through our own runtime's logging. |
| Code injection, proxy DLLs, detours into the game, AOB signatures | **No** | The runtime *is* the host; it needs no hook into the game. Fixes go into the runtime's general behaviour, not into per-title byte patches. |
| Asset extraction, format writers, new content | **No** | We add no content and ship no game data. Format knowledge is used only to translate at run time. |
| Showcase videos, publishing mods | **No** | Screenshots stay local evidence; nothing derived from the game is published. |
| Reimplementing / decompiling the game | **No** | Out of scope and out of bounds: the title's code runs as is. |

The question changes from "where do I hook?" to "what did the console do here that the runtime does
not?". Every method below serves that question.

## 2. The method

Each step leaves something written. A step with no evidence is not done.

### 0. Search first
- `docs/KNOWN_ISSUES.md`, `docs/KNOWN_FAILURES.md`, `docs/ROOT_CAUSE_ANALYSIS.md`, `docs/findings/`.
- The upstream issues and pull requests (open **and** closed), as the runtime's `AGENTS.md` asks.
- The exact log text, in quotes. A note from another build is a hint: re-check it on ours.

### 1. Place the failure in a layer
Write down the symptom exactly (log line, HRESULT, frame number, seconds into the world, save used), then
narrow it:
- **Ends or hangs:** the last log lines, `VICTORY_STACKS` / `VICTORY_STACKS_AT_KILL`, a minidump.
  `DXGI_ERROR_DEVICE_HUNG`/`REMOVED` points at the GPU layer or a shader; a command list that does not
  close points at the GPU layer (`VICTORY_D3D12_DEBUG=1` names the command).
- **Wrong picture:** `VICTORY_CAPTURE*` frames and `VICTORY_DUMP_TARGETS`, then a GPU capture: which pass,
  which draw, which shader hash. Dropped draws and refused shaders are counted in the log
  (`tools/victory_logstats.py`).
- **Slow:** where the frame's time goes, per thread (`VICTORY_PROFILE`, WPR), before any idea of a fix.
- **Stale or garbled data:** memory coherence between the title's memory and the card's copies
  (`VICTORY_REFRESH_CHECK=1`).

### 2. Read the source of truth
In this order: the runtime's code for that path; the log; the D3D12 debug layer; a GPU capture; the public
specification (AMD's RDNA2 ISA manual for an instruction, Microsoft's D3D12 and DXIL docs for the host
side). Only then, if the question is about what the title expects of an import, read the title's code
offline (section 6). Record exact names: shader hashes, packet types, import names, formats, HRESULTs.

### 3. One hypothesis, written down
"The title copies BC3 bytes into a BC7 texture; the console copies bytes, D3D12 refuses copies between
format families." State what observation would prove it wrong.

### 4. Build the smallest oracle that can say yes or no
Prefer the cheapest oracle that catches the mistake (section 3). A shader bug becomes a translator unit
test with the refused pattern; a GPU behaviour becomes a synthetic test in `nonbigr-gfxdiag` (WARP and the
user's card); only then the game.

### 5. Change one thing
One switch, one fix, one build. Compare in the same run (`VICTORY_AB`) or against a same-session baseline on
the frozen save, two runs if possible. Never judge the first run after a translator change (it warms
pipelines and stutters).

### 6. Verify in the game, then prove the check could fail
The bench on the frozen save (when the user allows a run). Take the fix out once: the test that went green
must go red. Say what the check did **not** cover (one run, one save, one card).

### 7. Record
A findings entry (section 4); a row in `KNOWN_ISSUES.md`; a test that stays. Dead ends are recorded too,
with the measurement that killed them ("Rejected fixes" in `KNOWN_FAILURES.md`).

**Circuit breaker:** after about three identical failures (same refusal, same hang, same crash frame), stop,
write what is known and change approach: another layer, another tool, or ask the user.

## 3. Oracles we have

| Oracle | Catches | Where |
|---|---|---|
| Unit test that fails without the fix | translator and GPU-layer regressions | `cargo test -p victory-shader` / `-p victory-gpu` (runtime checkout) |
| DXIL validator census | shaders that translate wrongly or not at all (25,694 programs, no game run) | `docs/TESTING.md` §2 |
| Synthetic GPU tests | what the host GPU and driver really do (wave width, indirect counts, heap limits) | `crates/nonbigr-gfxdiag`, `NONBIGR_ADAPTER=hw` or WARP |
| D3D12 debug layer / GPU-based validation | illegal commands, state hazards, bad descriptor indices | `VICTORY_D3D12_DEBUG=1`, `VICTORY_D3D12_GBV=1` (diagnostics builds) |
| Captured frames you look at | wrong or missing passes, black or white frames | `VICTORY_CAPTURE*`, `tools/shot.ps1` (check two captures differ: a frozen capture passes anything) |
| Bench on a copy of the save (the player starts the game) | fps, frame times, stutters, crashes | `tools/play-bench.ps1`, `tools/frame_report.py`, `tools/hitch_causes.py` |
| In-run A/B | small speed changes run-to-run noise would hide | `VICTORY_AB`, `tools/ab_report.py` |
| Sampling profile | which function holds a thread | `VICTORY_PROFILE`, `tools/profile_report.py` |

## 4. Findings entry template

One file per finding: `docs/findings/YYYY-MM-DD-short-name.md`. Our own words only: no decompiled code,
no game data, no shader disassembly beyond the few instructions needed to name a pattern.

```markdown
# <What happens, in plain words>

Status: <observed once | reproduced | cause confirmed | fixed | rejected> · Date: YYYY-MM-DD

| Field | Value |
|---|---|
| Component | <loader / HLE: <module> / GPU: <area> / shader translator / host driver> |
| Version / commit | runtime <sha> + NonbigR patch <name>; NonbigR <sha>; game build <version> |
| Host | <GPU, driver version, Windows build> |
| Source file | <crate/src/path.rs> |
| Function / structure | <fn or type in the runtime>; title side: <import name, packet type, shader hash> |
| Confidence | <Seen | Logged | Measured | Indicative | Offline> + <low / medium / high> |

## Evidence
What was observed, with where it is: log lines (quoted, short), debug-layer message, capture, profile,
test output. Each item says which kind of evidence it is (KNOWN_ISSUES.md: Seen, Logged, Measured,
Indicative, Offline).

## Reproduction
The shortest path: build features, switches, save (frozen copy), seconds into the world, or the test /
`nonbigr-gfxdiag` check that shows it without the game.

## Expected vs observed
- Expected (console behaviour, and the source for that belief: ISA manual section, public doc, measurement):
- Observed on the runtime:

## Cause
What it really is, or "not confirmed" and the leading hypothesis with what would disprove it.

## Limitations
What was not checked: runs, saves, cards, other scenes; what the oracle cannot see.

## Related fixes
Commits, patches, tests, issues upstream; rejected attempts with the measurement that rejected them.
```

## 5. Tool matrix

Every external tool here is used **offline**, on the user's own PC, against our own runtime process or its
outputs, and only when the user allows a game run (they often use the PC). Captures and dumps hold the
game's textures, shaders and memory: they stay on the user's disk, outside every repository, and are never
shared.

| Tool | The question it answers | Notes |
|---|---|---|
| **`VICTORY_PROFILE`** (our sampler) | Which function inside the runtime (or which wait in `ntdll`) holds the busiest threads between two times? | `from,to,ms,file`; seconds from process start, so a run that warms pipelines first can miss the world. Feature `profile` keeps the release translator and preload. Summarize with `tools/profile_report.py` (symbols from the build's PDB). Don't name the output `prof.txt` when a bench label could overwrite it. |
| **`VICTORY_AB`** (in-run A/B) | Does this switch make the same scene faster or slower, beyond noise? | `seconds,SWITCH[,SWITCH..]`, up to 8; all on/off combinations in turn, each phase's frame times logged (first second dropped). Diagnostics or `--features ab` builds. `tools/ab_report.py`. |
| **`VICTORY_D3D12_DEBUG`** | Which D3D12 command is illegal, and why (format family, state, heap)? | Debug layer messages in the log and in GPU error reports; `VICTORY_D3D12_GBV=1` adds GPU-based validation. Needs the Windows graphics tools. Does not change the preload key. Found the BC3→BC7 copy that ended the game. |
| **`VICTORY_REFRESH_CHECK`** | Does the card read stale bytes because title memory changed with no notice (another view of the pages)? | Samples 256 bytes per 64 KiB block after each trusted refresh; a block that differs three times in a row is reported with the copy and address. Costs about 100 ms a frame: diagnosis only. |
| `VICTORY_CAPTURE*`, `VICTORY_DUMP_TARGETS` | What reached the screen, and what each pass of a chosen frame wrote? | PNGs of chosen frames and their render targets; `VICTORY_CAPTURE_WORLD_SECONDS` hits the same moment every run. |
| `VICTORY_STACKS`, `VICTORY_STACKS_AT_KILL` | Where is every thread at a given time, or when the watchdog ends a hang? | For hangs and waits. |
| **PIX on Windows** | GPU capture: every D3D12 call of a frame, resource states, descriptors, shader inputs and outputs. Timing capture: GPU and CPU timelines, queue overlap, per-pass GPU time. | First choice for D3D12. Captures of the full game frame can be large; start from a frame chosen by `VICTORY_CAPTURE`. |
| **Nsight Graphics** | GPU Trace: why a pass is slow on the NVIDIA card (occupancy, memory, units). Aftermath GPU crash dumps: which shader and what state at a device removal. | NVIDIA-specific; best for `DEVICE_HUNG`/`REMOVED` and for wave64-on-32-lane questions. |
| **RenderDoc** | A second view of one frame: draw list, pipeline state, textures, pixel history ("what wrote this pixel?"). | Check its release notes for D3D12 features the title uses (mesh shaders, ray tracing) before relying on it; fall back to PIX. |
| **WPR / WPA** | System-wide: why a thread waits (who readied it, context switches), file and paging I/O, DPCs, GPU queue activity across processes. | Complements `VICTORY_PROFILE` when the time is outside our code (driver, kernel, other processes). Record short windows; traces are big. |
| **WinDbg** | Post-mortem: a minidump of `victory.exe`; the faulting thread, its stack, the runtime's state. | Runtime symbols from the build's PDB. Offline only. |
| **x64dbg** | Live: a breakpoint in the runtime's own code to watch an HLE call's arguments and return. | Only on our runtime process, offline, with the user's OK; prefer logging in the runtime. Bind any debugger server to 127.0.0.1. |
| **Ghidra** | What an import's caller does with its result; what a code path expects (a structure's size, a return code). | On a **copy** of a file that is already plain, readable PE, kept outside every repository; the database and any notes with addresses stay local. See section 6. |
| AMD RDNA2 ISA manual, D3D12 / DXIL specifications | What an instruction or a host API is defined to do. | Public documents: the primary source for "expected". |

## 6. Safety boundaries

These come before any technique on this page.

- **Ownership:** only the user's own, legitimately acquired copy of the game.
- **No bypasses:** never bypass, remove, weaken or study-to-circumvent DRM, encryption, licensing,
  ownership checks or anti-cheat. If a file is encrypted or packed, stop; we do not decrypt it and do not
  look for keys or tools that would. The runtime implements the console OS's documented-by-behaviour
  contracts; it does not fake a licence.
- **No redistribution:** no game files, extracted assets, shader binaries or disassembly listings, memory
  dumps, GPU captures, decompiled code, or retail addresses baked into shipped code. Findings describe
  behaviour in our own words and name only the runtime's symbols, import names and shader hashes.
- **No leaked material:** no leaked SDKs, headers, builds or documentation (the console SDK is not public).
  Public sources only: AMD's ISA manuals, Microsoft's public D3D12/DXIL docs, upstream code under its
  licence.
- **The game folder is read-only.** Analysis works on copies elsewhere. Nothing is ever written into the
  game folder.
- **Saves:** the user's original saves are never touched; tests run on copies (the frozen bench save,
  copied fresh each run). Backups exist before any run that could write a save.
- **Offline only:** no network play, no online services, while the runtime or any tool is attached.
- **The user's machine:** no game run, build or input automation while the user is at the PC unless they
  said so; kill processes by exact PID; leave no debugger, server or hook behind.
- **Fix the runtime, not the game:** no in-memory patches of the title's code, no trainers, no memory
  editing. A title-specific behaviour is handled as a general rule in the runtime, with its evidence.

## Credits

The method on this page (search notes first, a running journal, read the real thing, oracles after every
change, round trips and trace replays, proving a check can fail, the circuit breaker, dated and ranked
sources, field notes with exact versions) is adapted from the skills of
**[Universal Modder](https://github.com/rehan-remade/universal-modder)** by Rehan and the universal-modder
contributors, MIT License (Copyright (c) 2026), as read at commit `a34eae75732d` (2026-11-19): the skills
`mod-any-game`, `game-recon`, `game-research-websearch`, `reverse-engineering`, `game-automation` and
`share-field-notes`, with their references (`safety.md`, `native.md`, `case-studies.md`,
`compatibility.md`) and the knowledge-base note on oracles. The text here is our own; no code was taken.
