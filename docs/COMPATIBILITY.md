# Import compatibility: game_scarlett_master.exe on NonbigR

Measured again 2026-12-09 against NonbigR's runtime `0762adb` (the larp-based runtime, upstream base `06c7b85`); the status, location and note of every row below are from that audit. First measured 2026-12-02 on the previous runtime (VIctory-NVIDIA `62df24f1`); the Method and Runtime evidence sections still describe that first audit where they name `victory-*` paths, and the current runtime keeps the same chain under `nonbigr-*`. The title is build 1.0.2.1 of the user's own copy, `game_scarlett_master.exe`. It was opened read-only.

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
     since 2026-12-09 it is printed by the runtime itself (`cargo run --release -p nonbigr-hle --example registry_dump`),
     and [tools/audit_imports.py](../tools/audit_imports.py) resolves every import from it;
   - the host allow-list was copied from `crates/victory-hle/src/host.rs:18` (now `crates/nonbigr-hle/src/host.rs:19`, printed by the same example);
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
| HLE | 52 | our own implementation in `nonbigr-hle` / `nonbigr-gpu` |
| HLE wrapper | 40 | our logic (path mapping to the console drives, pseudo modules, network guard, console-only root signature flags, logging), then the host function |
| HLE (partial) | 4 | implemented, but the source refuses or simplifies some inputs (see the notes) |
| stub (constant) | 0 | (`XMemIsToolsMemAvailable` was counted here until 2026-12-07: its 0 is the retail console's exact answer, so it is HLE) |
| host | 419 | bound straight to the Windows System32 export (CRT, C++ library, synchronisation, COM, sockets, WinHTTP ...) |
| title DLL | 68 | bound to the DLL the title ships: `libHttpClient.GDK.dll` 38, `Bink2Scarlett.dll` 23, `XboxBvhBuilder.dll` 7 |
| title -> HLE (DLSS) | 4 | `amd_fidelityfx_loader_xbox.dll` calls sent to our FidelityFX/DLSS path |
| unresolved | 0 | |

"host" status means the PC function with the same name is used. That is correct only as far as the console's behaviour matches the PC's for the calls this title makes, and nobody has verified that call by call.

### Per module

| module | imported | HLE | HLE wrapper | HLE (partial) | stub (constant) | host | title DLL | title -> HLE (DLSS) | unresolved |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `api-ms-win-core-processthreads-l1-1-2.dll` | 1 | - | - | - | - | 1 | - | - | - |
| `api-ms-win-core-processthreads-l1-1-0.dll` | 12 | - | 2 | - | - | 10 | - | - | - |
| `api-ms-win-core-libraryloader-l1-2-0.dll` | 8 | 1 | 7 | - | - | - | - | - | - |
| `api-ms-win-core-profile-l1-1-0.dll` | 2 | - | - | - | - | 2 | - | - | - |
| `MSVCP140.dll` | 113 | 1 | 1 | - | - | 111 | - | - | - |
| `api-ms-win-core-file-l1-1-0.dll` | 22 | 3 | 8 | - | - | 11 | - | - | - |
| `api-ms-win-core-localization-l1-2-3.dll` | 1 | - | - | - | - | 1 | - | - | - |
| `api-ms-win-core-errorhandling-l1-1-0.dll` | 3 | - | 1 | - | - | 2 | - | - | - |
| `api-ms-win-core-handle-l1-1-0.dll` | 1 | - | - | - | - | 1 | - | - | - |
| `api-ms-win-core-processenvironment-l1-1-0.dll` | 1 | - | - | - | - | 1 | - | - | - |
| `xmem.dll` | 12 | 9 | - | 3 | - | - | - | - | - |
| `api-ms-win-core-memory-l1-1-0.dll` | 3 | - | - | - | - | 3 | - | - | - |
| `api-ms-win-core-localization-l1-2-0.dll` | 3 | - | - | - | - | 3 | - | - | - |
| `api-ms-win-core-synch-l1-1-0.dll` | 17 | - | - | - | - | 17 | - | - | - |
| `api-ms-win-core-psm-appnotify-l1-1-0.dll` | 2 | 2 | - | - | - | - | - | - | - |
| `api-ms-win-core-psm-appnotify-l1-1-1.dll` | 2 | 2 | - | - | - | - | - | - | - |
| `api-ms-win-core-processthreads-l1-1-1.dll` | 2 | - | - | - | - | 2 | - | - | - |
| `api-ms-win-core-processtopology-l1-1-0.dll` | 2 | 1 | - | - | - | 1 | - | - | - |
| `api-ms-win-core-synch-l1-2-0.dll` | 1 | - | 1 | - | - | - | - | - | - |
| `api-ms-win-core-sysinfo-l1-1-0.dll` | 6 | - | - | - | - | 6 | - | - | - |
| `api-ms-win-core-debug-l1-1-0.dll` | 2 | - | 1 | - | - | 1 | - | - | - |
| `api-ms-win-core-windowserrorreporting-l1-1-0.dll` | 1 | - | - | - | - | 1 | - | - | - |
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
| `xg_xs.dll` | 2 | 2 | - | - | - | - | - | - | - |
| `XboxBvhBuilder.dll` | 7 | - | - | - | - | - | 7 | - | - |
| `XCRDAPI.dll` | 1 | 1 | - | - | - | - | - | - | - |
| `amd_fidelityfx_loader_xbox.dll` | 4 | - | - | - | - | - | - | 4 | - |
| `libHttpClient.GDK.dll` | 38 | - | - | - | - | - | 38 | - | - |
| `api-ms-win-core-namedpipe-l1-1-0.dll` | 2 | - | - | - | - | 2 | - | - | - |
| `xapu.dll` | 5 | 5 | - | - | - | - | - | - | - |
| `AcpHal.dll` | 9 | 8 | - | 1 | - | - | - | - | - |
| `Bink2Scarlett.dll` | 23 | - | - | - | - | - | 23 | - | - |
| `api-ms-win-core-datetime-l1-1-1.dll` | 2 | - | - | - | - | 2 | - | - | - |
| `bcrypt.dll` | 3 | - | - | - | - | 3 | - | - | - |
| `api-ms-win-core-heap-l2-1-0.dll` | 1 | - | - | - | - | 1 | - | - | - |
| `api-ms-win-core-interlocked-l1-1-0.dll` | 1 | - | - | - | - | 1 | - | - | - |
| `VCRUNTIME140.dll` | 23 | - | - | - | - | 23 | - | - | - |
| `VCRUNTIME140_1.dll` | 1 | - | - | - | - | 1 | - | - | - |
| `api-ms-win-crt-stdio-l1-1-0.dll` | 29 | 1 | 2 | - | - | 26 | - | - | - |
| `api-ms-win-crt-runtime-l1-1-0.dll` | 25 | 3 | 4 | - | - | 18 | - | - | - |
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
- **The 4 partial HLE functions** (2026-12-09, NonbigR's runtime `0762adb`; the same rule as before: the
  source says that some inputs are refused or simplified). None of them logged a refusal in the saved runs.
  - `XMemGetWorkingSetStatistics`: fills every field whatever the flags, and does not split use by
    bandwidth class (GPU-optimal use reads 0). Microsoft's page for it now redirects elsewhere, and the
    split would change the figures the title budgets its streaming from, so it waits for a game run that
    logs them.
  - `XMemAllocDefault`: blocks come from the host heap, above 2^40 where the console's lie below. Only
    ray-tracing structures care, and none is seen built in this memory (the title uses its GPU heap).
  - `XMemVirtualAlloc`: committing part of a 64 KiB-page reservation later would fail. The title's 23
    calls never do.
  - `ApuCreateHeap`: the heap's two sizes are not enforced as limits (blocks are allocated one by one).
    Enforcing them waits for a game run: a limit counted differently from the console's would refuse the
    audio blocks the title expects.

  No longer partial (2026-12-09): `XGSuggestSwizzleMode` answers every description (its refusals were the
  previous runtime's), and `XApuConnect` implements all three processing kinds of `XApuProcessType`
  (DecodeOpus, DecodeConvertOpus, ConvertPCM; Microsoft's reference lists those and None), answering None
  and values outside the enum E_INVALIDARG, not E_NOTIMPL. Counted partial since 2026-12-09:
  `XMemAllocDefault`, `XMemVirtualAlloc` and `ApuCreateHeap`, whose current source says what it
  simplifies (the previous runtime's did not). Nine more rows changed with the runtime: `CreateThread`
  and `Sleep` are now HLE wrappers (thread placement, frame pacing),
  `_register_thread_local_exe_atexit_callback` HLE; `SetThreadPriority`, `GetCommandLineA`, `VirtualFree`
  (hooked only with `NONBIGR_TITLE_MEMORY=title`), `GlobalMemoryStatusEx` and `WerRegisterFile` go to the
  host's own function.

  Relabelled on 2026-12-07 (previous runtime): `D3D12SerializeVersionedRootSignature` passes every version
  to Windows' own function after taking off the console-only flags, so it is an HLE wrapper. `WinHttpOpen`,
  `WinHttpConnect` and `WinHttpSetOption` keep the game offline exactly as the socket wrappers do: only
  loopback is reachable. The game stays offline on purpose.
- **Networking is guarded on purpose.** `getaddrinfo`, `gethostbyname` (#52), `connect` (#4), `sendto` (#20) and `bind` (#2) are HLE wrappers that block off-machine traffic. The logs show `network name lookup blocked` once per run (observed). Online features are therefore not expected to work (inferred).
- **`XMemVirtualAlloc`** is the most-logged HLE function (60 mentions). All 10 runs logged `XMemVirtualAlloc: no room at first in the title's window` once at start (observed). Each run then went on, so it was recovered from (inferred from the runs continuing).

## Outside the import table

These matter at least as much as the import table, and this page does **not** count them:

- **GDK runtime.** The title loads `xgameruntime.dll` at run time. The HLE `LoadLibrary` returns a pseudo module for it (observed: `loaded as a pseudo module dll="xgameruntime.dll"`, twice per run). It then calls `InitializeApiImplEx2` (observed) and reaches the GDK APIs through it (users, saves, packages, store ...). `rpcrt4.dll` is loaded the same way (observed); the title's crash reporter wants `UuidCreate` alone from it. The current runtime had refused that DLL as outside the host policy (one warning a run, 2026-12-09) until `8a37b7e` gave it a pseudo module with that function; no other run-time lookup is refused or missing in the 260 saved logs. Lookups through the HLE `GetProcAddress` (`modules/kernel.rs:240`) that hit a pseudo module without a match return NULL and log `GetProcAddress: not implemented` at WARN. **There are 0 such lines in the 10 logs** (observed). Lookups by ordinal on a pseudo module also return NULL (`GetProcAddress by ordinal`, 0 in the logs).
- **D3D12.X methods.** The title creates its device through `D3D12XboxCreateDevice` (HLE). Every later graphics call is a COM method implemented in `victory-gpu`, not an import. Its state is tracked in the GPU documents (`GPU_MEMORY.md`, `PERFORMANCE*.md`, `KNOWN_ISSUES.md`).
- **The title DLLs' own imports.** Each run logs five more bind lines for DLLs: `hle=9 host=48`, `hle=4 host=18`, `hle=27 host=171` and `hle=8 host=52` at start, and `hle=7 host=79` for one DLL mapped later. All five show `missing=0` (observed). Which DLL each line belongs to is not printed, so they are not broken down here.

## Runtime evidence

**2026-12-09, runtime `0762adb`:** `nonbigr-runtime run <exe>` without `--execute` (binds, starts nothing) prints `game_scarlett_master.exe: 96 hle, 419 host, 72 title, 0 missing`, and the title DLLs `xboxbvhbuilder.dll: 9 hle, 48 host`, `amd_fidelityfx_loader_xbox.dll: 4 hle, 18 host`, `libhttpclient.gdk.dll: 27 hle, 171 host`, `bink2scarlett.dll: 9 hle, 51 host`, all with 0 missing. The offline audit gives the same three totals (observed).

First audit: all 10 logs (`victory-nvidia-play-20261201-*.log`, Series X mode, release build, DLSS balanced) show the same bind line for the executable: `imports bound hle=102 host=417 missing=0`. That is 10 of 10 runs (observed). No `unimplemented import` line appears, and no `GetProcAddress: not implemented` line appears.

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

All 587 imports, in import-directory order. "where" gives the implementation for HLE functions, and the binding rule for host and title functions. Line numbers refer to NonbigR's runtime `0762adb`.

| module | function | status | where (file:line) | named in logs | note |
|---|---|---|---|---:|---|
| `api-ms-win-core-processthreads-l1-1-2.dll` | `SetProcessPriorityBoost` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `CreateThread` | HLE wrapper | `nonbigr-hle/src/modules/placement.rs:381` | no | binds the title's new threads to the cores its threads run on (thread placement), then the host call |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `GetCurrentProcess` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `GetCurrentProcessId` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `GetCurrentThreadId` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `GetProcessId` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `GetStartupInfoW` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `GetThreadPriority` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `OpenThread` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `ResumeThread` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `SetThreadPriority` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no | the host function since NonbigR's runtime base (2026-12-07); the previous runtime had its own |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `SuspendThread` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-0.dll` | `TerminateProcess` | HLE wrapper | `nonbigr-hle/src/modules/kernel.rs:322` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-libraryloader-l1-2-0.dll` | `FreeLibrary` | HLE wrapper | `nonbigr-hle/src/modules/kernel.rs:203` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-libraryloader-l1-2-0.dll` | `GetModuleFileNameA` | HLE wrapper | `nonbigr-hle/src/modules/kernel.rs:63` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-libraryloader-l1-2-0.dll` | `GetModuleFileNameW` | HLE wrapper | `nonbigr-hle/src/modules/kernel.rs:51` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-libraryloader-l1-2-0.dll` | `GetModuleHandleA` | HLE wrapper | `nonbigr-hle/src/modules/kernel.rs:25` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-libraryloader-l1-2-0.dll` | `GetModuleHandleW` | HLE wrapper | `nonbigr-hle/src/modules/kernel.rs:17` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-libraryloader-l1-2-0.dll` | `GetProcAddress` | HLE | `nonbigr-hle/src/modules/kernel.rs:149` | no |  |
| `api-ms-win-core-libraryloader-l1-2-0.dll` | `LoadLibraryExA` | HLE wrapper | `nonbigr-hle/src/modules/kernel.rs:105` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-libraryloader-l1-2-0.dll` | `LoadLibraryExW` | HLE wrapper | `nonbigr-hle/src/modules/kernel.rs:119` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-profile-l1-1-0.dll` | `QueryPerformanceCounter` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-profile-l1-1-0.dll` | `QueryPerformanceFrequency` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??0?$basic_ios@DU?$char_traits@D@std@@@std@@IEAA@XZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??0?$basic_iostream@DU?$char_traits@D@std@@@std@@QEAA@PEA...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??0?$basic_iostream@_WU?$char_traits@_W@std@@@std@@QEAA@P...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??0?$basic_istream@DU?$char_traits@D@std@@@std@@QEAA@PEAV...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??0?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAA@PEAV...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??0?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEAA@XZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??0?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@IEAA@XZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??0_Locinfo@std@@QEAA@HPEBD@Z` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??0_Lockit@std@@QEAA@H@Z` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??0ios_base@std@@IEAA@XZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1?$basic_ios@DU?$char_traits@D@std@@@std@@UEAA@XZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1?$basic_ios@_WU?$char_traits@_W@std@@@std@@UEAA@XZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1?$basic_iostream@DU?$char_traits@D@std@@@std@@UEAA@XZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1?$basic_iostream@_WU?$char_traits@_W@std@@@std@@UEAA@XZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1?$basic_istream@DU?$char_traits@D@std@@@std@@UEAA@XZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1?$basic_ostream@DU?$char_traits@D@std@@@std@@UEAA@XZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1?$basic_streambuf@DU?$char_traits@D@std@@@std@@UEAA@XZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@UEAA@XZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1_Locinfo@std@@QEAA@XZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1_Lockit@std@@QEAA@XZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??1ios_base@std@@UEAA@XZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??4?$_Yarn@D@std@@QEAAAEAV01@PEBD@Z` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??5?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAAEAV0...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV0...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV0...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV0...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV0...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV0...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??6?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAAEAV0...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??Bid@locale@std@@QEAA_KXZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??_7?$basic_ios@DU?$char_traits@D@std@@@std@@6B@` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??_7?$basic_ios@_WU?$char_traits@_W@std@@@std@@6B@` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `??_7ios_base@std@@6B@` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Fiopen@std@@YAPEAU_iobuf@@PEBDHH@Z` | HLE | `nonbigr-hle/src/modules/files.rs:766` | no |  |
| `MSVCP140.dll` | `?_Fiopen@std@@YAPEAU_iobuf@@PEB_WHH@Z` | HLE wrapper | `nonbigr-hle/src/modules/files.rs:767` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `MSVCP140.dll` | `?_Getcat@?$codecvt@DDU_Mbstatet@@@std@@SA_KPEAPEBVfacet@l...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Getcat@?$ctype@_W@std@@SA_KPEAPEBVfacet@locale@2@PEBV42@@Z` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Getgloballocale@locale@std@@CAPEAV_Locimp@12@XZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Gninc@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IE...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Id_cnt@id@locale@std@@0HA` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Init@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IEA...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Init@locale@std@@CAPEAV_Locimp@12@_N@Z` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Ios_base_dtor@ios_base@std@@CAXPEAV12@@Z` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Ipfx@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAA_...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Lock@?$basic_streambuf@DU?$char_traits@D@std@@@std@@UEA...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Lock@?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@U...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Makeloc@_Locimp@locale@std@@CAPEAV123@AEBV_Locinfo@3@HP...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_New_Locimp@_Locimp@locale@std@@CAPEAV123@_N@Z` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Osfx@?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAXXZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Osfx@?$basic_ostream@_WU?$char_traits@_W@std@@@std@@QEA...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Pninc@?$basic_streambuf@DU?$char_traits@D@std@@@std@@IE...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Pninc@?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Random_device@std@@YAIXZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Syserror_map@std@@YAPEBDH@Z` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Throw_C_error@std@@YAXH@Z` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Unlock@?$basic_streambuf@DU?$char_traits@D@std@@@std@@U...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Unlock@?$basic_streambuf@_WU?$char_traits@_W@std@@@std@...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Winerror_map@std@@YAHH@Z` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Xbad_alloc@std@@YAXXZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Xbad_function_call@std@@YAXXZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Xinvalid_argument@std@@YAXPEBD@Z` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Xlength_error@std@@YAXPEBD@Z` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Xout_of_range@std@@YAXPEBD@Z` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?_Xruntime_error@std@@YAXPEBD@Z` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?always_noconv@codecvt_base@std@@QEBA_NXZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?classic@locale@std@@SAAEBV12@XZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?clear@?$basic_ios@DU?$char_traits@D@std@@@std@@QEAAXH_N@Z` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?flush@?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAA...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?flush@?$basic_ostream@_WU?$char_traits@_W@std@@@std@@QEA...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?getloc@?$basic_streambuf@DU?$char_traits@D@std@@@std@@QE...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?getloc@ios_base@std@@QEBA?AVlocale@2@XZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?good@ios_base@std@@QEBA_NXZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?id@?$codecvt@DDU_Mbstatet@@@std@@2V0locale@2@A` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?id@?$ctype@_W@std@@2V0locale@2@A` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?imbue@?$basic_ios@DU?$char_traits@D@std@@@std@@QEAA?AVlo...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?imbue@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEA...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?imbue@?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@M...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?in@?$codecvt@DDU_Mbstatet@@@std@@QEBAHAEAU_Mbstatet@@PEB...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?init@?$basic_ios@DU?$char_traits@D@std@@@std@@IEAAXPEAV?...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?out@?$codecvt@DDU_Mbstatet@@@std@@QEBAHAEAU_Mbstatet@@PE...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?read@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAAE...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?sbumpc@?$basic_streambuf@DU?$char_traits@D@std@@@std@@QE...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?seekg@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAA...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?seekg@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAAA...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?setbuf@?$basic_streambuf@DU?$char_traits@D@std@@@std@@ME...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?setbuf@?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?setstate@?$basic_ios@DU?$char_traits@D@std@@@std@@QEAAXH...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?setstate@?$basic_ios@_WU?$char_traits@_W@std@@@std@@QEAA...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?showmanyc@?$basic_streambuf@DU?$char_traits@D@std@@@std@...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?showmanyc@?$basic_streambuf@_WU?$char_traits@_W@std@@@st...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?sputc@?$basic_streambuf@DU?$char_traits@D@std@@@std@@QEA...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?sputc@?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@Q...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?sync@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEAAHXZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?sync@?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@ME...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?tellg@?$basic_istream@DU?$char_traits@D@std@@@std@@QEAA?...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?tellp@?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAA?...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?uflow@?$basic_streambuf@DU?$char_traits@D@std@@@std@@MEA...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?uflow@?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@M...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?uncaught_exception@std@@YA_NXZ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?unshift@?$codecvt@DDU_Mbstatet@@@std@@QEBAHAEAU_Mbstatet...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?widen@?$ctype@_W@std@@QEBA_WD@Z` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?write@?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAA...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?xsgetn@?$basic_streambuf@DU?$char_traits@D@std@@@std@@ME...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?xsgetn@?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?xsputn@?$basic_streambuf@DU?$char_traits@D@std@@@std@@ME...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `?xsputn@?$basic_streambuf@_WU?$char_traits@_W@std@@@std@@...` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `_Mtx_destroy_in_situ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `_Mtx_init_in_situ` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `_Mtx_lock` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `_Mtx_unlock` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `_Query_perf_counter` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `_Query_perf_frequency` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MSVCP140.dll` | `_Xtime_get_ticks` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `CreateDirectoryW` | HLE wrapper | `nonbigr-hle/src/modules/files.rs:406` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-file-l1-1-0.dll` | `CreateFileW` | HLE | `nonbigr-hle/src/modules/files.rs:288` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `DeleteFileW` | HLE wrapper | `nonbigr-hle/src/modules/files.rs:373` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-file-l1-1-0.dll` | `FileTimeToLocalFileTime` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `FindClose` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `FindFirstFileW` | HLE wrapper | `nonbigr-hle/src/modules/files.rs:475` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-file-l1-1-0.dll` | `FindNextFileW` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `FlushFileBuffers` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `GetDiskFreeSpaceExW` | HLE wrapper | `nonbigr-hle/src/modules/files.rs:432` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-file-l1-1-0.dll` | `GetFileAttributesA` | HLE | `nonbigr-hle/src/modules/files.rs:391` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `GetFileAttributesExW` | HLE wrapper | `nonbigr-hle/src/modules/files.rs:414` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-file-l1-1-0.dll` | `GetFileAttributesW` | HLE wrapper | `nonbigr-hle/src/modules/files.rs:427` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-file-l1-1-0.dll` | `GetFileSizeEx` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `GetFileTime` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `LocalFileTimeToFileTime` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `ReadFile` | HLE | `nonbigr-hle/src/modules/files.rs:561` | yes (72) |  |
| `api-ms-win-core-file-l1-1-0.dll` | `RemoveDirectoryW` | HLE wrapper | `nonbigr-hle/src/modules/files.rs:378` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-file-l1-1-0.dll` | `SetEndOfFile` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `SetFileAttributesW` | HLE wrapper | `nonbigr-hle/src/modules/files.rs:383` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-file-l1-1-0.dll` | `SetFilePointerEx` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `SetFileTime` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l1-1-0.dll` | `WriteFile` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-localization-l1-2-3.dll` | `GetUserDefaultGeoName` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-errorhandling-l1-1-0.dll` | `GetLastError` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-errorhandling-l1-1-0.dll` | `SetUnhandledExceptionFilter` | HLE wrapper | `nonbigr-hle/src/modules/kernel.rs:303` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-errorhandling-l1-1-0.dll` | `UnhandledExceptionFilter` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-handle-l1-1-0.dll` | `CloseHandle` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processenvironment-l1-1-0.dll` | `GetCommandLineA` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no | the host function since NonbigR's runtime base (2026-12-07); the previous runtime had its own |
| `xmem.dll` | `XMemAlloc` | HLE | `nonbigr-hle/src/modules/xmem.rs:622` | no |  |
| `xmem.dll` | `XMemAllocDefault` | HLE (partial) | `nonbigr-hle/src/modules/xmem.rs:646` | no | blocks come from the host heap, above 2^40 where the console's lie below; no ray-tracing structure is seen built in this memory |
| `xmem.dll` | `XMemAllocatePhysicalPages` | HLE | `nonbigr-hle/src/modules/xmem.rs:1007` | no |  |
| `xmem.dll` | `XMemFree` | HLE | `nonbigr-hle/src/modules/xmem.rs:634` | no |  |
| `xmem.dll` | `XMemFreeDefault` | HLE | `nonbigr-hle/src/modules/xmem.rs:681` | no |  |
| `xmem.dll` | `XMemFreePhysicalPages` | HLE | `nonbigr-hle/src/modules/xmem.rs:1085` | no |  |
| `xmem.dll` | `XMemGetWorkingSetStatistics` | HLE (partial) | `nonbigr-hle/src/modules/xmem.rs:1768` | no | fills every field whatever the flags; use is not split by bandwidth class (GPU-optimal use reads 0) |
| `xmem.dll` | `XMemIsToolsMemAvailable` | HLE | `nonbigr-hle/src/modules/xmem.rs:708` | no | returns 0: a retail console has no tools memory, so this is its whole answer |
| `xmem.dll` | `XMemMapPhysicalPages` | HLE | `nonbigr-hle/src/modules/xmem.rs:1101` | no |  |
| `xmem.dll` | `XMemMapPhysicalPagesScatter` | HLE | `nonbigr-hle/src/modules/xmem.rs:1269` | no |  |
| `xmem.dll` | `XMemTransferMemory` | HLE | `nonbigr-hle/src/modules/xmem.rs:1818` | no |  |
| `xmem.dll` | `XMemVirtualAlloc` | HLE (partial) | `nonbigr-hle/src/modules/xmem.rs:355` | yes (60) | committing part of a 64 KiB-page reservation later would fail (the title's 23 calls never do) |
| `api-ms-win-core-memory-l1-1-0.dll` | `VirtualAlloc` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-memory-l1-1-0.dll` | `VirtualFree` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no | the host function since NonbigR's runtime base (2026-12-07); the previous runtime had its own |
| `api-ms-win-core-memory-l1-1-0.dll` | `VirtualQueryEx` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-localization-l1-2-0.dll` | `FormatMessageA` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-localization-l1-2-0.dll` | `GetUserDefaultLocaleName` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-localization-l1-2-0.dll` | `LocaleNameToLCID` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `AcquireSRWLockExclusive` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `CreateEventA` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `CreateEventW` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `CreateMutexA` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `CreateSemaphoreExW` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `DeleteCriticalSection` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `EnterCriticalSection` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `InitializeCriticalSection` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `InitializeCriticalSectionAndSpinCount` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `LeaveCriticalSection` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `ReleaseMutex` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `ReleaseSRWLockExclusive` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `ReleaseSemaphore` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `ResetEvent` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `SetEvent` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `WaitForSingleObject` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-1-0.dll` | `WaitForSingleObjectEx` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-psm-appnotify-l1-1-0.dll` | `RegisterAppStateChangeNotification` | HLE | `nonbigr-hle/src/modules/lifecycle.rs:124` | no |  |
| `api-ms-win-core-psm-appnotify-l1-1-0.dll` | `UnregisterAppStateChangeNotification` | HLE | `nonbigr-hle/src/modules/lifecycle.rs:132` | no |  |
| `api-ms-win-core-psm-appnotify-l1-1-1.dll` | `RegisterAppConstrainedChangeNotification` | HLE | `nonbigr-hle/src/modules/lifecycle.rs:136` | no |  |
| `api-ms-win-core-psm-appnotify-l1-1-1.dll` | `UnregisterAppConstrainedChangeNotification` | HLE | `nonbigr-hle/src/modules/lifecycle.rs:142` | no |  |
| `api-ms-win-core-processthreads-l1-1-1.dll` | `GetCurrentThreadStackLimits` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processthreads-l1-1-1.dll` | `IsProcessorFeaturePresent` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processtopology-l1-1-0.dll` | `GetThreadGroupAffinity` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-processtopology-l1-1-0.dll` | `SetThreadGroupAffinity` | HLE | `nonbigr-hle/src/modules/placement.rs:502` | no |  |
| `api-ms-win-core-synch-l1-2-0.dll` | `Sleep` | HLE wrapper | `nonbigr-hle/src/modules/waits.rs:25` | no | counts the title's sleeps by caller (frame pacing), then the host call |
| `api-ms-win-core-sysinfo-l1-1-0.dll` | `GetLocalTime` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-sysinfo-l1-1-0.dll` | `GetLogicalProcessorInformation` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-sysinfo-l1-1-0.dll` | `GetSystemTime` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-sysinfo-l1-1-0.dll` | `GetSystemTimeAsFileTime` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-sysinfo-l1-1-0.dll` | `GetTickCount64` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-sysinfo-l1-1-0.dll` | `GlobalMemoryStatusEx` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no | the host function since NonbigR's runtime base (2026-12-07); the previous runtime had its own |
| `api-ms-win-core-debug-l1-1-0.dll` | `IsDebuggerPresent` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-debug-l1-1-0.dll` | `OutputDebugStringA` | HLE wrapper | `nonbigr-hle/src/modules/kernel.rs:219` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-windowserrorreporting-l1-1-0.dll` | `WerRegisterFile` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no | the host function since NonbigR's runtime base (2026-12-07); the previous runtime had its own |
| `d3d12_xs.dll` | `D3D12ConfigureVirtualMemoryX` | HLE | `nonbigr-hle/src/modules/d3d12x.rs:72` | no |  |
| `d3d12_xs.dll` | `D3D12SerializeVersionedRootSignature` | HLE wrapper | `nonbigr-hle/src/modules/d3d12x.rs:84` | no | console-only flags taken off, then the host function with every version (1.0, 1.1, 1.2) as given; E_NOTIMPL only without a host `d3d12.dll`, which Windows 10 and 11 always have |
| `d3d12_xs.dll` | `D3D12XboxCreateDevice` | HLE | `nonbigr-hle/src/modules/d3d12x.rs:76` | no |  |
| `ADVAPI32.dll` | `RegCloseKey` | HLE wrapper | `nonbigr-hle/src/modules/xsystem.rs:262` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `ADVAPI32.dll` | `RegOpenKeyW` | HLE wrapper | `nonbigr-hle/src/modules/xsystem.rs:198` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `ADVAPI32.dll` | `RegQueryValueExW` | HLE | `nonbigr-hle/src/modules/xsystem.rs:220` | no |  |
| `ext-ms-win-rtcore-ntuser-window-ansi-l1-1-0.dll` | `CreateWindowExA` | HLE | `nonbigr-hle/src/modules/lifecycle.rs:180` | no |  |
| `ext-ms-win-rtcore-ntuser-window-ansi-l1-1-0.dll` | `DefWindowProcA` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `ext-ms-win-rtcore-ntuser-window-ansi-l1-1-0.dll` | `RegisterClassExA` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `ext-ms-win-rtcore-ntuser-window-l1-1-0.dll` | `ShowWindow` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `ext-ms-win-rtcore-ntuser-message-ansi-l1-1-0.dll` | `DispatchMessageA` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `ext-ms-win-rtcore-ntuser-message-ansi-l1-1-0.dll` | `PeekMessageA` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `ext-ms-win-rtcore-ntuser-message-l1-1-0.dll` | `TranslateMessage` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `WS2_32.dll` | `#111 (WSAGetLastError)` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `WS2_32.dll` | `#115 (WSAStartup)` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `WS2_32.dll` | `#151 (__WSAFDIsSet)` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `WS2_32.dll` | `#1 (accept)` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#2 (bind)` | HLE | `nonbigr-hle/src/modules/net.rs:516` | n/a (common word) |  |
| `WS2_32.dll` | `#3 (closesocket)` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#4 (connect)` | HLE wrapper | `nonbigr-hle/src/modules/audio.rs:1452` | n/a (common word) | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `WS2_32.dll` | `freeaddrinfo` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `getaddrinfo` | HLE wrapper | `nonbigr-hle/src/modules/net.rs:540` | n/a (common word) | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `WS2_32.dll` | `#52 (gethostbyname)` | HLE wrapper | `nonbigr-hle/src/modules/net.rs:608` | n/a (common word) | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `WS2_32.dll` | `#57 (gethostname)` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#6 (getsockname)` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#7 (getsockopt)` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#9 (htons)` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#11 (inet_addr)` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `WS2_32.dll` | `#10 (ioctlsocket)` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#13 (listen)` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#16 (recv)` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#17 (recvfrom)` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#18 (select)` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#19 (send)` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#20 (sendto)` | HLE wrapper | `nonbigr-hle/src/modules/net.rs:440` | n/a (common word) | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `WS2_32.dll` | `#21 (setsockopt)` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#22 (shutdown)` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `WS2_32.dll` | `#23 (socket)` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-core-string-l1-1-0.dll` | `MultiByteToWideChar` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-string-l1-1-0.dll` | `WideCharToMultiByte` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-file-l2-1-0.dll` | `MoveFileExW` | HLE wrapper | `nonbigr-hle/src/modules/files.rs:502` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-core-timezone-l1-1-0.dll` | `FileTimeToSystemTime` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-timezone-l1-1-0.dll` | `SystemTimeToFileTime` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-sysinfo-l1-2-0.dll` | `GetSystemTimePreciseAsFileTime` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-com-l1-1-0.dll` | `CoCreateGuid` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-com-l1-1-0.dll` | `CoCreateInstance` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-com-l1-1-0.dll` | `CoInitializeEx` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-com-l1-1-0.dll` | `CoTaskMemFree` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-com-l1-1-0.dll` | `CoUninitialize` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-com-l1-1-0.dll` | `PropVariantClear` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-com-l1-1-0.dll` | `StringFromGUID2` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MFPlat.DLL` | `MFCreateAttributes` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MFPlat.DLL` | `MFCreateMediaType` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MFPlat.DLL` | `MFCreateSourceResolver` | HLE | `nonbigr-hle/src/modules/media.rs:438` | no |  |
| `MFPlat.DLL` | `MFGetSystemTime` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MFPlat.DLL` | `MFShutdown` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MFPlat.DLL` | `MFStartup` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `MFReadWrite.dll` | `MFCreateSourceReaderFromMediaSource` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpAddRequestHeaders` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpCloseHandle` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpConnect` | HLE wrapper | `nonbigr-hle/src/modules/net.rs:721` | no | network guard (loopback only, as `connect`), then host |
| `WINHTTP.dll` | `WinHttpCrackUrl` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpOpen` | HLE wrapper | `nonbigr-hle/src/modules/net.rs:742` | no | network guard: no proxy (only loopback is reachable, which needs none), then host |
| `WINHTTP.dll` | `WinHttpOpenRequest` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpQueryDataAvailable` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpQueryHeaders` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpReadData` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpReceiveResponse` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpSendRequest` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpSetOption` | HLE wrapper | `nonbigr-hle/src/modules/net.rs:762` | no | network guard: WINHTTP_OPTION_PROXY accepted and unused, every other option to host |
| `WINHTTP.dll` | `WinHttpSetStatusCallback` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpSetTimeouts` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `WINHTTP.dll` | `WinHttpWriteData` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-rtlsupport-l1-1-0.dll` | `RtlCaptureContext` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-rtlsupport-l1-1-0.dll` | `RtlLookupFunctionEntry` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-rtlsupport-l1-1-0.dll` | `RtlVirtualUnwind` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-2-1.dll` | `CreateSemaphoreW` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-synch-l1-2-1.dll` | `WaitForMultipleObjects` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-libraryloader-l1-2-1.dll` | `LoadLibraryW` | HLE | `nonbigr-hle/src/modules/kernel.rs:143` | no |  |
| `GameInput.dll` | `#1 (GameInputCreate)` | HLE | `nonbigr-hle/src/modules/gameinput.rs:1113` | yes (10) |  |
| `api-ms-win-core-string-obsolete-l1-1-0.dll` | `lstrcmpW` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `chad.dll` | `XDspActivate` | HLE | `nonbigr-hle/src/modules/dsp.rs:243` | no |  |
| `chad.dll` | `XDspConnectWithMaximumStreamLimit` | HLE | `nonbigr-hle/src/modules/dsp.rs:186` | no |  |
| `chad.dll` | `XDspDeactivate` | HLE | `nonbigr-hle/src/modules/dsp.rs:303` | no |  |
| `chad.dll` | `XDspDisconnect` | HLE | `nonbigr-hle/src/modules/dsp.rs:221` | no |  |
| `chad.dll` | `XDspSubmitCommand` | HLE | `nonbigr-hle/src/modules/dsp.rs:329` | no |  |
| `xg_xs.dll` | `XGCreateTextureComputer` | HLE | `nonbigr-hle/src/modules/xg.rs:104` | no |  |
| `xg_xs.dll` | `XGSuggestSwizzleMode` | HLE | `nonbigr-hle/src/modules/xg.rs:72` | no | answers every description (the mode the title then stores and our texture computer reads back); E_INVALIDARG only for a null pointer |
| `XboxBvhBuilder.dll` | `??0XboxBvhBuilder@@QEAA@PEAUID3D12Device11@@_N@Z` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | replaced by HLE only with NONBIGR_HW_RT=1; size queries may be wrapped (run.rs:1078) |
| `XboxBvhBuilder.dll` | `??1XboxBvhBuilder@@QEAA@XZ` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | replaced by HLE only with NONBIGR_HW_RT=1; size queries may be wrapped (run.rs:1078) |
| `XboxBvhBuilder.dll` | `?BuildRaytracingAccelerationStructureBatched2X@XboxBvhBui...` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | replaced by HLE only with NONBIGR_HW_RT=1; size queries may be wrapped (run.rs:1078) |
| `XboxBvhBuilder.dll` | `?CopyRaytracingAccelerationStructure@XboxBvhBuilder@@QEAA...` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | replaced by HLE only with NONBIGR_HW_RT=1; size queries may be wrapped (run.rs:1078) |
| `XboxBvhBuilder.dll` | `?GetRaytracingAccelerationStructurePrebuildInfo@XboxBvhBu...` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | replaced by HLE only with NONBIGR_HW_RT=1; size queries may be wrapped (run.rs:1078) |
| `XboxBvhBuilder.dll` | `?RehydrateRaytracingAccelerationStructureBatched2X@XboxBv...` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | replaced by HLE only with NONBIGR_HW_RT=1; size queries may be wrapped (run.rs:1078) |
| `XboxBvhBuilder.dll` | `?Set64BitMortonCodes@XboxBvhBuilder@@QEAAX_N@Z` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | replaced by HLE only with NONBIGR_HW_RT=1; size queries may be wrapped (run.rs:1078) |
| `XCRDAPI.dll` | `DStorageGetFactory` | HLE | `nonbigr-hle/src/modules/dstorage.rs:65` | no |  |
| `amd_fidelityfx_loader_xbox.dll` | `ffxCreateContext` | title -> HLE (DLSS) | `nonbigr-runtime/src/run.rs:452 (to nonbigr-gpu/src/dlss.rs)` | yes (10) | interposed when NONBIGR_DLSS / frame generation is on (observed in logs) |
| `amd_fidelityfx_loader_xbox.dll` | `ffxDestroyContext` | title -> HLE (DLSS) | `nonbigr-runtime/src/run.rs:452 (to nonbigr-gpu/src/dlss.rs)` | yes (10) | interposed when NONBIGR_DLSS / frame generation is on (observed in logs) |
| `amd_fidelityfx_loader_xbox.dll` | `ffxDispatch` | title -> HLE (DLSS) | `nonbigr-runtime/src/run.rs:452 (to nonbigr-gpu/src/dlss.rs)` | yes (10) | interposed when NONBIGR_DLSS / frame generation is on (observed in logs) |
| `amd_fidelityfx_loader_xbox.dll` | `ffxQuery` | title -> HLE (DLSS) | `nonbigr-runtime/src/run.rs:452 (to nonbigr-gpu/src/dlss.rs)` | yes (10) | interposed when NONBIGR_DLSS / frame generation is on (observed in logs) |
| `libHttpClient.GDK.dll` | `HCCleanupAsync` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallCloseHandle` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallCreate` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallDuplicateHandle` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallGetRequestUrl` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallPerformAsync` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestGetHeaderAtIndex` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestGetNumHeaders` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestGetRequestBodyBytes` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestGetRetryAllowed` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestGetRetryCacheId` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestGetRetryDelay` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestGetTimeout` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestGetTimeoutWindow` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestGetUrl` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestSetHeader` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestSetRequestBodyBytes` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestSetRequestBodyString` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestSetRetryAllowed` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestSetRetryCacheId` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestSetRetryDelay` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestSetTimeout` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestSetTimeoutWindow` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallRequestSetUrl` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallResponseGetHeader` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallResponseGetHeaderAtIndex` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallResponseGetNetworkErrorCode` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallResponseGetNumHeaders` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallResponseGetPlatformNetworkErrorMessage` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallResponseGetResponseBodyBytes` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallResponseGetResponseBodyBytesSize` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallResponseGetResponseString` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallResponseGetStatusCode` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCHttpCallSetTracing` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCInitialize` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCSettingsGetTraceLevel` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCTraceImplMessage` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `libHttpClient.GDK.dll` | `HCTraceSetEtwEnabled` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no |  |
| `api-ms-win-core-namedpipe-l1-1-0.dll` | `SetNamedPipeHandleState` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-namedpipe-l1-1-0.dll` | `WaitNamedPipeW` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `xapu.dll` | `XApuConnect` | HLE | `nonbigr-hle/src/modules/apu.rs:315` | no | all three processing kinds of `XApuProcessType` (DecodeOpus, DecodeConvertOpus, ConvertPCM); None and values outside the enum are E_INVALIDARG |
| `xapu.dll` | `XApuDequeueResult` | HLE | `nonbigr-hle/src/modules/apu.rs:879` | no |  |
| `xapu.dll` | `XApuDisconnect` | HLE | `nonbigr-hle/src/modules/apu.rs:400` | no |  |
| `xapu.dll` | `XApuEnqueueCommand` | HLE | `nonbigr-hle/src/modules/apu.rs:425` | no |  |
| `xapu.dll` | `XApuGetResultCount` | HLE | `nonbigr-hle/src/modules/apu.rs:900` | no |  |
| `AcpHal.dll` | `AcpHalAllocateShapeContexts` | HLE | `nonbigr-hle/src/modules/audio.rs:478` | no |  |
| `AcpHal.dll` | `AcpHalCreate` | HLE | `nonbigr-hle/src/modules/audio.rs:1550` | no |  |
| `AcpHal.dll` | `AcpHalReleaseShapeContexts` | HLE | `nonbigr-hle/src/modules/audio.rs:517` | no |  |
| `AcpHal.dll` | `ApuAlloc` | HLE | `nonbigr-hle/src/modules/audio.rs:374` | no |  |
| `AcpHal.dll` | `ApuCreateHeap` | HLE (partial) | `nonbigr-hle/src/modules/audio.rs:318` | no | the heap's two sizes are not enforced as limits (its blocks are allocated one by one) |
| `AcpHal.dll` | `ApuFree` | HLE | `nonbigr-hle/src/modules/audio.rs:448` | no |  |
| `AcpHal.dll` | `ApuIsVirtualAddressValid` | HLE | `nonbigr-hle/src/modules/audio.rs:456` | no |  |
| `AcpHal.dll` | `ApuMapApuAddress` | HLE | `nonbigr-hle/src/modules/audio.rs:334` | no |  |
| `AcpHal.dll` | `ApuMapVirtualAddress` | HLE | `nonbigr-hle/src/modules/audio.rs:452` | no |  |
| `Bink2Scarlett.dll` | `BinkClose` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkDoFrame` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkDoFrameAsyncMulti` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkDoFrameAsyncWait` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkFreeGlobals` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkGetFrameBuffersInfo` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkGetKeyFrame` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkGetPlatformInfo` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkGoto` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkNextFrame` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkOpenWithOptions` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkPause` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkRegisterFrameBuffers` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkRequestStopAsyncThreadsMulti` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkSetMemory` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkSetOSFileCallbacks` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkSetSoundSystem` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkSetVolume` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkSetWillLoop` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkShouldSkip` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkStartAsyncThread` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkWait` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `Bink2Scarlett.dll` | `BinkWaitStopAsyncThreadsMulti` | title DLL | `nonbigr-loader/src/windows.rs:163 (WithTitleDlls)` | no | wrapped by SkipMovies only with NONBIGR_SKIP_BINK (bink.rs:349) |
| `api-ms-win-core-datetime-l1-1-1.dll` | `GetDateFormatEx` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-datetime-l1-1-1.dll` | `GetTimeFormatEx` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `bcrypt.dll` | `BCryptCloseAlgorithmProvider` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `bcrypt.dll` | `BCryptGenRandom` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `bcrypt.dll` | `BCryptOpenAlgorithmProvider` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-heap-l2-1-0.dll` | `LocalFree` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-core-interlocked-l1-1-0.dll` | `InitializeSListHead` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `_CxxThrowException` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `__C_specific_handler` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `__CxxFrameHandler3` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `__RTDynamicCast` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `__current_exception` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `__current_exception_context` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `__intrinsic_setjmp` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `__std_exception_copy` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `__std_exception_destroy` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `__std_terminate` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `__std_type_info_compare` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `_purecall` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `_set_purecall_handler` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `VCRUNTIME140.dll` | `longjmp` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `VCRUNTIME140.dll` | `memchr` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `VCRUNTIME140.dll` | `memcmp` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `VCRUNTIME140.dll` | `memcpy` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `VCRUNTIME140.dll` | `memmove` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `VCRUNTIME140.dll` | `memset` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `VCRUNTIME140.dll` | `strchr` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `VCRUNTIME140.dll` | `strrchr` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `VCRUNTIME140.dll` | `strstr` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `VCRUNTIME140.dll` | `wcsrchr` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `VCRUNTIME140_1.dll` | `__CxxFrameHandler4` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__acrt_iob_func` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__p__commode` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__stdio_common_vfprintf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__stdio_common_vfwprintf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__stdio_common_vsnwprintf_s` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__stdio_common_vsprintf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__stdio_common_vsprintf_s` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__stdio_common_vsscanf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__stdio_common_vswprintf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__stdio_common_vswprintf_s` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `__stdio_common_vswscanf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `_fseeki64` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `_get_stream_buffer_pointers` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `_set_fmode` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `_wfopen` | HLE wrapper | `nonbigr-hle/src/modules/files.rs:528` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `fclose` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `fflush` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `fgetc` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `fgetpos` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `fopen` | HLE | `nonbigr-hle/src/modules/files.rs:667` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `fputc` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `fread` | HLE wrapper | `nonbigr-hle/src/modules/files.rs:615` | n/a (common word) | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `fseek` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `fsetpos` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `ftell` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `fwrite` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `rewind` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `setvbuf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-stdio-l1-1-0.dll` | `ungetc` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `__p___argc` | HLE | `nonbigr-hle/src/modules/kernel.rs:428` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `__p___argv` | HLE | `nonbigr-hle/src/modules/kernel.rs:436` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_c_exit` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_cexit` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_configure_narrow_argv` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_crt_atexit` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_errno` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_exit` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_get_errno` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_get_narrow_winmain_command_line` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_initialize_narrow_environment` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_initialize_onexit_table` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_initterm` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_initterm_e` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_invalid_parameter_noinfo` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_invalid_parameter_noinfo_noreturn` | HLE wrapper | `nonbigr-hle/src/modules/kernel.rs:260` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_register_onexit_function` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_register_thread_local_exe_atexit_callback` | HLE | `nonbigr-hle/src/modules/kernel.rs:453` | no | taken, not handed to the host's C runtime (which keeps one per process) |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_seh_filter_exe` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_set_app_type` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_set_errno` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `_set_invalid_parameter_handler` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `abort` | HLE wrapper | `nonbigr-hle/src/modules/kernel.rs:245` | n/a (common word) | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `exit` | HLE wrapper | `nonbigr-hle/src/modules/kernel.rs:238` | n/a (common word) | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-crt-runtime-l1-1-0.dll` | `terminate` | HLE wrapper | `nonbigr-hle/src/modules/kernel.rs:253` | n/a (common word) | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-crt-locale-l1-1-0.dll` | `_configthreadlocale` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-locale-l1-1-0.dll` | `localeconv` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-time-l1-1-0.dll` | `_difftime64` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-time-l1-1-0.dll` | `_ftime64` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-time-l1-1-0.dll` | `_gmtime64` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-time-l1-1-0.dll` | `_gmtime64_s` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-time-l1-1-0.dll` | `_localtime64_s` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-time-l1-1-0.dll` | `_mkgmtime64` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-time-l1-1-0.dll` | `_mktime64` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-time-l1-1-0.dll` | `_time64` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-time-l1-1-0.dll` | `strftime` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `__setusermatherr` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `_dtest` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `_fdsign` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `_fdtest` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `acos` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `acosf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `asin` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `asinf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `atan` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `atan2` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `atan2f` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `atanf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `cbrtf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `ceilf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `cos` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `cosf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `erff` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `exp` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `exp2` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `exp2f` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `expf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `fmod` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `fmodf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `log` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `log10f` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `log2` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `log2f` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `logf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `lroundf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `modf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `modff` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `nextafterf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `nexttowardf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `pow` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `powf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `remainderf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `sin` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `sinf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `sinhf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `tan` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-math-l1-1-0.dll` | `tanf` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `_itoa` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `_strtoi64` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `_strtoui64` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `atof` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `atoi` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `atoll` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `strtod` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `strtof` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `strtol` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `strtoll` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `strtoul` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-convert-l1-1-0.dll` | `strtoull` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-filesystem-l1-1-0.dll` | `_lock_file` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-filesystem-l1-1-0.dll` | `_unlock_file` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-filesystem-l1-1-0.dll` | `_wstat64` | HLE wrapper | `nonbigr-hle/src/modules/files.rs:723` | no | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-crt-filesystem-l1-1-0.dll` | `remove` | HLE wrapper | `nonbigr-hle/src/modules/files.rs:744` | n/a (common word) | our logic first (path mapping, pseudo modules, network guard, logging), then the host call |
| `api-ms-win-crt-string-l1-1-0.dll` | `_stricmp` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `_strnicmp` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `_wcsicoll` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `_wcsnicmp` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `isalnum` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `isalpha` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `isdigit` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `islower` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `isspace` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `isxdigit` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strcat` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strcat_s` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strcmp` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strcpy` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strcpy_s` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strcspn` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strlen` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strncat` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strncmp` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strncpy` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strncpy_s` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strpbrk` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strtok` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `strtok_s` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `tolower` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `toupper` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `wcscat_s` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `wcscmp` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `wcscoll` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `wcslen` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-string-l1-1-0.dll` | `wcsncpy` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-utility-l1-1-0.dll` | `bsearch` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-utility-l1-1-0.dll` | `qsort` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-utility-l1-1-0.dll` | `rand` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-utility-l1-1-0.dll` | `srand` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-heap-l1-1-0.dll` | `_set_new_mode` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | no |  |
| `api-ms-win-crt-heap-l1-1-0.dll` | `calloc` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-heap-l1-1-0.dll` | `free` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-heap-l1-1-0.dll` | `malloc` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
| `api-ms-win-crt-heap-l1-1-0.dll` | `realloc` | host | `nonbigr-hle/src/host.rs:19 (allow-list) -> System32` | n/a (common word) |  |
