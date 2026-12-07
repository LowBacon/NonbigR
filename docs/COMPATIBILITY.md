# Import compatibility: game_scarlett_master.exe on NonbigR

Measured 2026-12-02. The runtime is the worktree `E:\GTA\NonbigR-work\victory-nvidia4`, commit `62df24f1` (2026-12-01). The title is build 1.0.2.1 of the user's own copy, `game_scarlett_master.exe`. It was opened read-only.

## What this measures, and what it does not

**An import that resolves is not gameplay compatibility.** This page answers one narrow question. For each function the executable names in its import directory, what does the NonbigR runtime bind it to?

- It covers the **static import table** of the main executable only.
- It does **not** cover:
  - functions the title looks up at run time with `LoadLibrary`/`GetProcAddress`. The whole GDK runtime (`xgameruntime.dll`) is reached that way. See [Outside the import table](#outside-the-import-table).
  - D3D12 / D3D12.X COM methods, which are vtable slots and not imports. Most of the graphics surface is in these.
  - the imports of the title's own DLLs. Their bind lines are listed in [Runtime evidence](#runtime-evidence).
- A function marked HLE has an implementation in the runtime source. That body was read, not tested function by function. A **constant stub** returns a fixed value. **Partial** means the source itself says that some inputs are refused or simplified.
- **observed** means a NonbigR run log shows it. **inferred** means it comes from reading the source or the PE file. Each statement below says which.

No game code or assets are reproduced here. The page holds only module and function names, counts, and the runtime's status.

## Method

1. The PE headers and import directory were parsed with a stdlib-only Python script (`struct`, file opened `rb`, `python -I`). A delay-load directory was looked for too.
2. The runtime's resolution chain was replicated offline:
   - the HLE registry was extracted from the `HleModule` tables in `crates/victory-hle/src/modules/*.rs`;
   - the host allow-list was copied from `crates/victory-hle/src/host.rs:18`;
   - host exports were checked with `LoadLibraryEx(LOAD_LIBRARY_SEARCH_SYSTEM32)` + `GetProcAddress`, which is what the runtime does;
   - exports of the title DLLs were read from their PE export tables.
3. The result was cross-checked against the 10 runtime logs in `E:\GTA\NonbigR-work\home-nvidia4\logs\` (2026-12-01, 227,399 lines once ANSI codes are stripped). The offline count for the executable matches the logged bind line exactly: **hle=102 host=417 missing=0** (observed). That line does not print title-DLL bindings: 587 − 102 − 417 = 68, which is also the offline title count.
4. The "named in logs" column counts mentions of the function's name across all 10 logs. The logs are at INFO level, and most functions never log anything. So **"no" does not mean "never called"**, and "yes" means the name appears in a log line (usually from our own implementation), not that every call was traced. Names that are ordinary English words (`free`, `bind`, `send` ...) are marked n/a.

## The executable (inferred from the PE file)

| field | value |
|---|---|
| machine | `0x8664` (x86-64), PE32+ |
| image base | `0x140000000`, subsystem 2 (GUI), DllCharacteristics `0x8160` (high-entropy VA, dynamic base, NX, TS-aware) |
| sections | 10: `.text`, `.rdata`, `.data`, `.pdata`, `.retplne`, `.tls`, `.voltbl`, `.xbld`, `.reloc`, `.xbld` (a second section of that name) |
| TLS directory | present: a 5,248-byte template and 2 callbacks |
| delay-load imports | none (no delay-load directory) |
| base relocations / exception table / load config | present / present / present |
| imported modules | 68 |
| imported functions | 587: 563 by name, 24 by ordinal (23 from `WS2_32.dll`, 1 from `GameInput.dll`) |

## How the runtime binds imports (inferred from source, confirmed by logs)

- **Preparation.** `victory-loader` writes a patched copy of the image (`crates/victory-loader/src/lib.rs:1-22`, `prepare.rs`). The copy is marked as a DLL, and its entry point and import directory are removed. Its TLS callbacks are detached and run later by the loader. Windows then maps and relocates the copy and registers its unwind data, but binds nothing. Observed: `image mapped ... victory-image-<hash>.dll` and `static TLS redirected index=31 patched=53246`.
- **Binding.** `LoadedImage::bind_imports` (`crates/victory-loader/src/windows.rs:298`) asks an `ImportResolver` (`crates/victory-loader/src/resolve.rs`) for every slot. Delay-load slots would be bound eagerly as well, but this executable has none. The resolvers are chained in `apps/victory/src/run.rs:600-701`:
  1. `HleResolver` (`crates/victory-hle/src/lib.rs:99`) tries the HLE registry first (`registry.rs:59`). That registry is built from `modules/mod.rs:61`, and the first module that serves the DLL and has the name wins. If the registry has nothing, the host is used, **but only** for DLLs on the allow-list (`host.rs:18`). Those come from System32 only (`LOAD_LIBRARY_SEARCH_SYSTEM32`).
  2. `WithTitleDlls` (`windows.rs:202`) uses the exports of the DLLs the title ships beside the executable. A DLL is loaded as a title DLL only if neither the host nor the HLE registry claims it (`run.rs:1068`). The title's own `msvcp140.dll`/`vcruntime140*.dll` copies are therefore *not* used: those names are on the host allow-list.
  3. Optional wrappers over title bindings: Bink (`modules/bink.rs:349`, only with `VICTORY_SKIP_BINK`), XboxBvhBuilder size queries (`run.rs:1078`), and FidelityFX (`modules/fidelityfx.rs:155`). The FidelityFX one sends 4 of the upscaler loader's functions to our DLSS path when DLSS or frame generation is on; observed in all 10 runs.
  4. Optional host wrappers: `memcpy`/`memmove`/`memset` can be wrapped by GPU write tracking (`victory-gpu/src/titlewrite.rs:73`, `heap_hooks.rs:480`). Under the `diagnostics` feature, wait functions can be wrapped too.
- **Unresolved imports.** Each one gets a 32-byte generated thunk (`crates/victory-loader/src/thunks.rs:3-13`) that jumps to `unimplemented_import` (`thunks.rs:53`). What that does is set by `--unimplemented` (`apps/victory/src/main.rs:522-524`, default `trap`):
  - `trap`: logs `unimplemented import called`, writes it to the crash log, breaks into a debugger if one is attached, then **aborts**;
  - `zero`: logs once per import and returns 0.
  Binding never fails on a missing import. Every missing one is listed as `missing  dll!symbol` on stdout. Separately, if a title DLL is absent from the folder, `trap` mode refuses to start (`run.rs:646-664`).
- **`--strict`** (`run.rs:601`) turns host pass-through off, to show the full surface the title needs.

## Results

**0 of 587 imports are unresolved**, and no `unimplemented import` line appears in any of the 10 logs (observed). For this title the trap/zero policy is never exercised.

| status | count | meaning |
|---|---:|---|
| HLE | 56 | our own implementation in `victory-hle` / `victory-gpu` |
| HLE wrapper | 39 | our logic (path mapping to the console drives, pseudo modules, network guard, console-only root signature flags, logging), then the host function |
| HLE (partial) | 3 | implemented, but the source refuses or simplifies some inputs (see the notes) |
| stub (constant) | 0 | (`XMemIsToolsMemAvailable` was counted here until 2026-12-07: its 0 is the retail console's exact answer, so it is HLE) |
| host | 417 | bound straight to the Windows System32 export (CRT, C++ library, synchronisation, COM, sockets, WinHTTP ...) |
| title DLL | 68 | bound to the DLL the title ships: `libHttpClient.GDK.dll` 38, `Bink2Scarlett.dll` 23, `XboxBvhBuilder.dll` 7 |
| title -> HLE (DLSS) | 4 | `amd_fidelityfx_loader_xbox.dll` calls sent to our FidelityFX/DLSS path |
| unresolved | 0 | |

"host" status means the PC function with the same name is used. That is correct only as far as the console's behaviour matches the PC's for the calls this title makes, and nobody has verified that call by call.

### Per module

| module | imported | HLE | HLE wrapper | HLE (partial) | stub (constant) | host | title DLL | title -> HLE (DLSS) | unresolved |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `api-ms-win-core-processthreads-l1-1-2.dll` | 1 | - | - | - | - | 1 | - | - | - |
| `api-ms-win-core-processthreads-l1-1-0.dll` | 12 | 1 | 1 | - | - | 10 | - | - | - |
| `api-ms-win-core-libraryloader-l1-2-0.dll` | 8 | 1 | 7 | - | - | - | - | - | - |
| `api-ms-win-core-profile-l1-1-0.dll` | 2 | - | - | - | - | 2 | - | - | - |
| `MSVCP140.dll` | 113 | 1 | 1 | - | - | 111 | - | - | - |
| `api-ms-win-core-file-l1-1-0.dll` | 22 | 3 | 8 | - | - | 11 | - | - | - |
| `api-ms-win-core-localization-l1-2-3.dll` | 1 | - | - | - | - | 1 | - | - | - |
| `api-ms-win-core-errorhandling-l1-1-0.dll` | 3 | - | 1 | - | - | 2 | - | - | - |
| `api-ms-win-core-handle-l1-1-0.dll` | 1 | - | - | - | - | 1 | - | - | - |
| `api-ms-win-core-processenvironment-l1-1-0.dll` | 1 | 1 | - | - | - | - | - | - | - |
| `xmem.dll` | 12 | 11 | - | 1 | - | - | - | - | - |
| `api-ms-win-core-memory-l1-1-0.dll` | 3 | 1 | - | - | - | 2 | - | - | - |
| `api-ms-win-core-localization-l1-2-0.dll` | 3 | - | - | - | - | 3 | - | - | - |
| `api-ms-win-core-synch-l1-1-0.dll` | 17 | - | - | - | - | 17 | - | - | - |
| `api-ms-win-core-psm-appnotify-l1-1-0.dll` | 2 | 2 | - | - | - | - | - | - | - |
| `api-ms-win-core-psm-appnotify-l1-1-1.dll` | 2 | 2 | - | - | - | - | - | - | - |
| `api-ms-win-core-processthreads-l1-1-1.dll` | 2 | - | - | - | - | 2 | - | - | - |
| `api-ms-win-core-processtopology-l1-1-0.dll` | 2 | 1 | - | - | - | 1 | - | - | - |
| `api-ms-win-core-synch-l1-2-0.dll` | 1 | - | - | - | - | 1 | - | - | - |
| `api-ms-win-core-sysinfo-l1-1-0.dll` | 6 | 1 | - | - | - | 5 | - | - | - |
| `api-ms-win-core-debug-l1-1-0.dll` | 2 | - | 1 | - | - | 1 | - | - | - |
| `api-ms-win-core-windowserrorreporting-l1-1-0.dll` | 1 | - | 1 | - | - | - | - | - | - |
| `d3d12_xs.dll` | 3 | 2 | 1 | - | - | - | - | - | - |
| `ADVAPI32.dll` | 3 | 1 | 2 | - | - | - | - | - | - |
| `ext-ms-win-rtcore-ntuser-window-ansi-l1-1-0.dll` | 3 | 1 | - | - | - | 2 | - | - | - |
| `ext-ms-win-rtcore-ntuser-window-l1-1-0.dll` | 1 | - | - | - | - | 1 | - | - | - |
| `ext-ms-win-rtcore-ntuser-message-ansi-l1-1-0.dll` | 2 | - | - | - | - | 2 | - | - | - |
| `ext-ms-win-rtcore-ntuser-message-l1-1-0.dll` | 1 | - | - | - | - | 1 | - | - | - |
| `WS2_32.dll` | 25 | 1 | 4 | - | - | 20 | - | - | - |
| `api-ms-win-core-string-l1-1-0.dll` | 2 | - | - | - | - | 2 | - | - | - |
| `api-ms-win-core-file-l2-1-0.dll` | 1 | - | 1 | - | - | - | - | - | - |
| `api-ms-win-core-timezone-l1-1-0.dll` | 2 | - | - | - | - | 2 | - | - | - |
| `api-ms-win-core-sysinfo-l1-2-0.dll` | 1 | - | - | - | - | 1 | - | - | - |
| `api-ms-win-core-com-l1-1-0.dll` | 7 | - | - | - | - | 7 | - | - | - |
| `MFPlat.DLL` | 6 | 1 | - | - | - | 5 | - | - | - |
| `MFReadWrite.dll` | 1 | - | - | - | - | 1 | - | - | - |
| `WINHTTP.dll` | 15 | - | 3 | - | - | 12 | - | - | - |
| `api-ms-win-core-rtlsupport-l1-1-0.dll` | 3 | - | - | - | - | 3 | - | - | - |
| `api-ms-win-core-synch-l1-2-1.dll` | 2 | - | - | - | - | 2 | - | - | - |
| `api-ms-win-core-libraryloader-l1-2-1.dll` | 1 | 1 | - | - | - | - | - | - | - |
| `GameInput.dll` | 1 | 1 | - | - | - | - | - | - | - |
| `api-ms-win-core-string-obsolete-l1-1-0.dll` | 1 | - | - | - | - | 1 | - | - | - |
| `chad.dll` | 5 | 5 | - | - | - | - | - | - | - |
| `xg_xs.dll` | 2 | 1 | - | 1 | - | - | - | - | - |
| `XboxBvhBuilder.dll` | 7 | - | - | - | - | - | 7 | - | - |
| `XCRDAPI.dll` | 1 | 1 | - | - | - | - | - | - | - |
| `amd_fidelityfx_loader_xbox.dll` | 4 | - | - | - | - | - | - | 4 | - |
| `libHttpClient.GDK.dll` | 38 | - | - | - | - | - | 38 | - | - |
| `api-ms-win-core-namedpipe-l1-1-0.dll` | 2 | - | - | - | - | 2 | - | - | - |
| `xapu.dll` | 5 | 4 | - | 1 | - | - | - | - | - |
| `AcpHal.dll` | 9 | 9 | - | - | - | - | - | - | - |
| `Bink2Scarlett.dll` | 23 | - | - | - | - | - | 23 | - | - |
| `api-ms-win-core-datetime-l1-1-1.dll` | 2 | - | - | - | - | 2 | - | - | - |
| `bcrypt.dll` | 3 | - | - | - | - | 3 | - | - | - |
| `api-ms-win-core-heap-l2-1-0.dll` | 1 | - | - | - | - | 1 | - | - | - |
| `api-ms-win-core-interlocked-l1-1-0.dll` | 1 | - | - | - | - | 1 | - | - | - |
| `VCRUNTIME140.dll` | 23 | - | - | - | - | 23 | - | - | - |
| `VCRUNTIME140_1.dll` | 1 | - | - | - | - | 1 | - | - | - |
| `api-ms-win-crt-stdio-l1-1-0.dll` | 29 | 1 | 2 | - | - | 26 | - | - | - |
| `api-ms-win-crt-runtime-l1-1-0.dll` | 25 | 2 | 4 | - | - | 19 | - | - | - |
| `api-ms-win-crt-locale-l1-1-0.dll` | 2 | - | - | - | - | 2 | - | - | - |
| `api-ms-win-crt-time-l1-1-0.dll` | 9 | - | - | - | - | 9 | - | - | - |
| `api-ms-win-crt-math-l1-1-0.dll` | 41 | - | - | - | - | 41 | - | - | - |
| `api-ms-win-crt-convert-l1-1-0.dll` | 12 | - | - | - | - | 12 | - | - | - |
| `api-ms-win-crt-filesystem-l1-1-0.dll` | 4 | - | 2 | - | - | 2 | - | - | - |
| `api-ms-win-crt-string-l1-1-0.dll` | 31 | - | - | - | - | 31 | - | - | - |
| `api-ms-win-crt-utility-l1-1-0.dll` | 4 | - | - | - | - | 4 | - | - | - |
| `api-ms-win-crt-heap-l1-1-0.dll` | 5 | - | - | - | - | 5 | - | - | - |
| **total** | **587** | **56** | **39** | **3** | **0** | **417** | **68** | **4** | **0** |

### Imports that could matter for gameplay

None is unresolved, so the risk lies in what an import is bound to.

- **`XboxBvhBuilder.dll` (7, title DLL).** The bind itself succeeds. In these runs, though, `VICTORY_BVH_BUILDER=0` was set, and every log reports indirect ray-tracing passes "left out on purpose: ray-tracing passes without the structure builder" (about 900 per 5 s interval at the last sample). 8 lines also say "reflections' miss program left out". Observed. These are the most likely contributors to reflections and lighting looking weaker than on Xbox (inferred, not proven).
- **The 3 partial HLE functions** (7 until 2026-12-07; see below for the 4 relabelled, and
  `XMemIsToolsMemAvailable`, no longer counted as a stub).
  - `XGSuggestSwizzleMode` (texture layouts): E_INVALIDARG/E_NOTIMPL on descriptions it does not model. Other refusals in `xg.rs` (E_NOTIMPL at lines 123, 421, 539, 651, 908, 1078) sit behind `XGCreateTextureComputer`'s object;
  - `XApuConnect`: E_NOTIMPL on unknown processing kinds. No such warning appears in the logs (observed);
  - `XMemGetWorkingSetStatistics`: no split by bandwidth class (GPU-optimal use reads 0). The
    console's memory class is in flag bits of the title's allocations whose meaning is not
    documented here; a game run that logs them is needed before a split is more than a guess.

  Relabelled on 2026-12-07 after reading the code of 0.5.0's runtime and of NonbigR's own (the
  same in both): `D3D12SerializeVersionedRootSignature` passes every version to Windows' own
  function after taking off the console-only flags (the note "E_NOTIMPL on unhandled versions"
  was wrong: that happens only without a host `d3d12.dll`), so it is an HLE wrapper.
  `WinHttpOpen`, `WinHttpConnect` and `WinHttpSetOption` keep the game offline exactly as the
  socket wrappers do (`connect`, `sendto`, `getaddrinfo`, counted as HLE wrappers all along):
  only loopback is reachable, so the proxy they leave unused has nothing to reach. The game
  stays offline on purpose. `XApuConnect` and `XGSuggestSwizzleMode` stay partial: none of the
  228 game logs in NonbigR-work (searched 2026-12-07) holds their refusals ("unknown processing kind", "no 64
  KiB tiled mode"), but their code still refuses inputs it does not model. `XGSuggestSwizzleMode`
  refuses two cases only: a 64 KiB tiled 1D texture (D3D12 has no tiled 1D textures) and a 64 KiB
  tiled depth or stencil texture, whose mode the console's driver picks in a way not known here.
  The same rule places textures on the GPU side, so a guessed mode could corrupt them; it waits
  for a log line showing the title ask. `XMemGetWorkingSetStatistics`: the recorded logs hold the
  flags of the title's address reservations (0x3, 0x7, 0x21, 0x23), not the memory class of the
  pages mapped into them, so they do not settle the split either.
  None of these logged a refusal in the 10 runs (observed). That only covers the code paths those runs reached.
- **Networking is guarded on purpose.** `getaddrinfo`, `gethostbyname` (#52), `connect` (#4), `sendto` (#20) and `bind` (#2) are HLE wrappers that block off-machine traffic. The logs show `network name lookup blocked` once per run (observed). Online features are therefore not expected to work (inferred).
- **`XMemVirtualAlloc`** is the most-logged HLE function (60 mentions). All 10 runs logged `XMemVirtualAlloc: no room at first in the title's window` once at start (observed). Each run then went on, so it was recovered from (inferred from the runs continuing).

## Outside the import table

These matter at least as much as the import table, and this page does **not** count them:

- **GDK runtime.** The title loads `xgameruntime.dll` at run time. The HLE `LoadLibrary` returns a pseudo module for it (observed: `loaded as a pseudo module dll="xgameruntime.dll"`, twice per run). It then calls `InitializeApiImplEx2` (observed) and reaches the GDK APIs through it (users, saves, packages, store ...). `rpcrt4.dll` is loaded the same way (observed). Lookups through the HLE `GetProcAddress` (`modules/kernel.rs:240`) that hit a pseudo module without a match return NULL and log `GetProcAddress: not implemented` at WARN. **There are 0 such lines in the 10 logs** (observed). Lookups by ordinal on a pseudo module also return NULL (`GetProcAddress by ordinal`, 0 in the logs).
- **D3D12.X methods.** The title creates its device through `D3D12XboxCreateDevice` (HLE). Every later graphics call is a COM method implemented in `victory-gpu`, not an import. Its state is tracked in the GPU documents (`GPU_MEMORY.md`, `PERFORMANCE*.md`, `KNOWN_ISSUES.md`).
- **The title DLLs' own imports.** Each run logs five more bind lines for DLLs: `hle=9 host=48`, `hle=4 host=18`, `hle=27 host=171` and `hle=8 host=52` at start, and `hle=7 host=79` for one DLL mapped later. All five show `missing=0` (observed). Which DLL each line belongs to is not printed, so they are not broken down here.

## Runtime evidence

All 10 logs (`victory-nvidia-play-20261201-*.log`, Series X mode, release build, DLSS balanced) show the same bind line for the executable: `imports bound hle=102 host=417 missing=0`. That is 10 of 10 runs (observed). No `unimplemented import` line appears, and no `GetProcAddress: not implemented` line appears.

The `victory_hle` targets that log the most across the 10 runs are: dstorage 1,171 lines, xmem 475, kernel 190, fidelityfx 79, files::title_io 76, xuser 64, display 60, audio 56, gameinput 40, lifecycle 48. Warnings from HLE modules are limited to two kinds, 10 each (once per run): `XMemVirtualAlloc: no room at first in the title's window` and `en-US keyboard layout unavailable`. Pipeline refusals: `0 host pipelines failed, 0 shaders do not translate` (observed, 9 runs).

## Gameplay validation

Only what has evidence is listed. The evidence is the user's own report of playing on this runtime, plus the logs above. Nothing else is validated.

| area | status | evidence |
|---|---|---|
| cutscenes | works (user report) | user |
| facial animation (mouth movement) in cutscenes | works (user report) | user |
| audio | works (user report) | user; audio, apu and dsp modules active in the logs (observed) |
| menus | works (user report) | user |
| open world (on foot) | works (user report) | user |
| driving | works, but the screen **sometimes goes white while driving** (user report) | user; no cause found in the logs or imports |
| phone screens | **issues** (user report) | user; no cause found in the logs or imports |
| reflections and lighting | **weaker than on Xbox** (user report) | user; ray-tracing passes and the reflections' miss program are left out in these runs (observed). That they cause it is inferred |
| online / multiplayer | not validated; network lookups are blocked on purpose (observed) | |
| saves (create, load, cloud) | not validated in this document | |
| missions and progression beyond what was played | not validated | |
| controller / keyboard-and-mouse coverage | not validated in this document | |
| stability over long sessions | not validated | |
| performance | not covered here; see `PERFORMANCE*.md` | |
| everything else | **not validated** | |

## Reproducing

The scripts are in the session scratchpad (not part of the repository):

- `pe_imports.py`: PE header and import parser;
- `hle_registry.py`: extracts the `HleModule` tables;
- `classify.py`: replicates the resolver chain;
- `locate.py` / `gen.py`: implementation locations and the tables.

To refresh this page, re-run the PE parser on the executable and the registry extraction on the current runtime tree. Then compare the offline totals with a fresh log's `imports bound` line for the executable; they must match. The runtime's own `victory run <exe>` without `--execute` prints the same bind report, including any `missing` lines, without starting the title. It was not run for this page: no executable was launched.

## Per-function table

All 587 imports, in import-directory order. "where" gives the implementation for HLE functions, and the binding rule for host and title functions. Line numbers refer to commit `62df24f1`.

| module | function | status | where (file:line) | named in logs | note |
|---|---|---|---|---:|---|
| `api-ms-win-core-processthreads-l1-1-2.dll` | `SetProcessPriorityBoost` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `CreateThread` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `GetCurrentProcess` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `GetCurrentProcessId` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `GetCurrentThreadId` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `GetProcessId` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `GetStartupInfoW` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `GetThreadPriority` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `OpenThread` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `ResumeThread` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `SetThreadPriority` | HLE | `victory-hle/src/modules/kernel.rs:883` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `SuspendThread` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `TerminateProcess` | HLE wrapper | `victory-hle/src/modules/kernel.rs:428` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-libraryloader-l1-2-0.dll` | `FreeLibrary` | HLE wrapper | `victory-hle/src/modules/kernel.rs:330` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-libraryloader-l1-2-0.dll` | `GetModuleFileNameA` | HLE wrapper | `victory-hle/src/modules/kernel.rs:122` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-libraryloader-l1-2-0.dll` | `GetModuleFileNameW` | HLE wrapper | `victory-hle/src/modules/kernel.rs:113` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-libraryloader-l1-2-0.dll` | `GetModuleHandleA` | HLE wrapper | `victory-hle/src/modules/kernel.rs:27` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-libraryloader-l1-2-0.dll` | `GetModuleHandleW` | HLE wrapper | `victory-hle/src/modules/kernel.rs:16` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-libraryloader-l1-2-0.dll` | `GetProcAddress` | HLE | `victory-hle/src/modules/kernel.rs:240` | no |  |
| `api-ms-win-core-libraryloader-l1-2-0.dll` | `LoadLibraryExA` | HLE wrapper | `victory-hle/src/modules/kernel.rs:177` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-libraryloader-l1-2-0.dll` | `LoadLibraryExW` | HLE wrapper | `victory-hle/src/modules/kernel.rs:192` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-profile-l1-1-0.dll` | `QueryPerformanceCounter` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-profile-l1-1-0.dll` | `QueryPerformanceFrequency` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??0?$basic_ios@DU?$char_traits@D@std@@@std@@IEAA@XZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??0?$basic_iostream@DU?$char_traits@D@std@@@std@@QEAA@PEA...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??0?$basic_iostream@_WU?$char_traits@_W@std@@@std@@QEAA@P...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??0?$basic_istream@DU?$char_traits@D@std@@@std@@QEAA@PEAV...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??0?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAA@PEAV...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??0?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEAA@XZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??0?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@IEAA@XZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??0_Locinfo@std@@QEAA@HPEBD@Z` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??0_Lockit@std@@QEAA@H@Z` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??0ios_base@std@@IEAA@XZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1?$basic_ios@DU?$char_traits@D@std@@@std@@UEAA@XZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1?$basic_ios@_WU?$char_traits@_W@std@@@std@@UEAA@XZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1?$basic_iostream@DU?$char_traits@D@std@@@std@@UEAA@XZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1?$basic_iostream@_WU?$char_traits@_W@std@@@std@@UEAA@XZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1?$basic_istream@DU?$char_traits@D@std@@@std@@UEAA@XZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1?$basic_ostream@DU?$char_traits@D@std@@@std@@UEAA@XZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1?$basic_streambuf@DU?$char_traits@D@std@@@std@@UEAA@XZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@UEAA@XZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1_Locinfo@std@@QEAA@XZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1_Lockit@std@@QEAA@XZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1ios_base@std@@UEAA@XZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??4?$_Yarn@D@std@@QEAAAEAV01@PEBD@Z` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??5?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAAEAV0...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV0...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV0...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV0...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV0...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV0...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV0...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??Bid@locale@std@@QEAA_KXZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??_7?$basic_ios@DU?$char_traits@D@std@@@std@@6B@` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??_7?$basic_ios@_WU?$char_traits@_W@std@@@std@@6B@` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??_7ios_base@std@@6B@` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Fiopen@std@@YAPEAU_iobuf@@PEBDHH@Z` | HLE | `victory-hle/src/modules/files.rs:1495` | no |  |
| `MSVCP140.dll` | `?_Fiopen@std@@YAPEAU_iobuf@@PEB_WHH@Z` | HLE wrapper | `victory-hle/src/modules/files.rs:1485` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `MSVCP140.dll` | `?_Getcat@?$codecvt@DDU_Mbstatet@@@std@@SA_KPEAPEBVfacet@l...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Getcat@?$ctype@_W@std@@SA_KPEAPEBVfacet@locale@2@PEBV42@@Z` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Getgloballocale@locale@std@@CAPEAV_Locimp@12@XZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Gninc@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IE...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Id_cnt@id@locale@std@@0HA` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Init@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEA...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Init@locale@std@@CAPEAV_Locimp@12@_N@Z` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Ios_base_dtor@ios_base@std@@CAXPEAV12@@Z` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Ipfx@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAA_...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Lock@?$basic_streambuf@DU?$char_traits@D@std@@@std@@UEA...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Lock@?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@U...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Makeloc@_Locimp@locale@std@@CAPEAV123@AEBV_Locinfo@3@HP...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_New_Locimp@_Locimp@locale@std@@CAPEAV123@_N@Z` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Osfx@?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAXXZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Osfx@?$basic_ostream@_WU?$char_traits@_W@std@@@std@@QEA...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Pninc@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IE...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Pninc@?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Random_device@std@@YAIXZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Syserror_map@std@@YAPEBDH@Z` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Throw_C_error@std@@YAXH@Z` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Unlock@?$basic_streambuf@DU?$char_traits@D@std@@@std@@U...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Unlock@?$basic_streambuf@_WU?$char_traits@_W@std@@@std@...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Winerror_map@std@@YAHH@Z` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Xbad_alloc@std@@YAXXZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Xbad_function_call@std@@YAXXZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Xinvalid_argument@std@@YAXPEBD@Z` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Xlength_error@std@@YAXPEBD@Z` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Xout_of_range@std@@YAXPEBD@Z` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Xruntime_error@std@@YAXPEBD@Z` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?always_noconv@codecvt_base@std@@QEBA_NXZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?classic@locale@std@@SAAEBV12@XZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?clear@?$basic_ios@DU?$char_traits@D@std@@@std@@QEAAXH_N@Z` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?flush@?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAA...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?flush@?$basic_ostream@_WU?$char_traits@_W@std@@@std@@QEA...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?getloc@?$basic_streambuf@DU?$char_traits@D@std@@@std@@QE...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?getloc@ios_base@std@@QEBA?AVlocale@2@XZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?good@ios_base@std@@QEBA_NXZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?id@?$codecvt@DDU_Mbstatet@@@std@@2V0locale@2@A` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?id@?$ctype@_W@std@@2V0locale@2@A` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?imbue@?$basic_ios@DU?$char_traits@D@std@@@std@@QEAA?AVlo...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?imbue@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEA...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?imbue@?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@M...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?in@?$codecvt@DDU_Mbstatet@@@std@@QEBAHAEAU_Mbstatet@@PEB...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?init@?$basic_ios@DU?$char_traits@D@std@@@std@@IEAAXPEAV?...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?out@?$codecvt@DDU_Mbstatet@@@std@@QEBAHAEAU_Mbstatet@@PE...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?read@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAAE...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?sbumpc@?$basic_streambuf@DU?$char_traits@D@std@@@std@@QE...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?seekg@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAA...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?seekg@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAA...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?setbuf@?$basic_streambuf@DU?$char_traits@D@std@@@std@@ME...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?setbuf@?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?setstate@?$basic_ios@DU?$char_traits@D@std@@@std@@QEAAXH...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?setstate@?$basic_ios@_WU?$char_traits@_W@std@@@std@@QEAA...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?showmanyc@?$basic_streambuf@DU?$char_traits@D@std@@@std@...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?showmanyc@?$basic_streambuf@_WU?$char_traits@_W@std@@@st...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?sputc@?$basic_streambuf@DU?$char_traits@D@std@@@std@@QEA...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?sputc@?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@Q...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?sync@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAAHXZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?sync@?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@ME...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?tellg@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAA?...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?tellp@?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAA?...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?uflow@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEA...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?uflow@?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@M...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?uncaught_exception@std@@YA_NXZ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?unshift@?$codecvt@DDU_Mbstatet@@@std@@QEBAHAEAU_Mbstatet...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?widen@?$ctype@_W@std@@QEBA_WD@Z` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?write@?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAA...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?xsgetn@?$basic_streambuf@DU?$char_traits@D@std@@@std@@ME...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?xsgetn@?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?xsputn@?$basic_streambuf@DU?$char_traits@D@std@@@std@@ME...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?xsputn@?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@...` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `_Mtx_destroy_in_situ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `_Mtx_init_in_situ` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `_Mtx_lock` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `_Mtx_unlock` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `_Query_perf_counter` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `_Query_perf_frequency` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `_Xtime_get_ticks` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `CreateDirectoryW` | HLE wrapper | `victory-hle/src/modules/files.rs:594` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-file-l1-1-0.dll` | `CreateFileW` | HLE | `victory-hle/src/modules/files.rs:442` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `DeleteFileW` | HLE wrapper | `victory-hle/src/modules/files.rs:561` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-file-l1-1-0.dll` | `FileTimeToLocalFileTime` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `FindClose` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `FindFirstFileW` | HLE wrapper | `victory-hle/src/modules/files.rs:666` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-file-l1-1-0.dll` | `FindNextFileW` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `FlushFileBuffers` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `GetDiskFreeSpaceExW` | HLE wrapper | `victory-hle/src/modules/files.rs:631` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-file-l1-1-0.dll` | `GetFileAttributesA` | HLE | `victory-hle/src/modules/files.rs:579` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `GetFileAttributesExW` | HLE wrapper | `victory-hle/src/modules/files.rs:602` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-file-l1-1-0.dll` | `GetFileAttributesW` | HLE wrapper | `victory-hle/src/modules/files.rs:615` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-file-l1-1-0.dll` | `GetFileSizeEx` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `GetFileTime` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `LocalFileTimeToFileTime` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `ReadFile` | HLE | `victory-hle/src/modules/files.rs:1324` | yes (72) |  |
| `api-ms-win-core-file-l1-1-0.dll` | `RemoveDirectoryW` | HLE wrapper | `victory-hle/src/modules/files.rs:566` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-file-l1-1-0.dll` | `SetEndOfFile` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `SetFileAttributesW` | HLE wrapper | `victory-hle/src/modules/files.rs:571` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-file-l1-1-0.dll` | `SetFilePointerEx` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `SetFileTime` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `WriteFile` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-localization-l1-2-3.dll` | `GetUserDefaultGeoName` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-errorhandling-l1-1-0.dll` | `GetLastError` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-errorhandling-l1-1-0.dll` | `SetUnhandledExceptionFilter` | HLE wrapper | `victory-hle/src/modules/kernel.rs:409` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-errorhandling-l1-1-0.dll` | `UnhandledExceptionFilter` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-handle-l1-1-0.dll` | `CloseHandle` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processenvironment-l1-1-0.dll` | `GetCommandLineA` | HLE | `victory-hle/src/modules/kernel.rs:745` | no |  |
| `xmem.dll` | `XMemAlloc` | HLE | `victory-hle/src/modules/xmem.rs:761` | no |  |
| `xmem.dll` | `XMemAllocDefault` | HLE | `victory-hle/src/modules/xmem.rs:844` | no |  |
| `xmem.dll` | `XMemAllocatePhysicalPages` | HLE | `victory-hle/src/modules/xmem.rs:1428` | no |  |
| `xmem.dll` | `XMemFree` | HLE | `victory-hle/src/modules/xmem.rs:773` | no |  |
| `xmem.dll` | `XMemFreeDefault` | HLE | `victory-hle/src/modules/xmem.rs:886` | no |  |
| `xmem.dll` | `XMemFreePhysicalPages` | HLE | `victory-hle/src/modules/xmem.rs:1515` | no |  |
| `xmem.dll` | `XMemGetWorkingSetStatistics` | HLE (partial) | `victory-hle/src/modules/xmem.rs:3930` | no | fills every field whatever the flags; no split by bandwidth class (source comment "shortcut") |
| `xmem.dll` | `XMemIsToolsMemAvailable` | HLE | `victory-hle/src/modules/xmem.rs:911` | no | returns 0: a retail console has no tools memory, so this is its whole answer |
| `xmem.dll` | `XMemMapPhysicalPages` | HLE | `victory-hle/src/modules/xmem.rs:2101` | no |  |
| `xmem.dll` | `XMemMapPhysicalPagesScatter` | HLE | `victory-hle/src/modules/xmem.rs:2192` | no |  |
| `xmem.dll` | `XMemTransferMemory` | HLE | `victory-hle/src/modules/xmem.rs:4016` | no |  |
| `xmem.dll` | `XMemVirtualAlloc` | HLE | `victory-hle/src/modules/xmem.rs:409` | yes (60) |  |
| `api-ms-win-core-memory-l1-1-0.dll` | `VirtualAlloc` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-memory-l1-1-0.dll` | `VirtualFree` | HLE | `victory-hle/src/modules/xmem.rs:4037` | no |  |
| `api-ms-win-core-memory-l1-1-0.dll` | `VirtualQueryEx` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-localization-l1-2-0.dll` | `FormatMessageA` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-localization-l1-2-0.dll` | `GetUserDefaultLocaleName` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-localization-l1-2-0.dll` | `LocaleNameToLCID` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `AcquireSRWLockExclusive` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `CreateEventA` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `CreateEventW` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `CreateMutexA` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `CreateSemaphoreExW` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `DeleteCriticalSection` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `EnterCriticalSection` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `InitializeCriticalSection` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `InitializeCriticalSectionAndSpinCount` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `LeaveCriticalSection` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `ReleaseMutex` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `ReleaseSRWLockExclusive` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `ReleaseSemaphore` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `ResetEvent` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `SetEvent` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `WaitForSingleObject` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `WaitForSingleObjectEx` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-psm-appnotify-l1-1-0.dll` | `RegisterAppStateChangeNotification` | HLE | `victory-hle/src/modules/lifecycle.rs:166` | no |  |
| `api-ms-win-core-psm-appnotify-l1-1-0.dll` | `UnregisterAppStateChangeNotification` | HLE | `victory-hle/src/modules/lifecycle.rs:174` | no |  |
| `api-ms-win-core-psm-appnotify-l1-1-1.dll` | `RegisterAppConstrainedChangeNotification` | HLE | `victory-hle/src/modules/lifecycle.rs:180` | no |  |
| `api-ms-win-core-psm-appnotify-l1-1-1.dll` | `UnregisterAppConstrainedChangeNotification` | HLE | `victory-hle/src/modules/lifecycle.rs:188` | no |  |
| `api-ms-win-core-processthreads-l1-1-1.dll` | `GetCurrentThreadStackLimits` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-1.dll` | `IsProcessorFeaturePresent` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processtopology-l1-1-0.dll` | `GetThreadGroupAffinity` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processtopology-l1-1-0.dll` | `SetThreadGroupAffinity` | HLE | `victory-hle/src/modules/kernel.rs:1177` | no |  |
| `api-ms-win-core-synch-l1-2-0.dll` | `Sleep` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-sysinfo-l1-1-0.dll` | `GetLocalTime` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-sysinfo-l1-1-0.dll` | `GetLogicalProcessorInformation` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-sysinfo-l1-1-0.dll` | `GetSystemTime` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-sysinfo-l1-1-0.dll` | `GetSystemTimeAsFileTime` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-sysinfo-l1-1-0.dll` | `GetTickCount64` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-sysinfo-l1-1-0.dll` | `GlobalMemoryStatusEx` | HLE | `victory-hle/src/modules/xmem.rs:3894` | no |  |
| `api-ms-win-core-debug-l1-1-0.dll` | `IsDebuggerPresent` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-debug-l1-1-0.dll` | `OutputDebugStringA` | HLE wrapper | `victory-hle/src/modules/kernel.rs:350` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-windowserrorreporting-l1-1-0.dll` | `WerRegisterFile` | HLE wrapper | `victory-hle/src/modules/files.rs:622` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `d3d12_xs.dll` | `D3D12ConfigureVirtualMemoryX` | HLE | `victory-gpu/src/device.rs:270` | no |  |
| `d3d12_xs.dll` | `D3D12SerializeVersionedRootSignature` | HLE wrapper | `victory-gpu/src/root.rs:127` | no | console-only flags taken off, then the host function with every version (1.0, 1.1, 1.2) as given; E_NOTIMPL only without a host `d3d12.dll`, which Windows 10 and 11 always have |
| `d3d12_xs.dll` | `D3D12XboxCreateDevice` | HLE | `victory-hle/src/modules/d3d12x.rs:25` | no |  |
| `ADVAPI32.dll` | `RegCloseKey` | HLE wrapper | `victory-hle/src/modules/xsystem.rs:284` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `ADVAPI32.dll` | `RegOpenKeyW` | HLE wrapper | `victory-hle/src/modules/xsystem.rs:220` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `ADVAPI32.dll` | `RegQueryValueExW` | HLE | `victory-hle/src/modules/xsystem.rs:242` | no |  |
| `ext-ms-win-rtcore-ntuser-window-ansi-l1-1-0.dll` | `CreateWindowExA` | HLE | `victory-hle/src/modules/lifecycle.rs:573` | no |  |
| `ext-ms-win-rtcore-ntuser-window-ansi-l1-1-0.dll` | `DefWindowProcA` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `ext-ms-win-rtcore-ntuser-window-ansi-l1-1-0.dll` | `RegisterClassExA` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `ext-ms-win-rtcore-ntuser-window-l1-1-0.dll` | `ShowWindow` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `ext-ms-win-rtcore-ntuser-message-ansi-l1-1-0.dll` | `DispatchMessageA` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `ext-ms-win-rtcore-ntuser-message-ansi-l1-1-0.dll` | `PeekMessageA` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `ext-ms-win-rtcore-ntuser-message-l1-1-0.dll` | `TranslateMessage` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `WS2_32.dll` | `#111 (WSAGetLastError)` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `WS2_32.dll` | `#115 (WSAStartup)` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `WS2_32.dll` | `#151 (__WSAFDIsSet)` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `WS2_32.dll` | `#1 (accept)` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#2 (bind)` | HLE | `victory-hle/src/modules/net.rs:543` | n/a (common word) |  |
| `WS2_32.dll` | `#3 (closesocket)` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#4 (connect)` | HLE wrapper | `victory-hle/src/modules/net.rs:230` | n/a (common word) | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `WS2_32.dll` | `freeaddrinfo` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `getaddrinfo` | HLE wrapper | `victory-hle/src/modules/net.rs:579` | n/a (common word) | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `WS2_32.dll` | `#52 (gethostbyname)` | HLE wrapper | `victory-hle/src/modules/net.rs:647` | n/a (common word) | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `WS2_32.dll` | `#57 (gethostname)` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#6 (getsockname)` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#7 (getsockopt)` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#9 (htons)` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#11 (inet_addr)` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `WS2_32.dll` | `#10 (ioctlsocket)` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#13 (listen)` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#16 (recv)` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#17 (recvfrom)` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#18 (select)` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#19 (send)` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#20 (sendto)` | HLE wrapper | `victory-hle/src/modules/net.rs:454` | n/a (common word) | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `WS2_32.dll` | `#21 (setsockopt)` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#22 (shutdown)` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#23 (socket)` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-core-string-l1-1-0.dll` | `MultiByteToWideChar` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-string-l1-1-0.dll` | `WideCharToMultiByte` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l2-1-0.dll` | `MoveFileExW` | HLE wrapper | `victory-hle/src/modules/files.rs:693` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-timezone-l1-1-0.dll` | `FileTimeToSystemTime` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-timezone-l1-1-0.dll` | `SystemTimeToFileTime` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-sysinfo-l1-2-0.dll` | `GetSystemTimePreciseAsFileTime` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-com-l1-1-0.dll` | `CoCreateGuid` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-com-l1-1-0.dll` | `CoCreateInstance` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-com-l1-1-0.dll` | `CoInitializeEx` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-com-l1-1-0.dll` | `CoTaskMemFree` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-com-l1-1-0.dll` | `CoUninitialize` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-com-l1-1-0.dll` | `PropVariantClear` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-com-l1-1-0.dll` | `StringFromGUID2` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MFPlat.DLL` | `MFCreateAttributes` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MFPlat.DLL` | `MFCreateMediaType` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MFPlat.DLL` | `MFCreateSourceResolver` | HLE | `victory-hle/src/modules/media.rs:532` | no |  |
| `MFPlat.DLL` | `MFGetSystemTime` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MFPlat.DLL` | `MFShutdown` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MFPlat.DLL` | `MFStartup` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `MFReadWrite.dll` | `MFCreateSourceReaderFromMediaSource` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpAddRequestHeaders` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpCloseHandle` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpConnect` | HLE wrapper | `victory-hle/src/modules/net.rs:760` | no | network guard (loopback only, as `connect`), then host |
| `WINHTTP.dll` | `WinHttpCrackUrl` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpOpen` | HLE wrapper | `victory-hle/src/modules/net.rs:781` | no | network guard: no proxy (only loopback is reachable, which needs none), then host |
| `WINHTTP.dll` | `WinHttpOpenRequest` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpQueryDataAvailable` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpQueryHeaders` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpReadData` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpReceiveResponse` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpSendRequest` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpSetOption` | HLE wrapper | `victory-hle/src/modules/net.rs:801` | no | network guard: WINHTTP_OPTION_PROXY accepted and unused, every other option to host |
| `WINHTTP.dll` | `WinHttpSetStatusCallback` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpSetTimeouts` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpWriteData` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-rtlsupport-l1-1-0.dll` | `RtlCaptureContext` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-rtlsupport-l1-1-0.dll` | `RtlLookupFunctionEntry` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-rtlsupport-l1-1-0.dll` | `RtlVirtualUnwind` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-2-1.dll` | `CreateSemaphoreW` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-2-1.dll` | `WaitForMultipleObjects` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-libraryloader-l1-2-1.dll` | `LoadLibraryW` | HLE | `victory-hle/src/modules/kernel.rs:234` | no |  |
| `GameInput.dll` | `#1 (GameInputCreate)` | HLE | `victory-hle/src/modules/gameinput.rs:1198` | yes (10) |  |
| `api-ms-win-core-string-obsolete-l1-1-0.dll` | `lstrcmpW` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `chad.dll` | `XDspActivate` | HLE | `victory-hle/src/modules/dsp.rs:175` | no |  |
| `chad.dll` | `XDspConnectWithMaximumStreamLimit` | HLE | `victory-hle/src/modules/dsp.rs:118` | no |  |
| `chad.dll` | `XDspDeactivate` | HLE | `victory-hle/src/modules/dsp.rs:241` | no |  |
| `chad.dll` | `XDspDisconnect` | HLE | `victory-hle/src/modules/dsp.rs:153` | no |  |
| `chad.dll` | `XDspSubmitCommand` | HLE | `victory-hle/src/modules/dsp.rs:269` | no |  |
| `xg_xs.dll` | `XGCreateTextureComputer` | HLE | `victory-hle/src/modules/xg.rs:147` | no |  |
| `xg_xs.dll` | `XGSuggestSwizzleMode` | HLE (partial) | `victory-hle/src/modules/xg.rs:84` | no | E_NOTIMPL / E_INVALIDARG on layouts it does not model |
| `XboxBvhBuilder.dll` | `??0XboxBvhBuilder@@QEAA@PEAUID3D12Device11@@_N@Z` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | replaced by HLE only with VICTORY_HW_RT=1; size queries may be wrapped (run.rs:1078) |
| `XboxBvhBuilder.dll` | `??1XboxBvhBuilder@@QEAA@XZ` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | replaced by HLE only with VICTORY_HW_RT=1; size queries may be wrapped (run.rs:1078) |
| `XboxBvhBuilder.dll` | `?BuildRaytracingAccelerationStructureBatched2X@XboxBvhBui...` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | replaced by HLE only with VICTORY_HW_RT=1; size queries may be wrapped (run.rs:1078) |
| `XboxBvhBuilder.dll` | `?CopyRaytracingAccelerationStructure@XboxBvhBuilder@@QEAA...` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | replaced by HLE only with VICTORY_HW_RT=1; size queries may be wrapped (run.rs:1078) |
| `XboxBvhBuilder.dll` | `?GetRaytracingAccelerationStructurePrebuildInfo@XboxBvhBu...` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | replaced by HLE only with VICTORY_HW_RT=1; size queries may be wrapped (run.rs:1078) |
| `XboxBvhBuilder.dll` | `?RehydrateRaytracingAccelerationStructureBatched2X@XboxBv...` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | replaced by HLE only with VICTORY_HW_RT=1; size queries may be wrapped (run.rs:1078) |
| `XboxBvhBuilder.dll` | `?Set64BitMortonCodes@XboxBvhBuilder@@QEAAX_N@Z` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | replaced by HLE only with VICTORY_HW_RT=1; size queries may be wrapped (run.rs:1078) |
| `XCRDAPI.dll` | `DStorageGetFactory` | HLE | `victory-hle/src/modules/dstorage.rs:73` | no |  |
| `amd_fidelityfx_loader_xbox.dll` | `ffxCreateContext` | title -> HLE (DLSS) | `victory-hle/src/modules/fidelityfx.rs:155` | yes (10) | interposed when VICTORY_DLSS / frame generation is on (observed in logs) |
| `amd_fidelityfx_loader_xbox.dll` | `ffxDestroyContext` | title -> HLE (DLSS) | `victory-hle/src/modules/fidelityfx.rs:155` | yes (10) | interposed when VICTORY_DLSS / frame generation is on (observed in logs) |
| `amd_fidelityfx_loader_xbox.dll` | `ffxDispatch` | title -> HLE (DLSS) | `victory-hle/src/modules/fidelityfx.rs:155` | yes (10) | interposed when VICTORY_DLSS / frame generation is on (observed in logs) |
| `amd_fidelityfx_loader_xbox.dll` | `ffxQuery` | title -> HLE (DLSS) | `victory-hle/src/modules/fidelityfx.rs:155` | yes (10) | interposed when VICTORY_DLSS / frame generation is on (observed in logs) |
| `libHttpClient.GDK.dll` | `HCCleanupAsync` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallCloseHandle` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallCreate` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallDuplicateHandle` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallGetRequestUrl` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallPerformAsync` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestGetHeaderAtIndex` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestGetNumHeaders` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestGetRequestBodyBytes` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestGetRetryAllowed` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestGetRetryCacheId` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestGetRetryDelay` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestGetTimeout` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestGetTimeoutWindow` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestGetUrl` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestSetHeader` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestSetRequestBodyBytes` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestSetRequestBodyString` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestSetRetryAllowed` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestSetRetryCacheId` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestSetRetryDelay` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestSetTimeout` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestSetTimeoutWindow` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestSetUrl` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallResponseGetHeader` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallResponseGetHeaderAtIndex` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallResponseGetNetworkErrorCode` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallResponseGetNumHeaders` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallResponseGetPlatformNetworkErrorMessage` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallResponseGetResponseBodyBytes` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallResponseGetResponseBodyBytesSize` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallResponseGetResponseString` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallResponseGetStatusCode` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallSetTracing` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCInitialize` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCSettingsGetTraceLevel` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCTraceImplMessage` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCTraceSetEtwEnabled` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no |  |
| `api-ms-win-core-namedpipe-l1-1-0.dll` | `SetNamedPipeHandleState` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-namedpipe-l1-1-0.dll` | `WaitNamedPipeW` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `xapu.dll` | `XApuConnect` | HLE (partial) | `victory-hle/src/modules/apu.rs:158` | no | E_NOTIMPL on unknown processing kinds |
| `xapu.dll` | `XApuDequeueResult` | HLE | `victory-hle/src/modules/apu.rs:610` | no |  |
| `xapu.dll` | `XApuDisconnect` | HLE | `victory-hle/src/modules/apu.rs:238` | no |  |
| `xapu.dll` | `XApuEnqueueCommand` | HLE | `victory-hle/src/modules/apu.rs:253` | no |  |
| `xapu.dll` | `XApuGetResultCount` | HLE | `victory-hle/src/modules/apu.rs:627` | no |  |
| `AcpHal.dll` | `AcpHalAllocateShapeContexts` | HLE | `victory-hle/src/modules/audio.rs:340` | no |  |
| `AcpHal.dll` | `AcpHalCreate` | HLE | `victory-hle/src/modules/audio.rs:1179` | no |  |
| `AcpHal.dll` | `AcpHalReleaseShapeContexts` | HLE | `victory-hle/src/modules/audio.rs:379` | no |  |
| `AcpHal.dll` | `ApuAlloc` | HLE | `victory-hle/src/modules/audio.rs:236` | no |  |
| `AcpHal.dll` | `ApuCreateHeap` | HLE | `victory-hle/src/modules/audio.rs:184` | no |  |
| `AcpHal.dll` | `ApuFree` | HLE | `victory-hle/src/modules/audio.rs:310` | no |  |
| `AcpHal.dll` | `ApuIsVirtualAddressValid` | HLE | `victory-hle/src/modules/audio.rs:318` | no |  |
| `AcpHal.dll` | `ApuMapApuAddress` | HLE | `victory-hle/src/modules/audio.rs:200` | no |  |
| `AcpHal.dll` | `ApuMapVirtualAddress` | HLE | `victory-hle/src/modules/audio.rs:314` | no |  |
| `Bink2Scarlett.dll` | `BinkClose` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkDoFrame` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkDoFrameAsyncMulti` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkDoFrameAsyncWait` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkFreeGlobals` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkGetFrameBuffersInfo` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkGetKeyFrame` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkGetPlatformInfo` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkGoto` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkNextFrame` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkOpenWithOptions` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkPause` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkRegisterFrameBuffers` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkRequestStopAsyncThreadsMulti` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkSetMemory` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkSetOSFileCallbacks` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkSetSoundSystem` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkSetVolume` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkSetWillLoop` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkShouldSkip` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkStartAsyncThread` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkWait` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkWaitStopAsyncThreadsMulti` | title DLL | `victory-loader/src/windows.rs:202 (WithTitleDlls)` | no | wrapped by SkipMovies only with VICTORY_SKIP_BINK (bink.rs:349) |
| `api-ms-win-core-datetime-l1-1-1.dll` | `GetDateFormatEx` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-datetime-l1-1-1.dll` | `GetTimeFormatEx` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `bcrypt.dll` | `BCryptCloseAlgorithmProvider` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `bcrypt.dll` | `BCryptGenRandom` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `bcrypt.dll` | `BCryptOpenAlgorithmProvider` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-heap-l2-1-0.dll` | `LocalFree` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-core-interlocked-l1-1-0.dll` | `InitializeSListHead` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `_CxxThrowException` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `__C_specific_handler` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `__CxxFrameHandler3` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `__RTDynamicCast` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `__current_exception` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `__current_exception_context` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `__intrinsic_setjmp` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `__std_exception_copy` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `__std_exception_destroy` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `__std_terminate` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `__std_type_info_compare` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `_purecall` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `_set_purecall_handler` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `longjmp` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `VCRUNTIME140.dll` | `memchr` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `VCRUNTIME140.dll` | `memcmp` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `VCRUNTIME140.dll` | `memcpy` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) | optionally wrapped (victory-gpu titlewrite.rs:73 / heap_hooks.rs:480) |
| `VCRUNTIME140.dll` | `memmove` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) | optionally wrapped (victory-gpu titlewrite.rs:73 / heap_hooks.rs:480) |
| `VCRUNTIME140.dll` | `memset` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) | optionally wrapped (victory-gpu titlewrite.rs:73 / heap_hooks.rs:480) |
| `VCRUNTIME140.dll` | `strchr` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `VCRUNTIME140.dll` | `strrchr` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `VCRUNTIME140.dll` | `strstr` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `VCRUNTIME140.dll` | `wcsrchr` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `VCRUNTIME140_1.dll` | `__CxxFrameHandler4` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__acrt_iob_func` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__p__commode` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__stdio_common_vfprintf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__stdio_common_vfwprintf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__stdio_common_vsnwprintf_s` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__stdio_common_vsprintf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__stdio_common_vsprintf_s` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__stdio_common_vsscanf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__stdio_common_vswprintf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__stdio_common_vswprintf_s` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__stdio_common_vswscanf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `_fseeki64` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `_get_stream_buffer_pointers` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `_set_fmode` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `_wfopen` | HLE wrapper | `victory-hle/src/modules/files.rs:1198` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `fclose` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `fflush` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `fgetc` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `fgetpos` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `fopen` | HLE | `victory-hle/src/modules/files.rs:1382` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `fputc` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `fread` | HLE wrapper | `victory-hle/src/modules/files.rs:1375` | n/a (common word) | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `fseek` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `fsetpos` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `ftell` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `fwrite` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `rewind` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `setvbuf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `ungetc` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `__p___argc` | HLE | `victory-hle/src/modules/kernel.rs:672` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `__p___argv` | HLE | `victory-hle/src/modules/kernel.rs:677` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_c_exit` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_cexit` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_configure_narrow_argv` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_crt_atexit` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_errno` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_exit` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_get_errno` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_get_narrow_winmain_command_line` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_initialize_narrow_environment` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_initialize_onexit_table` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_initterm` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_initterm_e` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_invalid_parameter_noinfo` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_invalid_parameter_noinfo_noreturn` | HLE wrapper | `victory-hle/src/modules/kernel.rs:400` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_register_onexit_function` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_register_thread_local_exe_atexit_callback` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_seh_filter_exe` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_set_app_type` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_set_errno` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_set_invalid_parameter_handler` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `abort` | HLE wrapper | `victory-hle/src/modules/kernel.rs:387` | n/a (common word) | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `exit` | HLE wrapper | `victory-hle/src/modules/kernel.rs:369` | n/a (common word) | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `terminate` | HLE wrapper | `victory-hle/src/modules/kernel.rs:394` | n/a (common word) | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-crt-locale-l1-1-0.dll` | `_configthreadlocale` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-locale-l1-1-0.dll` | `localeconv` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-time-l1-1-0.dll` | `_difftime64` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-time-l1-1-0.dll` | `_ftime64` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-time-l1-1-0.dll` | `_gmtime64` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-time-l1-1-0.dll` | `_gmtime64_s` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-time-l1-1-0.dll` | `_localtime64_s` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-time-l1-1-0.dll` | `_mkgmtime64` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-time-l1-1-0.dll` | `_mktime64` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-time-l1-1-0.dll` | `_time64` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-time-l1-1-0.dll` | `strftime` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `__setusermatherr` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `_dtest` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `_fdsign` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `_fdtest` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `acos` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `acosf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `asin` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `asinf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `atan` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `atan2` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `atan2f` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `atanf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `cbrtf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `ceilf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `cos` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `cosf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `erff` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `exp` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `exp2` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `exp2f` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `expf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `fmod` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `fmodf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `log` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `log10f` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `log2` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `log2f` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `logf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `lroundf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `modf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `modff` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `nextafterf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `nexttowardf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `pow` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `powf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `remainderf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `sin` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `sinf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `sinhf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `tan` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `tanf` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `_itoa` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `_strtoi64` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `_strtoui64` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `atof` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `atoi` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `atoll` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `strtod` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `strtof` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `strtol` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `strtoll` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `strtoul` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `strtoull` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-filesystem-l1-1-0.dll` | `_lock_file` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-filesystem-l1-1-0.dll` | `_unlock_file` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-filesystem-l1-1-0.dll` | `_wstat64` | HLE wrapper | `victory-hle/src/modules/files.rs:1438` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-crt-filesystem-l1-1-0.dll` | `remove` | HLE wrapper | `victory-hle/src/modules/files.rs:1459` | n/a (common word) | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-crt-string-l1-1-0.dll` | `_stricmp` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `_strnicmp` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `_wcsicoll` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `_wcsnicmp` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `isalnum` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `isalpha` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `isdigit` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `islower` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `isspace` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `isxdigit` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strcat` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strcat_s` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strcmp` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strcpy` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strcpy_s` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strcspn` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strlen` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strncat` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strncmp` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strncpy` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strncpy_s` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strpbrk` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strtok` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strtok_s` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `tolower` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `toupper` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `wcscat_s` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `wcscmp` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `wcscoll` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `wcslen` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `wcsncpy` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-utility-l1-1-0.dll` | `bsearch` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-utility-l1-1-0.dll` | `qsort` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-utility-l1-1-0.dll` | `rand` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-utility-l1-1-0.dll` | `srand` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-heap-l1-1-0.dll` | `_set_new_mode` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-heap-l1-1-0.dll` | `calloc` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-heap-l1-1-0.dll` | `free` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-heap-l1-1-0.dll` | `malloc` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-heap-l1-1-0.dll` | `realloc` | host | `victory-hle/src/host.rs:18 (allow-list) -> System32` | n/a (common word) |  |
