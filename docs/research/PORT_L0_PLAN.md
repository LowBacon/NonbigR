# Porting Arbor-mix's L0 heap (`VICTORY_PORT_L0`): plan

Status, 2026-12-03 (later): **ported, built and unit-tested; not run in the game.** Runtime commit
`e403230d` on `nonbigr/nvidia6` (the 44th of the patch), off by default: it acts only with
`VICTORY_PORT_CONSTANTS=1 VICTORY_PORT_L0=1`. Steps 1-3 below are done; step 4 (the game check)
waits for the user's word, and no fps figure is claimed for it.

What the unit tests show (no game, the software adapter WARP):

- an L0 heap is made, mapped for the CPU and write-watched; the card reads what the CPU wrote through
  the mapping and the CPU reads what the card wrote;
- `Still` holds a counting thread (no count in 40 ms) and lets it run again;
- `groom` then the heap: the mapping lands in a hole chosen below 4 GiB (141 reservations, all of
  the address space groomed; an ignored test, run alone because it reserves the whole address
  space for a moment);
- the memory side's books: which addresses the heap holds, where a run of its section's pages is in
  it, and `shown_elsewhere` (a page of the stretch shown at another address refuses the remake).

Beyond Arbor-mix's call sites, NonbigR's own batched alias paths (`alias_constant`,
`map_aliases_by_page`) also refuse a change over the heap.

What WARP cannot show: how NVIDIA's driver places the mapping (top-down, per Arbor-mix), whether it
waits for a suspended thread, and the card's speed on the heap. Those need step 4.

## Why this one

[0Arbor0/Arbor-mix](https://github.com/0Arbor0/Arbor-mix) (GPL-3.0-or-later, same VIctory-NVIDIA
parent as NonbigR's runtime) reports 31.0 fps with about 19.5 ms of CPU time a frame on its PC (RTX
5070 Ti, Ryzen 7 9700X). NonbigR's submitting thread spends 37-52 ms a frame (run profnew,
2026-12-01, RTX 4070 Ti, Ryzen 7 5800X3D). Of Arbor-mix's profile, every switch but two is
already in NonbigR's runtime; the launcher's Steady preset sends them. `VICTORY_FORCE_PRESSURE`
is ported. The one left is `VICTORY_PORT_L0`, with `VICTORY_PORT_CONSTANTS`:

- **What renderer port 1 saves**: the title's 32-bit graphics heap (185 MB) is refreshed into
  copies on the card, 17 MB a frame in about 600 pieces, and port 5 (`VICTORY_PORT_CBV`, already
  in NonbigR's runtime) would take another ~22,000 fills a frame off. Both are work of the
  submitting thread, the limit here.
- **Why it is off in NonbigR**: in place, the heap is imported memory
  (`OpenExistingHeapFromAddress1`), which NVIDIA's driver serves 8-22 times slower to the card
  (Arbor-mix's comment); measured upstream at 2.6-3.3 fps (tb-next2, 2026-11-30), against
  18.5-18.9 with it off.
- **What L0 changes**: the heap becomes the driver's own memory, a CUSTOM heap (CPU write-back,
  memory pool L0), mapped at the title's own addresses. The card reads it as memory of its own
  kind, and the CPU-side copies go away.

How much of Arbor-mix's lower CPU time is due to this is not known: Arbor-mix gives no figure for
the L0 heap alone, and its processor is a newer generation. Only an A/B on this PC can say.

## How Arbor-mix does it

Two halves (line numbers are Arbor-mix's, 2026-12-02):

**`victory-hle/src/modules/xmem.rs`** (about 570 lines that NonbigR's lacks)

- `port_l0_on()` (1331): `VICTORY_PORT_L0=1` and port 1 on.
- `L0Heap { base, len, section, first }` in a `OnceLock` (`L0`), and `L0_TRIED` (one try a run).
- `l0_hit(at, len)`, `l0_address(slice, n)` (1354, 1360): which title pages are in the heap, and
  where; writes by page number go through it.
- `l0_remake(physical, base, ready)` (1390): once the title has mapped all of a 32-bit graphics
  reservation (one stretch, one section, pages in order), keep the pages that are not all zeros,
  unmap the views to placeholders, join and release them, and ask the card side for the heap at
  the same addresses. If it fails, the same views are mapped back; if even the addresses cannot be
  had back, the process stops (exit code 0x7C10003): the title's memory would be gone.
- Call sites: the page map/unmap/copy paths at 1010, 1055, 1108, 1740-1800, 1837, 1885 and 2100
  (each asks `l0_hit`/`l0_address` first).

**`victory-gpu/src/port.rs`** (about 500 lines)

- `port_l0_ready()` (289): the host device exists and the maker thread is started, asked before
  xmem takes its locks.
- `groom(hole, len, whole)` / `ungroom` (316, 355): reserve every other free stretch the heap would
  fit in, so the driver's mapping can only land in the hole (XCL's idea). NVIDIA's driver maps top
  down: grooming only below the hole first always missed (Arbor-mix's run p78b, 3 of 3).
- `l0_heap(device, len)` (364): `CreateHeap` CUSTOM, write-back, L0; one placed buffer over it,
  `Map`ped; returns where the driver put it.
- `Still` (411-488): every other thread of the process suspended while the heap is made and the
  title's bytes are copied in, so none sees its zeros; released after `L0_STILL` (2 s) if the driver
  needs one of them.
- A maker thread (`maker`, 530) that never ends: a thread start or end runs the DLLs' attach and
  detach, which may come into xmem while it holds its locks.
- `port_l0_make(base, len, fill)` (613): the whole sequence, then `GetWriteWatch` must read the new
  mapping (the write watch tracks title writes), then the region is opened as port 1's.
- `Region` gains `l0: bool` and `_whole: Option<ID3D12Resource>`; `forget()` keeps L0 regions
  when the title remaps over them (warned once).

## Where NonbigR's runtime differs

- `xmem.rs` is 6,230 lines here, with about 2,400 that Arbor-mix's lacks (NonbigR's own memory
  work). The call sites must be found by what they do, not by line: the same structures exist
  here (`Physical`, `Section`, `Slice`, `LOW_RESERVATIONS`, `SHOWN`, `arrange`).
- `port_on()` here reads `parse_port_mode` (1/true/on, 0/false/off; unset: off), not `== "1"`.
- `port.rs`'s `Region` here holds `section` and an `Arc<inplace::SectionView>` (our own view of the
  stretch, from `crate::inplace`), where Arbor-mix's holds the heap and the L0 flag. The L0 region
  has no section view: `Region` needs a variant or optional fields.

## Steps

1. **Card side first** (`port.rs`): `l0_heap`, `groom`/`ungroom`, `Still`, the maker thread,
   `port_l0_ready`, `port_l0_make`, the `Region` change, `forget()`. Unit tests that need no game:
   `l0_heap` on the test device makes a heap and maps it; `groom` + `l0_heap` lands at a chosen
   free hole in a test process; `Still` holds and releases a test thread; `port_l0_make` with a
   `fill` that writes a pattern reads it back at `base`.
2. **xmem side**: `port_l0_on`, `L0Heap`, `l0_hit`, `l0_address`, `low_reservation`, `l0_remake`,
   then the call sites one at a time, each with its existing tests passing.
3. **Off by default**, and only with `VICTORY_PORT_CONSTANTS=1`: Fast and Steady unchanged.
4. **Game check, when the user allows it** (one game at a time, the frozen save, after a warm-up
   run): the log must say `path driver L0`; then Steady against Steady with
   `VICTORY_PORT_CONSTANTS=1 VICTORY_PORT_L0=1`, alternating, two runs each
   (`bench/measure-next.sh`). Watch for 0x7C10003, a black or frozen picture, and the GPU time
   (the imported-memory slowdown would show there first).
5. Only if it is faster outside the noise (over 1 fps, and fewer frames over 50 ms), add it to the
   Steady preset.

## Risks

- A failure after the views are unmapped ends the title (by design: its memory would be gone).
- Suspending every thread while the driver works can deadlock if the driver waits for one of them;
  Arbor-mix's 2 s release handles the case it met, not every case.
- Grooming depends on the driver's mapping order; a driver update could change it (then the heap
  lands elsewhere and the port refuses, as before).
- Arbor-mix measured it on an RTX 5070 Ti (Blackwell); this PC's RTX 4070 Ti is Ada. The driver's
  handling of L0 CUSTOM heaps is the same API, but not measured here.

## Credit

The design and code are 0Arbor0's in Arbor-mix (GPL-3.0-or-later), after XCL's `groom` and
`remake` (reference) and upstream VIctory's renderer port 1. A port names them in its commit and
in THIRD_PARTY.md.
