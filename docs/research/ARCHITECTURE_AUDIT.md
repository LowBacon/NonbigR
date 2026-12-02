# Architecture audit

Audit date: 2026-12-02. Read-only: nothing was built, run or tested for this audit.

| Repository | Path | Commit audited |
|---|---|---|
| Launcher (NonbigR) | `E:\GTA\NonbigR` | `9324793` (main) |
| Runtime (fork of trustno1-coder/VIctory-NVIDIA at `5fabb46e`) | `E:\GTA\NonbigR-work\victory-nvidia4` | branch `nonbigr/nvidia5`; read at `62df24f1`, then `f46009f8` landed during the audit (it changes only `crates/victory-gpu/src/draw.rs`; the `draw.rs` lines below were re-read after it) |

**How to read this.** Every `file:line` was read in the source. Behaviour stated without a citation, or
marked *inferred*, was not traced to the line that does it. Paths in the runtime are relative to
`victory-nvidia4/`; paths in the launcher to `NonbigR/`. Line counts are `wc -l` of every `.rs` file
under the crate's `src/` (in-file `#[cfg(test)]` modules included; `*_tests.rs` files are named where
they matter).

The runtime is controlled by a large number of `VICTORY_*` environment switches. The code's own default
for a switch is often *not* what a player gets: `victory play` sets about 80 of them first
(`apps/victory/src/play.rs:55-176`, constant `SETTINGS`). Where the two differ, both are given.

---

## 1. Component diagram

```mermaid
flowchart TD
    subgraph L["Launcher repo: NonbigR"]
        LA["nonbigr-launcher (NonbigR.exe, egui)<br/>jobs.rs:45 start()<br/>presets.rs:328 play_command()"]
        LT["nonbigr-texture / nonbigr-gfxdiag<br/>(tools, not on the play path)"]
    end

    subgraph R["Runtime repo: victory-nvidia4 (NonbigR-Runtime.exe / victory.exe)"]
        CLI["apps/victory: CLI<br/>main.rs:344 enum Command<br/>play.rs:1505 prepare()<br/>run.rs:337 run()"]
        LD["victory-loader<br/>prepare.rs:92 prepare()<br/>windows.rs:56 load(), :298 bind_imports(), :531 spawn_main()"]
        PE["victory-pe (PE/COFF parsing)"]
        HLE["victory-hle<br/>lib.rs:81 HleResolver<br/>modules/mod.rs:61 all()<br/>d3d12x.rs:25 D3D12XboxCreateDevice"]
        GPU["victory-gpu<br/>device.rs, list.rs, queue.rs, draw.rs<br/>host.rs (submission), shadow.rs, watch.rs<br/>pipeline/*, descriptor/*, hwrt.rs, ambient.rs, streamline/*"]
        SH["victory-shader<br/>emit/mod.rs:676 translate()<br/>RDNA2 GFX10 -> DXIL"]
        FMT["victory-formats (tiling, BCPack, XMA)"]
        PIPE["victory-pipeline (offline cache)"]
        GAME["victory-game (title hooks, prompts)"]
        CORE["victory-core (config, policy, logging)"]
    end

    D3D["Host D3D12 + DXGI<br/>(Agility SDK D3D12Core.dll 1.614 optional)"]
    SL["NVIDIA Streamline / DLSS (runtime-loaded DLLs)"]
    FFX["AMD FidelityFX PC DLLs (runtime-loaded)"]
    TITLE["Title code: game_scarlett_master.exe<br/>(x86-64, runs natively in-process)"]

    LA -- "CreateProcess: 'play <exe> --dlss .. --fps ..' or 'run <exe> --execute'" --> CLI
    LA -. "'shaders', 'warm', 'get-dlss', 'get-fsr', 'get-mfg'" .-> CLI
    CLI --> LD
    LD --> PE
    CLI --> HLE
    LD -- "imports resolved through ImportResolver" --> HLE
    LD -- "spawn_main: title-main thread" --> TITLE
    TITLE -- "calls into console APIs (bound imports)" --> HLE
    TITLE -- "D3D12.X device / list / queue vtables" --> GPU
    HLE -- "device creation, xmem write-watched memory" --> GPU
    GPU -- "translate on first use (pipeline workers)" --> SH
    GPU --> FMT
    GPU --> PIPE
    SH -- "DXIL container with computed hash" --> GPU
    GPU -- "command lists, ExecuteCommandLists, fences" --> D3D
    GPU --> SL
    HLE --> FFX
    CLI --> GAME
    CLI --> CORE
```

