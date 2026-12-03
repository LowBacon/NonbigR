# Other projects that could help reach 30 fps (survey, 2026-12-02)

What other GTA VI runtime forks and outside work offer toward 30 fps in the world on this PC (RTX
4070 Ti, Ryzen 7 5800X3D). Where NonbigR stands: 13.7-20.5 fps; one CPU thread prepares each frame
for 45-61 ms while the card idles 38-41 ms. Anything that helps must shorten that thread's work
or move it to other threads.

Other people's figures below come from other hardware and are their claims, not NonbigR
measurements.

## What is still reachable

On 2026-12-01 Take-Two's DMCA notices took down VIctory, VIctory-NVIDIA, fxceless/victory-fork,
DexNom/VIctory and thousands of forks (GitHub answers HTTP 451). Checked 2026-12-02 with the GitHub
API:

| Repository | State | What it has |
|---|---|---|
| [Itsbatt/victory-unified](https://github.com/Itsbatt/victory-unified) (GPL-3.0) | up, last push 2026-11-26 | fxceless's fork merged with avatarmanz/VIctory-7900XTX's "renderer ports" 1, 2, 5, 6 and 7, Belobug's and DexNom's changes |
| [RipcuBAN/victory-fork](https://github.com/RipcuBAN/victory-fork) | up, last push 2026-11-28 | its own line; about 11 fps in the world, submitting thread the limit (65-87 ms a frame) |
| avatarmanz/VIctory-7900XTX, Belobug/VIctory-Belobug-AMD | 404 (gone) | their work lives on in victory-unified |
| trustno1-coder/VIctory-NVIDIA, fxceless/victory-fork, DexNom/VIctory, MartinIndra02/victory-gta6 | 451 | |

One outlet reports a VIctory-NVIDIA copy on Codeberg; no Codeberg page was found to confirm it.

## victory-unified's renderer ports, checked against NonbigR's runtime

victory-unified reports, on an i9-12900K with a Radeon RX 7900 XTX, a city street at about 45 ms a
frame (about 22 fps) with ports 1, 2, 5, 6 and 7 on and the Series S profile, against 57-75 ms
before the ports. On its RTX 3070 test machine the open world ran at 2-3 fps.

| Port | What it does | In NonbigR's runtime | Verdict |
|---|---|---|---|
| 1 `VICTORY_PORT_CONSTANTS` | The title's 185 MB 32-bit graphics heap opened as a D3D12 heap from its own pages (`OpenExistingHeapFromAddress1`): no refreshes for it (17 MB a frame in ~600 pieces) | Already in (`port.rs`). In every NonbigR run it refuses: the heap is one section in two runs ("Scattered"), because xmem's page arranging is off unless the switch is set | **Not on NVIDIA.** Upstream measured it working on this card's family: the card then reads the title's memory over the PCIe bus, 2.6-3.3 fps against 18.5-18.9 with it off (run tb-next2, 2026-11-30, noted in `xmem.rs`) |
| 5 `VICTORY_PORT_CBV` | Shaders read constant buffers as raw bytes, in place (~23,000 copies a frame to 0) | Already in (`port_cbv.rs`) | Builds on port 1: same bus problem |
| 2 `VICTORY_PORT_DESCRIPTORS` | Descriptors read in place | Not in | In place again; untested on NVIDIA, same risk |
| 6 `VICTORY_PORT_GUARD` | One shared lock for faults and refreshes; the refresh planning of a submission done per list on the helper threads | Not in; NonbigR's `refresh_front` already went another way (one lock-free pass, a parallel sift) | Reported 47.2 to 45.1 ms there. Worth porting only if a profile shows the planning on the submitting thread |
| 7 `VICTORY_PORT_JOURNAL` | The write journal in 64 locked parts | Not in | Reported 45.8 to 45.1 ms there; small |

Per-range locks for mapping changes (DexNom's idea) are already in NonbigR's runtime
(`rangelock.rs`). Belobug's hoisted indirect-draw clamps (`VICTORY_HOIST_CLAMPS`) are not, and
victory-unified itself turns them off on NVIDIA (per-frame list-split stalls).

## Levers found

1. **The title's Series S profile** (`--series-s`; 1280x720 inside). NonbigR's runtime supports it,
   but every NonbigR bench so far ran the Series X profile. victory-unified measured Series S faster
   than Series X, with different ports on in each, so the share due to the profile is not known.
   It costs picture quality. victory-unified's RTX 3070 hit `0x887A0001` in FidelityFX FSR 4 with it.
   **Next: one Series S run and one Series X control run** (`bench/measure-next.sh seriess`).
2. **A sampling profile of the submitting thread** before porting anything else (port 6, or a new
   change): what inside the 12-15 ms of refreshes and 19 ms of copies a frame holds it.

## Outside work on write tracking

Windows offers `GetWriteWatch` and guard pages to learn which pages a program wrote. PIX's
`ID3D12ManualWriteTrackingResource` is for debuggers only. Wine's Linux work (userfaultfd
asynchronous write-protect, soft-dirty bits) solves the same problem on another kernel and does not
apply here. Nothing found replaces the write watch on Windows.

## Update 2026-12-03: four more NVIDIA builds, PortWatch, and a profile to try

Other people's figures below are theirs, on their PCs; nothing here was measured on NonbigR (the
game was not started).

| Repository (all GPL-3.0) | Their PC | Their figure | What NonbigR can use |
|---|---|---|---|
| [0Arbor0/Arbor-mix](https://github.com/0Arbor0/Arbor-mix), v1.0.1, 2026-12-02 | RTX 5070 Ti, Ryzen 7 9700X | **31.0 fps**, mean of 3 runs, no frame over 100 ms, worst 91 ms, ~19.5 ms CPU a frame (Series X, 1440p, DLSS Quality, no frame generation) | Same parent as NonbigR's runtime (VIctory-NVIDIA). Its gain is a **measured profile**: 12 of its 14 switches are already in NonbigR's runtime. Now in the launcher as the **Steady** preset (below) |
| [ToLIManl/VIctory-Hydra](https://github.com/ToLIManl/VIctory-Hydra), v2.1 | RTX 3060, Ryzen 5 5600X | 15.8-22.2 fps native (32-44 with FSR 3 frame generation) | Memory and boot time on small PCs; `VICTORY_PIPELINE_WAIT_MS` 30, `VICTORY_NAN_SCRUB` (both already in NonbigR) |
| [Lesloo/longroad](https://github.com/Lesloo/longroad), daily | RTX 5080 | no NVIDIA figure in its README (an RX 9070 XT tester: 18.9 fps) | Memory work for 12 GB cards (texture park, page windows), off by default there |
| [vix0e0e/VIctory-LITE](https://github.com/vix0e0e/VIctory-LITE) | GTX 1650 4 GB | 6.9-8 fps | Tuned for 4 GB cards; nothing for this PC |
| [RipcuBAN/victory-fork](https://github.com/RipcuBAN/victory-fork) 39aff20, 2026-12-02 | | | Its submitting-thread savings (lock-free pending check, `make_waiting` early out, the heap pass aside) are already in NonbigR's runtime |

[PortWatch](https://portwatch-vi.xyz/) (tracker updated 2026-12-03): VIctory-NVIDIA was verified there
at 20 fps without frame generation (RTX 5070, Ryzen 7 9800X3D) before the takedown; Kelvaroq
about 10 fps (RTX 4090); XCL menus at 30 fps.

### Arbor-mix's profile against NonbigR's runtime

The settings that differ, for the switches Arbor-mix turns on: `VICTORY_SUBMIT_SPLIT=1`,
`VICTORY_FORCE_PRESSURE=1` (ported to NonbigR's runtime 2026-12-03, off by default),
`VICTORY_THIN_THREADS=6`, `VICTORY_CARD_WINDOWS_MB=1024`, `VICTORY_WINDOWS_BAR_MB=3072`,
`VICTORY_CARD_CPU_HEAP=1`, `VICTORY_PARTIAL_WRITTEN=1`, `VICTORY_PIPELINE_WAIT_MS=25`,
`VICTORY_TEXTURE_CATCHUP=0`, `VICTORY_TEXTURE_STAGE_MS=16`, and it leaves out the memory stack
NonbigR's profile turns on (`VICTORY_SLOT_EVICT`, `VICTORY_ALLOCATOR_TRIM`, `VICTORY_BUDGET_PACK`).
The launcher's **Steady** preset sends exactly these.

A caution from this project's own runs: two of these switches were tried before, in a sweep on
the frozen save (2026-12-01, the older runtime `victory-nvidia4`, one short run each), and both
runs were slower than the baselines (16.5 and 18.9 fps): `VICTORY_SUBMIT_SPLIT=1` together with
`VICTORY_ASK_FIRST=1` and `VICTORY_OFF_LINE=1` at 14.2 fps, and `VICTORY_THIN_THREADS=6` together
with `VICTORY_WIDE_THREADS=4` and `VICTORY_LAND_THREADS=2` at 14.8. Single runs with other
switches beside, so not a verdict on Steady; the `steady` step of the measurement script settles it.

`VICTORY_PORT_L0` (the title's 32-bit graphics heap as a CUSTOM write-back L0 heap at its own
addresses, with `VICTORY_PORT_CONSTANTS`) is ported since (runtime `e403230d`, off by default),
built and unit-tested, not yet run in the game: [PORT_L0_PLAN.md](PORT_L0_PLAN.md). Without it,
the in-place constants heap reads over the bus on NVIDIA (2.6-3.3 fps upstream): Steady leaves
port 1 off.

Arbor-mix's read-back pool (`VICTORY_READBACK_POOL`) is covered: NonbigR's runtime already keeps
read-back buffers, more of them (`Host::read_back_buffer`, and the texture read-backs in
`texback.rs`).

### Where the submitting thread's time goes (profile of 2026-12-01, re-read)

`bench/samples-submit.txt` (run profnew, 9,361 samples) with the time inside Windows' and the
driver's DLLs put on the function of ours that called them: waiting for the helper threads at the
end of a pass (`wide_each_scoped`) 13.9 %, the write watch's kernel call (`kernel_written`)
8.1 %, recording into command lists in the driver (`card_record`, `record_prelude`) about 12 %,
title memory reads (`soft_read`) 2.8 %. The heap pass is already off this thread.

### `VICTORY_PASSES_HOT` on this PC's processor (no game)

Upstream measured `1` (helpers woken at each submission's start) on an RTX 4090 / Ryzen 9
7950X3D: longest frame 525 to 145 ms. A new benchmark, `wide_tests::submission_wake` (24 passes a
submission, as `Host::submit`), on the Ryzen 7 5800X3D, time beyond the work per submission:

| `VICTORY_PASSES_HOT` | idle: mean / p99 / longest (us) | 14 threads busy: mean / p99 / longest (us) |
|---|---|---|
| 0 (default) | 583 / 884 / 1,302 | 767 / 4,868 / 10,206 |
| 1 | 595 / 847 / 1,157 | 962 / 9,127 / 23,443 |
| 200 | 161 / 389 / 404 | 1,070 / 3,185 / 3,850 |
| 2000 | 138 / 345 / 401 | 1,643 / 4,774 / 4,817 |

One run each, so the tails are noisy. Under load `1` was worse here; `200` cut the longest
submission from 10.2 to 3.9 ms but cost 0.3 ms in the mean. The default stays off until a game
run decides.

## Sources

- [0Arbor0/Arbor-mix](https://github.com/0Arbor0/Arbor-mix) README and `apps/victory/src/play.rs`,
  `crates/victory-gpu/src/residency.rs` (`VICTORY_FORCE_PRESSURE`, ported with credit)
- [ToLIManl/VIctory-Hydra](https://github.com/ToLIManl/VIctory-Hydra), [Lesloo/longroad](https://github.com/Lesloo/longroad),
  [vix0e0e/VIctory-LITE](https://github.com/vix0e0e/VIctory-LITE) READMEs and commit logs
- [RipcuBAN/victory-fork commit 39aff20](https://github.com/RipcuBAN/victory-fork/commit/39aff20)
- [PortWatch tracker data](https://portwatch-vi.xyz/data/tracker.json) (2026-12-03)

- [Itsbatt/victory-unified README](https://github.com/Itsbatt/victory-unified), its commits 9d723e8,
  00ab2ac, 8f02bf7, 673be0e, and `crates/victory-gpu/src/port*.rs` (read, not copied)
- [RipcuBAN/victory-fork README](https://github.com/RipcuBAN/victory-fork)
- [PortWatch VI: Take-Two takes down VIctory and its forks](https://portwatch-vi.xyz/news/2026-12-01-take-two-dmca-victory)
- [XDA: Rockstar's GTA 6 DMCA takedown](https://www.xda-developers.com/rockstars-biggest-gta-6-dmca-takedown-yet-wipes-7800-pc-ports-off-github/)
- [Digg: VIctory-NVIDIA reportedly on Codeberg](https://digg.com/gaming/0rv65e4y) (unconfirmed)
- [PIX and ID3D12ManualWriteTrackingResource](https://devblogs.microsoft.com/pix/pix-and-id3d12manualwritetrackingresource/)
- [LWN: userfaultfd asynchronous write-protect](https://lwn.net/Articles/940704)
