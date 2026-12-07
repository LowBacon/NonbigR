# Hardware compatibility

[Engineering index](README.md) · as of `a484699` (2026-12-07)

## What the launcher detects

Read by `system.rs` from the registry and Windows' counters. Nothing runs on the graphics card for
this.

| Item | Source | Notes |
|---|---|---|
| Processor name, logical processors (`threads`) | registry, the standard library | no physical core count, topology or instruction sets |
| Graphics cards: name, vendor, dedicated memory | registry (display adapter class) | vendor from the name (NVIDIA, AMD, Intel); no driver version, no D3D12 feature query |
| System memory: total, free | `GlobalMemoryStatusEx` | |
| Windows version and build | registry | |
| Free disk space per folder | `GetDiskFreeSpaceExW` | |
| Live: CPU use, GPU 3D-engine use, GPU memory, RAM, a process's memory | PDH counters (`monitor.rs`) | a missing counter is shown as unavailable |

`deps.rs` turns these into needs: 64-bit Windows 10/11, Direct3D 12, the VC++ runtime, enough video
memory, the game folder, cache space. `installer::older_rtx` tells RTX 20/30 cards apart for the
frame-generation choice.

## Gaps against the V1 brief

- No physical core count. The V1 brief wants worker and build-parallelism defaults derived from
  real cores, not just logical processors. Windows gives it through
  `GetLogicalProcessorInformationEx`.
- No D3D12 feature level or driver version. `nonbigr-gfxdiag` already creates D3D12 devices and
  could report the feature level of each adapter. It runs on WARP by default, so asking it is safe.

## Tested configurations

| CPU | GPU | RAM | Windows | What was run |
|---|---|---|---|---|
| AMD Ryzen 7 5800X3D (8 cores, 16 threads) | NVIDIA RTX 4070 Ti, 12 GB | see [PERFORMANCE_BASELINE.md](../PERFORMANCE_BASELINE.md) | Windows 11 Pro | launcher 0.5.0 every page (2026-12-03); all workspace tests (2026-12-07); the game, per the performance docs |
| GitHub `windows-latest` runner | none (CI) | — | Windows Server | launcher check, tests, release build |

**Untested:** AMD and Intel graphics cards, other NVIDIA generations, other CPU vendors, systems
under 16 GB of RAM, Windows 10. Nothing in this repository claims they work. The gfxdiag D3D12
checks run on WARP, Microsoft's software adapter, which every Windows 10/11 machine has.