The internal crate dependency edges (from `cargo metadata`) are in `DEPENDENCY_AUDIT.md`. Note that
`victory-hle` depends on `victory-gpu`, not the other way round, and `victory-gpu` depends on
`victory-shader`, `victory-formats` and `victory-pipeline` only.

---

## 2. Components

### 2.1 Launcher: `crates/nonbigr-launcher` (7,623 lines)

**Responsibilities.** Desktop UI (eframe/egui 0.29, `glow` backend) that finds the game, builds or
unpacks the runtime, prepares shader/pipeline caches, checks for NonbigR updates and starts the
runtime as a child process. It never loads title code itself.

| File | Lines | Role |
|---|---|---|
| `src/main.rs` | 765 | `App`, page routing, `play()` at `main.rs:331`, `unpack_runtime()` at `main.rs:606` |
| `src/presets.rs` | 485 | `play_command()` at `presets.rs:328`: builds `play <game_exe> [--series-s] --dlss <mode> [--framegen x] --fps <n>` |
| `src/jobs.rs` | 245 | `start()` at `jobs.rs:45`: `Command::new(exe)`, every inherited `VICTORY_*` removed (`jobs.rs:55-57`), `CREATE_NO_WINDOW`, optional `HIGH_PRIORITY_CLASS` (`jobs.rs:66-71`), stdout/stderr to a log file |
| `src/builds.rs` | 633 | Build Manager (runs cargo, then `shaders` and `warm`: `builds.rs:513`, `builds.rs:531`) |
| `src/setup.rs` | 383 | First-start preparation (`shaders` `setup.rs:216`, `warm` `setup.rs:239`) |
| `src/installer.rs` | 546 | "Get everything": starts the runtime's `get-dlss` / `get-fsr` / `get-mfg` (`installer.rs:368-370`) |
| `src/net.rs` | 261 | The launcher's only HTTPS code (ureq + native-tls, host allow-list, `.part` resume, SHA-256) |
| `src/update.rs` | 297 | GitHub Releases check and self-swap |
| `src/monitor.rs` | 285 | PDH counters for the running game (GPU engine, memory) |
| `build.rs` | - | Optional `NONBIGR_RUNTIME_EXE`: the runtime binary is embedded with `include_bytes!` and unpacked to `%LOCALAPPDATA%\NonbigR\runtime\NonbigR-Runtime.exe` (`main.rs:606-628`) |

**Threads.** The egui UI thread; `std::thread::spawn` workers for the library scan (`main.rs:234`),
cache measuring (`main.rs:399`), update check and download (`update.rs:113`, `update.rs:138`), installer
steps (`installer.rs:385`); a named monitor thread (`monitor.rs:205`). The runtime runs as a separate
process (`jobs.rs:72`).

**Hand-off to the runtime.** Current presets start `play` (`main.rs:359` calls
`presets::play_command`); "Classic" presets start `run <exe> --execute [--console ..]`
(`main.rs:352-357`). Only an executable that `deps::is_ours` accepts is started (`main.rs:346`).

Other launcher-repo crates: `nonbigr-texture` (545 lines; BCn/BCPack adapters over upstream
`victory-formats` at `ffe310eb`) and `nonbigr-gfxdiag` (1,514 lines; a standalone D3D12 diagnostic
harness). Neither is on the play path.

### 2.2 Runtime CLI: `apps/victory` (9,618 lines)

**Responsibilities.** Command-line front end: `play`, `run`, `preload`, `shaders`, `warm`, `translate`,
`replay`, `get-dlss`/`get-fsr`/`get-d3d12`/`get-mfg`, `upscaler-check` and inspection commands
(`main.rs:344-596`). A bare start (double click) is `play` (`main.rs:617-619`). The binary exports
`D3D12SDKVersion`/`D3D12SDKPath` so Windows can load an Agility SDK `D3D12\D3D12Core.dll` beside it
(`main.rs:25-50`, `build.rs:1-30`; default version 614 at `main.rs:50`).

