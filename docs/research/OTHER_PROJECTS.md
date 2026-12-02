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

## Sources

- [Itsbatt/victory-unified README](https://github.com/Itsbatt/victory-unified), its commits 9d723e8,
  00ab2ac, 8f02bf7, 673be0e, and `crates/victory-gpu/src/port*.rs` (read, not copied)
- [RipcuBAN/victory-fork README](https://github.com/RipcuBAN/victory-fork)
- [PortWatch VI: Take-Two takes down VIctory and its forks](https://portwatch-vi.xyz/news/2026-12-01-take-two-dmca-victory)
- [XDA: Rockstar's GTA 6 DMCA takedown](https://www.xda-developers.com/rockstars-biggest-gta-6-dmca-takedown-yet-wipes-7800-pc-ports-off-github/)
- [Digg: VIctory-NVIDIA reportedly on Codeberg](https://digg.com/gaming/0rv65e4y) (unconfirmed)
- [PIX and ID3D12ManualWriteTrackingResource](https://devblogs.microsoft.com/pix/pix-and-id3d12manualwritetrackingresource/)
- [LWN: userfaultfd asynchronous write-protect](https://lwn.net/Articles/940704)