| File | Lines | Key items |
|---|---|---|
| `src/main.rs` | 1,112 | `enum Command` `:344`; `play` path `:623-664` (prepare, stale-shader clear, preload if needed, MFG and mods, then `run::run(..., Unimplemented::Trap, ...)` at `:653`) |
| `src/play.rs` | 2,468 | `SETTINGS` `:55` (play's switch set); `prepare()` `:1505` (finds the title, writes settings into the environment, names the log); `preload()` `:453` (re-runs itself as a child: `:456-457`); `get_*` downloaders run PowerShell scripts embedded with `include_str!` (`:757`, `:820`, `:896`, `:1142`) |
| `src/run.rs` | 2,098 | `run()` `:337`: Streamline/FidelityFX init (`:369-395`), `victory_loader::prepare` `:450`, `load` `:585`, file mounts `:619-621`, title DLLs `:634`, `bind_imports` `:695`/`:701`, write-site and heap-site patches `:714-731`, crash reporting `:787-788`, `spawn_main` `:838`, join |
| `src/translate.rs`, `warm.rs`, `shader.rs`, `replay.rs` | 1,245 / 694 / 272 / 509 | Offline translation, pipeline warm-up, frame replay |

**Threads.** The process main thread runs `run()` and then blocks on the title's main thread
(`run.rs:838-841`). `run.rs:1022` names a `victory-watchdog-off` thread.

### 2.3 Loader: `crates/victory-loader` (11,224 lines) and `crates/victory-pe` (1,635 lines)

**Responsibilities** (module doc, `victory-loader/src/lib.rs:1-21`): make a patched copy of the
title image (marked DLL, entry point, import directory and TLS callbacks removed) so the Windows loader
maps and relocates it but runs nothing; load it as a real module; map the title's own DLLs; bind every
import through an `ImportResolver`; route unresolved imports to generated stubs; run TLS callbacks and
the entry point on a thread with the image's stack size. `victory-pe` is read-only PE/COFF analysis.

| Item | Location |
|---|---|
| `prepare()` | `victory-loader/src/prepare.rs:92` |
| `load()` | `victory-loader/src/windows.rs:56` |
| `load_title_dlls()` | `victory-loader/src/windows.rs:102` |
| `LoadedImage::bind_imports()` | `victory-loader/src/windows.rs:298` |
| `LoadedImage::spawn_main()` (thread `title-main`) | `victory-loader/src/windows.rs:531-545` |
| `UnimplementedPolicy { Trap (default), ReturnZero }` | `victory-loader/src/thunks.rs:28-35` |
| Crash handler (vectored) | `victory-loader/src/crash.rs` (1,707 lines) |
| Console-only instruction handling | `victory-loader/src/console_insn.rs` (vectored handler at `:950`) |
| Code patch sites | `heap_sites.rs` (2,882), `write_sites.rs` (484), `descriptor_sites.rs` |
| Thread attach/detach notices | `threads.rs` (453) |

**Threads.** `title-main` (`windows.rs:543`). Title-created threads are the title's own; per the
`victory-hle` module table (`victory-hle/src/lib.rs` doc) Windows API sets the console shares with PC
pass through to the host, so title threads are created by the host OS (*inferred*: the pass-through
of `CreateThread` itself was not traced).

### 2.4 Console OS libraries: `crates/victory-hle` (56,163 lines)

**Responsibilities.** Implements console-only system DLLs (`xgameruntime`, `xmem`, `d3d12_xs`,
GameInput, XAudio2/APU/XMA, DirectStorage `XCRDAPI`, XGameSave, networking, etc.) and decides where
each import comes from: HLE registry first, then host pass-through if `HostPolicy` allows that DLL,
else `Missing` (`lib.rs:99-117`).

| Item | Location |
|---|---|
| `HleResolver`, `impl ImportResolver` | `lib.rs:81`, `lib.rs:99` |
| Module list | `modules/mod.rs:61-107` (`ffx` only if `ffx::wanted()` `:75-77`; `xboxbvh` only if `victory_gpu::hwrt::requested()` `:99-102`) |
| `D3D12XboxCreateDevice` / `D3D12CreateDevice` | `modules/d3d12x.rs:25`, `:37`, registered `:206-207` (the device itself lives in `victory-gpu`) |
| Title GPU memory reserved with `MEM_WRITE_WATCH` | `modules/xmem.rs:143`, `:468-475`, `:718` |
| Largest modules | `xmem.rs` 6,230; `gameinput.rs` 5,711; `dstorage.rs` 4,621; `xasync.rs` 3,511; `mousehook.rs` 2,466 |

**Threads (named).** `dstorage {i}` worker pool (`modules/dstorage.rs:1075`), `dstorage signals`
(`:1860`), `dstorage stuck` (`:1227`); `victory XMA decoder` (`modules/audio.rs:927`); `victory
timing probe` (`audio/capture.rs:57`); `victory audio output check` (`audio/output.rs:35`);
`victory-keys-file` (`gameinput.rs:4143`); `startup-priorities` (`kernel.rs:813`); `victory-soft-views`
(`xmem.rs:3450`); `victory-icon` (`icon.rs:197`); `victory-image-watch`/`-hold` (`image_watch.rs:77`,
`:123`); controller pollers (`gameinput/generic.rs:457`, `:780`; `playstation.rs:622`; `stadia.rs:92`);
four unnamed native DirectStorage workers only with `VICTORY_DSTORAGE_IO=windows`
(`dstorage/native_dstorage.rs:78`).

### 2.5 GPU: `crates/victory-gpu` (204,240 lines)

**Responsibilities** (`lib.rs:1-16`): D3D12.X on host D3D12. The title's command lists keep their put
pointer and limits at zero, so every inlined command becomes a call into our vtables
(`lib.rs:3-7`, `list.rs:3-6`). Title GPU addresses are CPU addresses; host copies of title memory are
kept current by write watching and copied back after the GPU writes them. mimalloc is the global
allocator outside diagnostics builds (`lib.rs:38-44`).

| File | Lines | Role and key items |
|---|---|---|
| `host.rs` (+ `host/` 30 files) | 21,098 | `struct Host` `:41` (one device, one direct queue, one fence); `create()` `:1643`; `Host::execute` `:9640`; `execute_late` `:9683`; `send_late` `:9713`; `send_published` `:9813`; `settle` `:9918`; `submit` `:10113`; `card_before` `:8143`; `card_back` `:9497`; `relay_worker` `:7057`; `relay_land` `:9292`; `land` `:6620`; `read_backs` `:7677`; `hand_back` `:7721`; `present` `:17189`; switch functions `late()` `:4777`, `relay()` `:4889`, `split_send()` `:5324` |
| `queue.rs` (+ `queue/behind.rs`) | 2,318 (+1,405) | Title queue vtable: `execute` `:786`, `submit_cut` `:183`, `hold` `:344`, `release_held` `:362`, `signal` `:983`, `wait` `:1022`, `present` `:1283`; `behind::on()` `behind.rs:843`, its `victory-submit` thread `behind.rs:884` |
| `list.rs` (+ `list/thin.rs`) | 5,271 (+1,684) | Allocators and lists: `host_list` `:277`, `detach` `:701`, `close` `:953`, `reset` `:968`, `copy_texture_region` `:1700`, `copy_texels` `:2014`, draw/dispatch/mesh entry points `:3167-3215`, `execute_indirect` `:3309`; thin recording (`VICTORY_THIN`) `thin.rs:1-25`, workers `victory-list-{i}` `thin.rs:522` |
| `draw.rs` | 10,335 | Per-draw state: `State::prepare` `:2787` brings pipeline, root signature, user data, buffer and descriptor copies and texture states up to date (doc `:1-9`) |
| `shadow.rs` | 12,415 | Host copies of title buffers (doc `:1-16`): `Shadow` `:47`, `cards()` `:339`, `relay()` `:1801`, `take_snapshots` `:3214`, `snapshots_beside` `:3318`, `refresh` `:6474`, `gpu_writes` `:6625`, `placed_copy` `:8432`; helper pool `victory-wide-{i}` `:2797` |
| `watch.rs` | 8,298 | What the title wrote (doc `:1-26`): `PAGE` = 64 KiB `:35`; `kernel_written` (`GetWriteWatch` with reset) `:929-960`; `ask_once` `:1302`; `ask_first` `:1402` (thread `victory-ask` `:1417`); `VirtualProtect` read-only guards for physical-page views `:2554-2593`, `:4137-4211`; vectored write handler `on_write` `:5171`, installed `:5342`; `victory-guard` `:3892`, `victory-ask-early` `:1213` |
| `descriptor.rs`, `descriptor/host.rs` | 3,963, 12,203 | Title descriptor heaps mirrored into host heaps; `victory-heap-sync` thread `descriptor.rs:470`; host heap cap at `descriptor/host.rs:3374-3380` |
| `resource.rs` | 9,319 | Heaps, resources, placed resources, host textures |
| `texture.rs`, `texback.rs`, `tiles.rs`, `gpudetile.rs` | 4,265, 1,177, 1,597, 727 | Detiling, texture uploads, tiled resources |
| `pipeline.rs`, `pipeline/{make,host,library,known,...}.rs` | 1,832 + 9,000+ | Pipelines made on first draw (`pipeline.rs:1-16`); workers `victory-pipelines-{i}` `make.rs:1714`, saver `make.rs:1797`, prefetch `make.rs:863`; `CreatePipelineState` `pipeline/host.rs:1014`; mesh pipeline `pipeline/host.rs:1081` |
| `shader_cache.rs` | 1,161 | On-disk translated shaders keyed by container and translator fingerprint; calls `emit::translate` at `:417` |
| `device.rs` | 1,361 | The title's device vtable (`CreateGraphicsPipelineState` `:1004`, `CreateComputePipelineStateX` `:1031`), loose pipelines `0x1c8`/`0x218` `:668-760` |
| `fence.rs` | 498 | Fences as 64-bit values; `signal` `:310` |
| `hwrt.rs` | 5,556 | DXR 1.1 path behind `VICTORY_HW_RT=1` (`:1-16`); `requested()` `:55` |
| `ambient.rs` | 3,320 | Stand-in for ray-traced indirect light when the structure builder is off (`:1-15`); thread `victory-ambient` `:1340` |
| `streamline.rs` (+ `streamline/`) | 4,019 (+~4,000) | DLSS / DLSS-FG / Reflex through Streamline, FSR 3 frame generation (`streamline/fsr.rs`) |

**Threads (named, from `.name("victory...")` sites).** Submission and landing: `victory-submit`
(`queue/behind.rs:884`), `victory-list-{i}` (`list/thin.rs:522`), `victory-relay` (`host.rs:6770`),
`victory-late-wait` (`host.rs:6760`), `victory-send` (`host.rs:5650`, only with `VICTORY_SUBMIT_SPLIT`),
`victory-send-pass`/`-free` (`host/send.rs:112`, `:470`), `victory-late-fills` (`host/card_steps.rs:1428`),
`victory fills beside` (`host.rs:6897`), `victory-bury` (`host.rs:1049`), `victory-aside`
(`host/aside.rs:68`). Memory: `victory-wide-{i}` (`shadow.rs:2797`), `victory-ask`
(`watch.rs:1417`), `victory-ask-early` (`watch.rs:1213`), `victory-guard` (`watch.rs:3892`),
`victory-heap-sync` (`descriptor.rs:470`), `victory-picked` (`picked.rs:120`), `victory-slot-look`
(`resource.rs:4473`), `victory-ahead` (`ahead.rs:78`). Pipelines: `victory-pipelines-{i}`,
`victory-pipelines-save`, `victory-pipeline-prefetch`, `victory-known` (`pipeline/known.rs:178`),
`victory-library-trim` (`pipeline/library.rs:503`), `victory-compile-memory` (`compilemem.rs:224`).
Presentation: `victory-window` (`host.rs:19067`), `victory-present` (`host.rs:16015`),
`victory-composer` (`host.rs:2805`), `victory-plane-pipeline` (`host.rs:2830`), `victory-caption`
(`host.rs:17167`), `victory-card-clock` (`host.rs:7994`), `victory-card-awake` (`host/awake.rs:164`).
Others: `victory-ambient`, `victory-cores`/`victory-cpu-log` (`cores.rs:214`, `:634`),
`victory-process-memory` (`procmem.rs:208`); diagnostics-only `victory-timeline`, `victory-sample`,
`victory-stall`, `victory-census`, `victory-memory-map`, `victory-mem-probe`. Many of these exist
only when their switch is on; which ones run in a `play` session was not observed (*inferred* from
`SETTINGS`).

### 2.6 Shader translator: `crates/victory-shader` (94,157 lines; 75,490 without `*_tests.rs`)

**Responsibilities** (`lib.rs:1-7`): an Xbox Series shader is a DXBC container whose `DXIL` (or
`ACCC`) part carries zlib-compressed GFX10 (RDNA2) machine code; that code is translated to new DXIL
(LLVM 3.7 bitcode written by our own writer, `emit/bitcode.rs:1-6`) in a PC container with the
container hash D3D12 checks computed by us (`emit/container.rs:1-4`). `dxil.dll` is used only for
offline validation (`emit/validator.rs:1-6`).

Pipeline of one translation (`emit/mod.rs:676-739`):

1. `translate()` `:676` notes the program key, retries with paired halves on `FIRST_HALF`.
2. `translate_plain()` `:695`: `Container::parse`, `native_programs()` (`native.rs:442`); only
   `Vs | Ps | Cs | Ms` programs are taken (`:703-714`).
3. `spill::build` (`spill.rs:29`) -> `structure::structure` (`structure.rs:497`) ->
   `resource::track` (`resource.rs:215`) -> `io::raise` (`io.rs:197`) -> `emit()` (`emit/mod.rs:741`).
4. Lowering of instructions in `emit/lower.rs` (15,096 lines), ray queries in `emit/rayquery.rs`
   (7,590), LDS in `emit/lds.rs` (3,991), bitcode optimisation `emit/bitcode/opt.rs` (8,464).

Called from `victory-gpu/src/shader_cache.rs:417` on a pipeline worker thread (pipelines are made off
the title's threads, `pipeline/make.rs:1-22`). The translator itself starts no threads (none found by
`.name(` search).

### 2.7 Smaller runtime crates

| Crate | Lines | Purpose (module doc) |
|---|---|---|
| `victory-formats` | 23,964 | Tiled texture layouts, BCPack, XMA, Scaleform tags (`lib.rs:1-6`) |
| `victory-game` | 2,536 | Title-specific formats, build identities, hooks; key prompts (`lib.rs:1-4`) |
| `victory-pipeline` | 664 | Offline conversion of user data into host formats (`lib.rs:1-5`) |
| `victory-core` | 957 | Config, repository policy, logging (`victory-log` thread `logging.rs:150`) |
| `xtask` | - | Repository tasks |

### 2.8 Host D3D12 and native SDKs

One D3D12 device and one direct queue (`host.rs:1-6`, `struct Host` `:41-72`), plus an optional copy
queue for the relay (`relay_copying` `:70-71`). Streamline (`streamline.rs:20`, `:53-55`) and AMD
FidelityFX (`streamline/fsr.rs:11-41`, `victory-hle/src/modules/ffx.rs:12`, `:233-237`) are loaded at
run time from folders the user supplies. See `DEPENDENCY_AUDIT.md`.

---

## 3. Per-frame data flow of a title submission

This traces the path with `play`'s switch set, where it differs from the code defaults:
`VICTORY_THIN=1` (`play.rs:57`), `VICTORY_RELAY=2` (`play.rs:59`), `VICTORY_RELAY_COPY=1`
(`play.rs:60`), `VICTORY_CARD_STEPS=2`, `VICTORY_CARD_ALL=1`, `VICTORY_HEAP_SYNC_FIRST=1`.

### 3.1 Recording (title threads, then ours)

1. The title calls list methods (draw, dispatch, copy, barrier, set state) through our vtable; every
   call arrives because the list's put pointer and limits are zero (`list.rs:3-6`).
2. With `VICTORY_THIN=1` a call only appends its arguments to a word stream; `victory-list-{i}`
   threads replay the stream through the normal list methods onto a host list the title never sees
   (`list/thin.rs:1-19`, thread `:522`). Without it the translation happens inside the title's call.
3. A draw: `list.rs:3167` -> `State::draw` -> `State::prepare` (`draw.rs:2787`): host pipeline, our root
   signature, user data, host copies of buffers and descriptors the draw reads, and texture states
   (`draw.rs:1-9`). A pipeline not yet made is queued to the `victory-pipelines-{i}` workers; past the
   per-frame budget (default half a second) the draw is dropped (`pipeline/make.rs:10-16`).
4. Each refresh needed is noted on the list (`HostList::run_deferred` `host.rs:12965`) and done at
   submit time, not at record time (*inferred* from the `submit` stages below; the per-command
   deferral was not traced line by line).

### 3.2 Submission

5. Title calls `ExecuteCommandLists` -> `queue::execute` (`queue.rs:786`). With `behind::on()` (true
   when `VICTORY_THIN` is wanted, `queue/behind.rs:851`) the submission goes into one ordered line and
   returns at once (`queue.rs:802-804`); the `victory-submit` thread serves the line
   (`queue/behind.rs:884`, `:735`, `:747`). Otherwise: cut at memory-value waits (`submit_cut`
   `queue.rs:183`, on by default `queue.rs:161-164`), held behind unmet fence waits (`hold`
   `queue.rs:344`), or run directly (`host.execute` `queue.rs:853`).
6. The host side of each title list is detached (`list::detach` `list.rs:701`) so the title may reset
   its list immediately.
7. `Host::execute_late` (`host.rs:9683`) -> `execute_parts` -> `send_late` (`host.rs:9713`) ->
   `Host::submit(late = true)` (`host.rs:10113`). The stages are named in the code
   (`next("submit: ...")`):
   - submission lock taken (`host.rs:10144`); upscaler bookkeeping for DLSS/FSR tagging (`:10151-10166`);
   - optionally the write-watch asking begun early on `victory-ask` (`VICTORY_ASK_FIRST`, `:10181-10192`);
   - "steps given to the card" (`card_steps`, `:10194-10199`);
   - "waiting for flights it reads from": if this submission reads memory an unlanded flight may
     write, wait only for those flights (`relay_wait`, `:10201-10235`);
   - descriptor heap records synced (`begin_sync_heaps`, `:10243-10260`);
   - "the sweep" of host objects no list names (`:10270-10300`).

### 3.3 Refresh of host copies (write watch)

8. "asking the write watch" (`host.rs:10334`): one asking for all ranges the submission refreshes,
   `watch::ask_once` (`watch.rs:1302`). For each write-watched range this calls
   `GetWriteWatch(WRITE_WATCH_FLAG_RESET, ...)` (`watch.rs:929-960`); the 4 KiB kernel pages are folded
   into 64 KiB tracking pages (`watch.rs:35-38`). Physical-page views, which cannot be write-watched,
   are instead left read-only and the first write is caught by the vectored handler `on_write`
   (`watch.rs:5171`, installed `:5342`), which marks the block written and restores write access
   (`watch.rs:9-15`). The memory is write-watched because `xmem` reserves it with `MEM_WRITE_WATCH`
   (`victory-hle/src/modules/xmem.rs:468-475`).
9. "title bytes under flights' writes" (`host.rs:10362`): if the title wrote memory a flight in the air
   may also write, those flights are settled first (`settle_stale`).
10. "refreshes ahead of writes" / "the lists' steps" / "the last refreshes" (`host.rs:10388-10430`):
    `run_deferred` per list, then `Batch::fill` (`host.rs:14702`, parallel over `victory-wide-*` via
    `shadow::wide_each_scoped`) and `Batch::flush` (`host.rs:14813`). A buffer copy's refresh is
    `Shadow::refresh` (`shadow.rs:6474`): the 64 KiB pages written since its last copy, or the whole
    range where neither watching nor guarding works (`shadow.rs:1-12`).
11. "snapshots" (`host.rs:10431`): snapshots of ranges shaders may write, taken now or beside
    (`take_snapshots` `shadow.rs:3214`, `snapshots_beside` `:3318`), used later to find what the GPU
    changed (`shadow.rs:6622-6633`).

### 3.4 Copies to card memory

12. "copies in the card's memory" (`host.rs:10458`): for copies kept in video memory
    (`shadow::cards()` `shadow.rs:339`), what changed on their CPU side is sent ahead of the lists and
    a compare (hash) of ranges shaders may write is recorded to run after them (`card_before`
    `host.rs:8143`, doc `:8130-8142`; `card_take` `:8165`). Shader-written ranges picked through views
    are declared (`picked::declare`, `:10472`).
13. With `VICTORY_SUBMIT_SPLIT` (opt-in, `host.rs:5324-5335`) the prepared submission is published and
    the `victory-send` thread sends it (`send_published` `host.rs:9813`); otherwise it is sent here.

### 3.5 Submit to the host queue

14. "waiting for the heaps' records" (`host.rs:10544`), then "sending" (`host.rs:10555`):
    `ExecuteCommandLists` per part, then `queue.Signal(fence, n)` on the one host fence
    (`host.rs:10590-10596`; split-send variant `:9884-9891`). With `late`, the submission is not waited
    for: it becomes a `Flight` in the `LINE` (`send_late` `host.rs:9724-9744`).

### 3.6 Copy-back / landing

15. Relay path (default with `play`): the `victory-relay` thread (`relay_worker` `host.rs:7057`) waits
    for the card to pass a flight's fence and lands flights in order (`relay_land` `host.rs:9292`):
    "copies in the card's memory" (fetch and compare results, `relay_card_back` `host.rs:8940`), "copies
    in the PC's memory" (`hand_back.merge()`), "ranges done with" (`copy_back_done`), then
    "read-backs, telling the title" (`host.rs:9339-9368`). Order is guaranteed by one landing thread
    (`host.rs:4880-4888`).
16. Non-relay path: `Host::settle` (`host.rs:9918`) waits on the fence event
    (`SetEventOnCompletion` + `WaitForSingleObject`, `host.rs:9961-9967`), then copies back; the
    synchronous path in `submit` copies back at "copying back" (`host.rs:10724`) via `card_back`
    (`host.rs:9497`) and `hand_back` (`host.rs:7721`).

### 3.7 Fences and what the title is told

17. Bottom-of-pipe writes and fence values are applied only after the card has run the work:
    `Late::Write` -> `Written::write` and `Late::Signal` -> `fence::set` inside `relay_land`
    (`host.rs:9395`, `host.rs:9399`; the non-relay settle does the same at `:10044-10045`). A title `Signal` on a queue while flights are in the air is deferred
    behind them (`queue::signal` `queue.rs:983-1004`, `host::late_signal` `host.rs:6432`). Title fence
    values are plain 64-bit values in our objects (`fence.rs:1-2`); there is no host fence per title
    fence (*inferred* from `fence.rs` doc; not traced further).
18. Queue `Wait` for an unreached value holds later work on that queue (`queue.rs:1022-1071`);
    `release_held` (`queue.rs:362`) runs it after signals and submissions. A present settles or releases
    everything held (`queue.rs:1296-1308`) before the host present (`Host::present` `host.rs:17189`); see `queue.rs:1302-1304`.
19. Landed host lists are reset and recycled by `land()` (`host.rs:6620`) on `victory-late-wait`
    (`late_helper` `host.rs:6700`), and dead objects are released by `victory-bury` (`host.rs:1049`).

### 3.8 What the code says about this model

- The module doc of `host.rs` still says "every submission is waited for, so CPU and GPU never overlap
  (unless `VICTORY_LATE_WAIT=1`)" (`host.rs:4-6`). The code since enables the late path whenever the
  relay is on (`late_stage` returns 3 when `shadow::relay()` `host.rs:4793-4794`), and the relay is on
  by default outside tests (`shadow.rs:1801-1808`). The header is stale (confirmed by reading both).
- `late()` documents its own assumption: memory the title rewrites between two submissions without
  waiting may be seen by the first's shaders (`host.rs:4774-4776`).
- `KNOWN_ISSUES.md` records the measured consequence: the frame is CPU-bound in this preparation and
  copy-back (submitting thread 65.7 ms a frame, GPU idle 35.6 ms, in one reading).

---

## 4. Things not verified

- Which optional threads actually run in a default `play` session (needs a run; none was made).
- Whether title thread creation goes through host `CreateThread` unchanged (*inferred*).
- The exact deferral of refreshes from record time to submit time (*inferred* from stage names).
- `pipeline.rs:12-14` says mesh pipelines are not made; `pipeline/host.rs:1081-1138` does make mesh
  pipelines. The `pipeline.rs` header looks stale (confirmed that both exist; which is current
  behaviour in game was not observed).
