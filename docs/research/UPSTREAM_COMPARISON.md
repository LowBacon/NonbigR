# NonbigR runtime vs. upstream: what we ported, what we did not, what is ours

Written 2026-12-02. Covers branch `nonbigr/nvidia5` (tip `62df24f1`) and the unmerged branch
`nonbigr/mem` (tip `c200a3bf`) of the runtime worktree `E:\GTA\NonbigR-work\victory-nvidia4`.

**None of the upstream changes below has been measured in NonbigR's own A/B yet.** Every number
in this document is the number the pull request itself states, on the author's hardware. Our
status for every port is "ported, unmeasured here".

## 0. Upstream access (read this first)

On 2026-12-02 both upstream repositories answer `HTTP 451 Repository access blocked (dmca)`:

- `trustno1-coder/VIctory-NVIDIA`: block created 2026-12-01T18:46:46Z
  (github/dmca `2026/12/2026-12-01-take-two-2.md`).
- `Marvisak/VIctory`: block created 2026-12-01T18:53:40Z
  (github/dmca `2026/12/2026-12-01-take-two-6.md`).

The pull request texts quoted here were read with `gh pr view` before the block took effect.
Local copies of those texts and diffs are kept outside the repository, in the work folder's
`upstream-pr-archive`. `gh pr list/view/diff` against upstream no longer works, so new
candidates cannot be checked and these texts cannot be checked again. The runtime worktree's
local git objects (`5fabb46e` and our commits) are not affected.

## 1. Base revision and how to reproduce

| | |
|---|---|
| Upstream | `trustno1-coder/VIctory-NVIDIA` (pepezin-ai / trustno1-coder), GPL-3.0-or-later. It is a fork of readmet3xt-lab's foxhound, which is a fork of Marvisak's VIctory. |
| Base commit | `5fabb46eaf6ed8771321787f8871051abde69b9b` (2026-11-30 18:44 -0800), "README: What this fork brings covers every release, fix and project change so far (22 releases, 801 merged PRs)". This was upstream `main`'s tip on 2026-12-01. |
| Our branch | `nonbigr/nvidia5`: 36 commits on the base (3 of them merges). Local only: no remote holds it. |
| Unmerged | `nonbigr/mem`: 4 commits on `38356f40` (#4759 again, #4920, #4926, #4890). |

### The patch file, and what it does not cover

`E:\GTA\NonbigR\patches\victory-nvidia\nonbigr-on-victory-nvidia-5fabb46e.patch` is
`git diff 5fabb46e ab2288c7`: 18 commits, 35 files, our own changes only (listed in
`COMMITS-5fabb46e.txt`). It applies to `5fabb46e`:

```
git clone <a copy of VIctory-NVIDIA that has 5fabb46e>
git checkout 5fabb46e
git apply path/to/nonbigr-on-victory-nvidia-5fabb46e.patch
```

**The patch does not contain the upstream ports or anything after `ab2288c7`.** That covers
everything in section 2 and the section 4 commits from `0148eddb` on. Checks:

- `grep` of the patch for `SCOPED_FLUSH`, `SUBMIT_PARALLEL`, `UNIFIED_ALIAS_RANGE` and
  `COPIES_FILLS_FAST` finds nothing.
- `git diff --stat ab2288c7 nonbigr/nvidia5` covers 14 files, +5,166/−332.

To reproduce the runtime as it is now, use `git diff 5fabb46e 62df24f1`. The patch file needs to be
made again from that range before the next release. Because upstream is blocked (section 0), a
public clone of `5fabb46e` may no longer be available. Keep the local repository
(`victory-gta6/.git`) or a bundle of it.

## 2. Upstream pull requests we ported

### 2.1 Summary

| PR | Title (short) | Author | Where | Switch, default in our launcher | For NonbigR | Status |
|---|---|---|---|---|---|---|
| #4774 | Refreshes: no-op spans dropped early | henriazz10 | nvidia5 `b4ed2332` | `VICTORY_FLUSH_FAST_NOOP=1`, `_V2=1` (on; the code is off unless set) | yes, submit thread | ported, unmeasured here |
| #4876 | Guards of a submission in one go | Kenzim | nvidia5 `b4ed2332` | `VICTORY_GUARD_BATCH`, `VICTORY_GUARD_BESIDE` (on; `=0` off) | yes, submit thread | ported, unmeasured here |
| #4877 | Refreshes inside a run left out; asking gap 2 MiB | Kenzim | nvidia5 `b4ed2332`, fix `38356f40` | `VICTORY_REFRESH_WITHIN` (on), `VICTORY_ONCE_GAP_KB` (2048) | yes, submit thread | ported, unmeasured here |
| #4775 | Unified memory: copy back only aliased sub-ranges | henriazz10 | nvidia5 `3d8a85cf` | `VICTORY_UNIFIED_ALIAS_RANGE=1` and five more (on) | yes, copy-back | ported, unmeasured here |
| #4757 | Fills split by bytes; journal skips dead writes | henriazz10 | nvidia5 `df0f17e8` | `VICTORY_COPIES_FILLS_FAST=1`, `VICTORY_WATCH_FAST_JOURNAL=1` (on) | yes, submit thread | ported, unmeasured here |
| #4837 (part) | Lock-free keep_ref, O(1) SAME_ENTRIES, MISS_GAPS | Pototoooo | nvidia5 `831d0e2e` | none (always on) | yes, list threads | ported in part, unmeasured here |
| #4337 | HW RT: top levels name only submitted bottoms | harrisotiropoulos-jpg | nvidia5 `9533d390` | none (acts under `VICTORY_HW_RT=1`) | yes, RT stability | ported, unmeasured here |
| #4693 | RAY TRACING uses the RT cores (DXR 1.1) | KruIN689 | nvidia5 `0377dca0` | F1 RAY TRACING sets `VICTORY_HW_RT=1`; `VICTORY_RT_HARDWARE=0` opts out | yes, RTX 4070 Ti has DXR 1.1 | ported, unmeasured here |
| #4144 | HW RT: cached clamped IBs, less BLAS/TLAS overhead | steven-seagull27 | nvidia5 `c3bdd0d9` | none (acts under `VICTORY_HW_RT=1`) | yes, with RT | ported, unmeasured here |
| #4347 | Reflections fill, #818 hold, sky level, night floor | advxrsary (#818: Ahyildiz) | nvidia5 `8971eed9`, then `a615508b` | under `VICTORY_AMBIENT` (on); `VICTORY_AMBIENT_SPECULAR_FILL=0` off | yes, picture | ported, unmeasured here |
| #4535 | Re-land four ambient PRs + WARP test | Lyrnc (dheerajc8073, Yoshi-233, yumaste, Gauss999) | nvidia5 `9b08c3e5` | #1930 on with `VICTORY_AMBIENT_AIR=1` (on); #1995 and #1736 opt-in | yes, picture | ported, unmeasured here |
| #4576 | Write-watch askings on several threads | Mikey970 | nvidia5 `62df24f1` (branch `nonbigr/submitpar`, fast-forward) | `VICTORY_SUBMIT_PARALLEL=<n>` (off) | yes, submit thread | ported, unmeasured here |
| #4759 | Alias-safe WC_NO_BACK under HW RT; postbuild sizes copied back | steven-seagull27 | mem `22e16b24`, on `nonbigr/nvidia6` 2026-12-02 (first port `1758c08f` left out of merge `7664e19e`) | `VICTORY_HWRT_WC_NO_BACK` (1) | yes, with RT | merged, unmeasured here |
| #4920 | Pipeline library pages let go once | xteral67 | mem `e8d3c292`, on `nonbigr/nvidia6` 2026-12-02 | `VICTORY_LIBRARY_TRIM=once` (off) | maybe, if RAM is short | merged, unmeasured here |
| #4926 | Shadow snapshot per 64 KiB piece (fixes #4520) | Raesdf | mem `da1929f9` | none (always on) | yes, commit memory | ported on `mem`, unmeasured here |
| #4890 | Smaller texture pool blocks; eviction under host pressure | topangag | mem `c200a3bf` | `VICTORY_TEXTURE_BLOCK_MB`, `VICTORY_SAMPLED_IDLE_MS`, `VICTORY_WINDOWS_BAR_PERCENT` | yes, 12 GB VRAM | ported on `mem`, unmeasured here |

Also in `b4ed2332`: foxhound `f00857a4` (readmet3xt-lab) works out the refresh helpers' thread
count once instead of at every flush. Its comment says `available_parallelism` was 0.6 % of the
submitting thread.

NonbigR's hardware for "For NonbigR": Windows 11, RTX 4070 Ti 12 GB. Our bench is limited by the
submitting thread's copy work (about 50 ms a frame, about 20 fps median on the frozen bench save).
The CPU model and core count are not recorded in our docs. Write them down: #4576, #4613 and
#4875 depend on them.

### 2.2 Details

Each entry gives: what changes, the PR's own measurement, conflicts we resolved, the regression
risk, tests, and status.

#### #4774, Refreshes: no-op spans dropped before they are queued (henriazz10)
- **Before:** every no-op refresh span paid for an ahead snapshot, an `OWNED` read lock and a
  `tell_watch`. The PR puts no-op spans at about 92 % of the spans walked.
- **After:**
  - `_FAST_NOOP` snapshots `ahead` once per submission and drops no-op spans in `Batch::add`.
  - `_V2` sifts clean spans before the per-span lock in `flush_all`. It also fixes `Batch::add`'s
    merging of disjoint intervals.
- **PR measurement** (RTX 5080, Ryzen 9 5950X, Series X 1706x960 to 1440p, DLSS Q, no FG, no RT):
  - submit-thread preparation −7.3 % at matched load;
  - V2 a further −4.8 % (1 run);
  - "about 13.1 → 15.3" fps at matched load.
- **Conflicts:** ported together with #4876 and #4877 in one commit. Our scoped flush
  (section 4) invalidates the fast no-op snapshot when it partly flushes ("a scoped flush drops
  the fast no-op snapshot").
- **Risk:** medium. A wrong no-op decision means a stale buffer on the card.
- **Tests:** `update_clean_interval_never_bridges_unchecked_gaps` is ported.
  - Needed: a run with `VICTORY_REFRESH_CHECK=1` with scoped flush on.
- **Status:** ported, unmeasured here.

#### #4876, Guards: a submission's view memory guarded in one go (Kenzim)
- **Before:** each refresh took the guards' lock. The PR counted 440 takes a frame, 198 of them
  contended, 28.7 ms waited.
- **After:** `watch::guard_ahead` guards all of a submission's refreshed ranges at once. It runs
  on the kept thread `victory-guard`, beside the write-watch asking.
- **Idea:** from Grein-BR/VIctory-foxhound `dd8c48ab`.
- **PR measurement** (RTX 3090, 32 threads, 1440p, DLSS off, street scene, `VICTORY_AB`):
  - guards' lock waited 28.7 → 2.3 ms;
  - submissions 21.2 → 20.0 ms;
  - "In this card-bound scene the frame time does not move."
- **Conflicts:** same commit as #4774. The guard is begun in `Host` submit before `ask_once` and
  waited for after it.
- **Risk:** medium. This is concurrency in the write watch. The `victory-guard` thread is not
  covered by a unit test (the PR says so).
- **Tests:** `watch::many_askers_tests::no_write_to_views_is_lost_with_batched_guards` is ported.
- **Status:** ported, unmeasured here.

#### #4877, Refreshes inside a recorded run left out; one asking's gap 2 MiB (Kenzim)
- **Change:**
  - `VICTORY_REFRESH_WITHIN` skips a refresh that a run recorded since the last title copy
    already covers.
  - `ask_once` joins ranges over 2 MiB instead of 8 MiB.
- **PR measurement** (RTX 3090, same setup as #4876):
  - 10,269 of about 23,000 steps left out;
  - "finding what to ask" 0.667 → 0.607 ms;
  - asking the write watch 4.30 → 3.80 ms;
  - frame time unchanged (card-bound).
- **Conflicts:** #4757's merge had put its own `ahead_gap()` into `ask_once`, which hid #4877's
  gap. Fixed in `38356f40`.
- **Risk:** low to medium. `VICTORY_ONCE_GAP_KB=8192` restores the old gap.
- **Tests:** `host::a_refresh_inside_the_run_recorded_is_left_out_and_no_other` is ported.
- **Status:** ported, unmeasured here.

#### #4775, Unified memory: copy back only the aliased sub-ranges (henriazz10)
- **Before:** copy-back of write-combined shader writes was decided per whole piece, or against
  the whole 4 MiB `LOOSE` window. The PR measured 9.5–35.8 GB per frame. Leaving whole classes on
  the card had broken faces and hair (#4425).
- **After:**
  - Exact interval difference: aliased sub-ranges are copied back and the rest stays on the card.
  - `EVER_ALIASED` history is kept under `VICTORY_UNIFIED_ALIAS_STRICT`.
- **PR measurement** (RTX 5080, 5950X, same profile as #4774):
  - submit-thread preparation −11.8 %;
  - copy-back to about 30 MB a frame;
  - `late hits 0` in the bench runs;
  - faces and hair checked in recordings.
- **Our launcher sets:** `UNIFIED_ALIAS_RANGE=1`, `UNIFIED_STATS=1`,
  `UNIFIED_BACK=wc,coherent,cpu-only,unknown`, `WC_PIECES=1`, `WC_NO_BACK_PC=1`,
  `WC_NO_BACK_MIN_BYTES=1024` (`WC_NO_BACK=1` was already on).
  - **Not set by our launcher:** `VICTORY_UNIFIED_ALIAS_STRICT` and
    `VICTORY_WC_NO_BACK_ALIAS_SAFE`. The code is ported. The PR text says ALIAS_SAFE is part of
    how it is "put to use", and with upstream blocked this cannot be checked.
  - Our `play.rs` comment says the range mode "Needs VICTORY_COPY_GUARD from its own PR for the
    mismatch checks". That PR is not ported.
- **Conflicts:**
  - Our launcher kept a note that the #3838 copy-back classes pulled faces and hair to a point in
    v2026.11.30.01 (#4028, #4055 and others). This port turns similar classes back on, with
    sub-range aliasing.
  - #4759 rewrote the same copy-back code, so it was left out of `7664e19e` (see #4759 below).
- **Risk:** **high, for the picture.** Faces and hair are the known failure mode. Watch the
  `late hits` count on the `unified memory:` line.
- **Tests:** ported:
  - `split_piece_by_aliases_*`
  - `ever_aliased_*`
  - Needed: in-game face and hair check on our save; A/B with `VICTORY_UNIFIED_ALIAS_STRICT=1`.
- **Status:** ported, unmeasured here.

#### #4757, Submit thread: fills split by bytes, journal skips overwritten writes (henriazz10)
- **Change:**
  - Fills are spread over workers by bytes, not by count.
  - The `CARDED` lookup is filtered to the range sent.
  - `Journal::note` skips `BTreeMap` writes overwritten in the same round.
- **PR measurement** (RTX 5080, 5950X): "copies and fills" 5.0 → 1.7 ms a frame; asking the write
  watch 4.7 → 4.4 ms.
- **Conflicts:** the gap clash with #4877 (fixed in `38356f40`).
- **Risk:** low to medium.
- **Tests:** none new in the PR. Needed: a fills-by-bytes partition test.
- **Status:** ported, unmeasured here.

#### #4837 (partial), perf(gpu): FastTls, lock-free keep_ref, O(1) SAME_ENTRIES, MISS_GAPS (Pototoooo)
- **Ported:**
  - lock-free `HostHeap::kept_raw` mirror (keep, keep_ref, take_kept, slots_showing);
  - 512-slot direct-mapped `SAME_ENTRIES` cache;
  - `MISS_GAPS` buffer-miss cache with `buffers_no_bump` for first-touch copies.
- **Not ported:**
  - FastTls (we keep `std::thread_local!`);
  - HotLookup and `VICTORY_DUE_INDEX` on by default;
  - the texture-pass early-out;
  - `VICTORY_SEND_GAP`;
  - the 8 MiB list stack;
  - the `play.rs` defaults (including the four #4815 switches);
  - `bench.ps1`.
- **PR measurement** (RTX 5070 12 GB, Ryzen 5 9600X, about 9,500 draws, stationary):
  - base `5fabb46e`: 14.6 fps median, 1 % low 9.9;
  - full PR: 16.6 median, 1 % low 11.5, boot to world 61 → 47 s.
  - The PR does not split the parts we ported out of that figure.
- **Risk:** medium. Lock-free mirrors and cache invalidation through `BUFFERS_CHANGED`.
  - `MISS_GAPS` overlaps #4817 (first-touch outside write locks), which is not ported.
- **Tests:** ported:
  - `keep_ref_skips_clone`
  - `miss_gap_*`
  - Needed: the 8 MiB list stack (#4811 overflow). Check whether our list threads can overflow.
- **Status:** ported in part, unmeasured here.

#### #4337, HW RT: top levels name only bottom structures already submitted (harrisotiropoulos-jpg)
- **Before:** `as_map` was filled at record time, up to a frame ahead of submission. A top level
  could name a bottom structure that was not built yet, and the device was lost.
- **After:** `HwRtManager::shown` is published at submit (`HostList::at_submit`).
- **PR measurement** (RTX 4080, 9800X3D, Series X 1440p, DLSS perf, FG 2x, HW RT):
  - before: device lost in 4 of 4 runs (8–77 s);
  - after: no loss in 7 runs.
  - "Not an isolated A/B", per the PR.
- **Conflicts:** the PR warns it likely conflicts with #4144 in `hwrt.rs`. Both are merged in
  `nonbigr/hwrt`, #4337 first.
- **Risk:** low with RT off, where the code is unused. With RT on it is a fix.
- **Tests:** none in the PR ("No unit test covers the ordering"). Needed: a long HW RT run on the
  4070 Ti. Issue #4792 reports device removal with RT on that exact card (section 3.3).
- **Status:** ported, unmeasured here.

#### #4693, RAY TRACING runs on the RT cores where the card has DXR 1.1 (KruIN689)
- **Before:** F1 RAY TRACING (`VICTORY_BVH_BUILDER=1`) always walked the structures in shaders.
- **After:** `victory run` asks a child process (`victory hardware-rt`) and sets
  `VICTORY_HW_RT=1` when the card has DXR 1.1.
  - `VICTORY_HW_RT` given either way wins.
  - `VICTORY_RT_HARDWARE=0` keeps the shader walk.
- **PR measurement** (RTX 5080, 9950X3D, native 1440p, RT on): 16.3 / 12.1 fps → 28.3 / 27.7
  fps; frames over 50 ms per 1,000: 375 / 595 → 29 / 34.
- **Risk:** this changes which RT path NonbigR users get by default when they turn RT on. The
  HW RT issues in section 3.3 apply to us.
- **Tests:** `ray_tracing_takes_the_cards_cores_where_it_has_them` is ported.
- **Status:** ported, unmeasured here.

#### #4144, perf(hwrt): cached static clamped IBs, dedup sanitize state, less BLAS/TLAS overhead (steven-seagull27)
- **Change:**
  - `ClampedIbCache` (64 MiB / 4,096-entry LRU);
  - `SanitizePso` bind dedup;
  - O(1) `BlasLru` and `Backlog`;
  - bounded meshlet `VirtualQuery`;
  - shared TLAS remap uploads;
  - root TLAS slot cache.
- **PR measurement:** none. Unit tests only.
- **Risk:** medium under HW RT. The cache is fence-gated and self-evicts. It adds up to 64 MiB of
  VRAM, which matters on 12 GB with #4314 open.
- **Tests:** ported:
  - `refit_updates_recipe_in_place_*`
  - `backlog_lazy_remove_*`
  - `cache_validated_ib_*`
  - `sanitize_pso_*`
  - `meshlet_decode_bounds_*`
  - `cached_tlas_slot_*`
- **Status:** ported, unmeasured here.

#### #4347, Reflections and stand-in light: miss-tile fill, #818 hold, sky level, night floor (advxrsary; #818 by Ahyildiz)
- **Change:**
  - A compute fill after each miss-program dispatch writes the tiles only the miss program writes;
  - #818's reflection hold (`VICTORY_AMBIENT_REFLECT`);
  - `VICTORY_AMBIENT=sky:<share>`;
  - `VICTORY_AMBIENT_FLOOR`;
  - F5/F6 keys and three F1 sliders.
- **PR evidence** (RTX 5080, 9800X3D, Series X, DLSS perf, FG x3, RT off): blocky white tiles in
  3 of 4 frames before, clean in 4 of 4 after. No cost figure ("I do not read a cost or a gain").
- **Our change on top:** `a615508b` keeps the miss program for the fill only when the reflection
  estimate (`VICTORY_AMBIENT_SPECULAR`) is on. Without it the program ran with nothing after it,
  which gave the white grain on floors of #2224. This is close to part 2 of the unported #3580.
- **Risk:** picture only. One extra compute pass for each miss dispatch.
- **Tests:** the PR's menu and ambient tests are ported.
- **Status:** ported, unmeasured here.

#### #4535, Re-land four ambient PRs (#1930 #1995 #2336 #1736) with a WARP test (Lyrnc)
- **Change:**
  - #1930: the air's bound near the eye is the darker of the room's mean and the surface seen
    (on with `VICTORY_AMBIENT_AIR`).
  - #2336: the gather reuses its weighted terms (same output to about 1e-7).
  - #1995 and #1736: opt-in.
- **PR measurement** (RTX 5080, 9800X3D, 1440p, DLSS off): outdoor 27–28 → 27–29 fps. The whole
  stand-in costs "about 1 ms of card time a frame".
- **Credit:**
  - dheerajc8073 (#1930)
  - Yoshi-233 (#1995)
  - yumaste (#2336)
  - Gauss999 (#1736)
- **Risk:** low. Picture only.
- **Tests:** `the_air_is_bound_by_the_darker_of_the_room_and_the_surface_seen` (WARP) and the
  four PRs' tests are ported.
- **Status:** ported, unmeasured here.

#### #4576, Write-watch askings spread over threads (Mikey970)
- **Change:** `VICTORY_SUBMIT_PARALLEL=<n>` (2–16) splits `ask_once` and `ask_rest` into
  disjoint parts and asks them on a `victory-split` pool. It also raises `wide_threads` to at
  least n−1 helpers.
- **PR measurement** (RTX 4080, 9800X3D, Series X 1440p to 4K DLSS, FG on):
  - 26.5 → 31.1 rendered fps (+17 %); heavy scenes 22.1 → 25.1;
  - without FG 31.0 → 31.9;
  - microbenchmark: 3.8 → 2.2 ms with 8 threads.
  - The in-game numbers are from the author's fork build, per the PR.
- **Conflicts:** ported on `nonbigr/submitpar`, on top of the #4877/#4757 gap fix. Merged by
  fast-forward.
- **Risk:** medium. It competes with the title's threads for cores, and the PR says kernel
  scaling may differ by CPU and Windows build. Off by default.
- **Tests:** ported:
  - `watch::split_tests::parts_are_disjoint_and_cover_every_page_once`
  - `runs_asked_on_threads_find_what_one_thread_finds`
  - `groups_asked_on_threads_as_one_thread_asks_them`
- **Status:** ported, unmeasured here. This is our most direct candidate for the submit-thread
  limit. A/B n = 2, 4, 8.

#### #4759, Alias-safe WC_NO_BACK under HW RT; DXR postbuild sizes always copied back (steven-seagull27)
- **Before:** upstream `9a427c14` turned off `VICTORY_UNIFIED_BACK` and `VICTORY_WC_NO_BACK`
  whenever HW RT was asked for. `emit_postbuild` wrote its sizes through `gpu_writes`.
- **After:**
  - `VICTORY_HWRT_WC_NO_BACK` (1 by default) keeps WC_NO_BACK under HW RT unless
    `has_smaller_overlap` finds an inner buffer or window;
  - postbuild sizes go through `gpu_writes_back`.
- **PR measurement:** unit tests only ("standalone gameplay runs ... were not recorded").
- **Conflicts:** the first port (`1758c08f`) is in `nonbigr/nvidia5`'s history but was **left out
  of merge `7664e19e`**, because #4775 rewrote the same copy-back. It was ported again on top of
  #4775 in `nonbigr/mem` `22e16b24` (+169/−7 against the first port's +211/−39).
- **Risk:** medium with RT on, for the picture (same failure class as #4775).
- **Tests:** `hwrt_wc_mode_and_smaller_overlap_detect_inner_subbuffers` (on `mem` only).
- **Status:** ported on `mem`, unmeasured here.

#### #4920, Pipeline library: `VICTORY_LIBRARY_TRIM=once` (xteral67)
- **Before:** the mapped library file is unlocked after every burst of loads. On a PC short of
  RAM the next new pipeline faults its pages back in: "slow load" of 2–13 s.
- **After:** with `once`, the pages are let go after the first burst only. The "slow load" line
  also gives `page_faults`, `trims`, `since_trim_s` and `free_mb`.
- **PR measurement** (RTX 3080 Ti 12 GB, i5-14600KF, 32 GB often under 1 GB free): 46 slow loads
  (longest 2.7–12.9 s) → 6 (longest 4.0 s). Other changes ran in the same builds.
- **Risk:** low. Off by default.
- **Tests:** none in the PR.
- **Status:** ported on `mem`, unmeasured here.

#### #4926, Shadow: snapshot per 64 KiB piece (fixes #4520) (Raesdf)
- **Before:** `Shadow::writing` committed a snapshot as long as the whole copy. A 1 MiB declared
  range on a 256 MiB copy committed about 256 MiB.
- **After:** a sparse `Snapshot`, one 64 KiB buffer per piece touched. The snapshot pool is
  removed.
- **PR measurement:** first range committed +256.8 MiB → +1.4 MiB.
- **Risk:** medium. Every snapshot reader is rewritten (`copy_back`, `differing`, `relay_merge`
  and others).
- **Tests:** `snapshot_tests` (5) is ported, on `mem`.
- **Status:** ported on `mem`, unmeasured here.

#### #4890, Smaller texture pool blocks; tighter eviction under host pressure (topangag)
- **Change:**
  - `VICTORY_TEXTURE_BLOCK_MB`: 16 MiB on small-RAM hosts, otherwise 64;
  - eviction coupled to host-commit pressure;
  - `VICTORY_SAMPLED_IDLE_MS`, default 20,000;
  - `VICTORY_WINDOWS_BAR_PERCENT`, default 80;
  - a `LOOSE.read()` fast path.
- **PR measurement** (RTX 5070 Ti Laptop 12 GB, 16 GB RAM, 210 s A/B on `5fabb46e`):
  - texture pool 3,200 → 2,720 MB;
  - dedicated VRAM steady 8,073.9 → 7,605.6 MiB;
  - textures recreated 2,767 → 2,038;
  - 16.2 → 17.0 fps.
- **Risk:** medium. More texture churn on hosts that are not short of memory.
  - The block size defaults change only on small-RAM hosts. The other defaults (BAR percent,
    idle ms) apply everywhere.
- **Tests:** ported:
  - `smaller_texture_blocks_cut_and_count_actual_bytes`
  - `sweep_cadence_*`
- **Status:** ported on `mem`, unmeasured here.

## 3. Open upstream pull requests not ported (candidates)

### 3.1 Ranking for NonbigR

Source: `gh pr list --state open --limit 200` on 2026-12-01 (PRs #4602–#5014, all updated
2026-11-30 or 2026-12-01), plus the older PRs named in the task. Upstream is now blocked, so the
list cannot be checked again. Ranked for an RTX 4070 Ti 12 GB with the submitting thread as the
limit.

| Rank | PR | Title (short) | Author | PR's own measurement (hardware) | Switch / default | Fit and risk for NonbigR |
|---|---|---|---|---|---|---|
| 1 | #4875 | Heap pass: looks on eight threads, and more | Kenzim | wait at list close 5.98 → 4.51 ms, looks 5.77 → 4.67 ms (RTX 3090, 32 threads, `VICTORY_AB`) | each on, each `=0` off; `VICTORY_VIEW_THREADS` 4 → 8 | Same author and tree as #4876/#4877, so conflicts should be small. CPU-side. Check our core count. **2026-12-02:** its diff was not archived and upstream answers HTTP 451, so only the thread count was redone from its description: half the hardware threads, 4 to 8 (8 on the 5800X3D). `LOOK_QUIET`, `FORGET_AFTER` and `SPANS_WIDE` were not redone: they change which slots the pass looks at again, and a mistake there leaves stale views that only the game would show. |
| 2 | #4943 | Title speedups: skip no-op flag stores; post submission jobs less often | happyrain01 | +6.5 % fps, 95 % interval +3.2 to +8.7 % (RTX 3080, Ryzen 9 3900X, Series S). About half of the first writes a frame came from the five stores. The second commit: "No frame rate gain could be measured". | `VICTORY_TITLE_SPEEDUPS=0` off | Fewer write faults is less guard work. Byte patches for build 1.0.2.1, which is our build. Low conflict (KnownBuild). |
| 3 | #4873 | 32-bit graphics heap as private write-watched memory | Liliallen | title write faults 2,146,303 → 999,423; seconds with a frame over 100 ms 71 → 51 %; fps 15.4 → 14.9, "inside run-to-run noise" (RTX 5070 Ti, older base v2026.11.29.05) | `VICTORY_LOW_HEAP_PRIVATE=1`, off | +67 lines. Not run on `5fabb46e` by the author. Note: our in-place port of this heap was refused by D3D12; this is a different mechanism (private memory, not views). |
| 4 | #4750 + #4922 | Window arena (64 KiB shared tiles), then the card side in shared tiles | xteral67 | #4750: frames over 100 ms 161 → 87, median fps 16.8 → 17.4. #4922: 51.1 → 41.6 ms a frame, card 45 → 31 ms (RTX 3080 Ti **12 GB**, i5-14600KF) | `VICTORY_WINDOW_ARENA=1`, off; `_ARENA_CARD` on with it | Same VRAM size as ours: the card's window room filled "in the first minute". Large (+549, +1,399). `cargo test` not run by the author. Conflicts with #2910 in `shadow.rs`. Follow-up #5014 (`VICTORY_ARENA_LAZY`). |
| 5 | #4855 | Opt-in async submit pipeline, thin peephole, parallel recording | lyufeng000 | mid-heavy load: preparing 25.00 → 22.60 ms, card record 4.3 → 1.9 ms, frames over 50 ms 32.7 % → 5.4 %, fps 21.40 → 21.40 (RTX 4090, 9950X, 4K DLSS Q) | four switches, all off | Aimed exactly at our limit (the submit lock). Very large (+4,667) and touches submit ordering, so correctness risk is high. #4885 is its peephole part alone. |
| 6 | #4807 | Refresh a copy's distant ranges apart, not their span | Jineggegg (idea: borosf, Marvisak #2428) | "an edge-case improvement, not a frame-time claim"; bytes copied bounded by the GPU test | none (always) | Low risk, refresh path. Conflicts with our ported #4774 `Batch::add` changes. |
| 7 | #4808 | Refresh written-to textures by rows of layout blocks | Jineggegg | microbench partial writes −26 % / −88 % / −94 % (small / medium / large); whole rewrites ±0.5 %, large −9 % (RTX 5090) | `VICTORY_TEXTURE_ROWS=0` off | Large (+1,100). Microbench only, no game run. Trusts write-watch completeness. |
| 8 | #4987 | Physical pages from sections of at most N MiB | CLHelper | mapping calls 55.5 → 7.3 s and 17.8 → 5.9 s; section-lock waits 26.6 → 0.6 s; standing frame 82.1 → 74.7 and 75.9 → 72.9 ms; world entry 66.2 → 45.0 s (RTX 4060 Laptop 8 GB, Series S) | `VICTORY_SECTION_MB=2`, off | Turn and move stalls. Measured on an older main; on `5fabb46e` built and tested only. Not with `VICTORY_PORT_CONSTANTS=1`. |
| 9 | #4653 | Heap rounds ask only lines written since the last asking | 101Leafy | "28 ms a frame of asking for 327 written blocks" in one run (before only; no after figure) | `VICTORY_HEAP_ASK_LINES=0` off | Small (+60). Write-watch path. Needs our own measurement. |
| 10 | #4635 | Even frame delivery (present pace) | thatblend | uneven frames 76 → 16 %, 1 % low 10.6 → 13.6 fps (+28 %), mean unchanged (RTX 4090) | on by default in the PR | Frame pacing, not throughput. Pairs with #4639. |
| 11 | #4639 | DirectStorage workers a quarter of the cores at normal priority | thatblend | camera-turn frames over 60 ms 31.2 / 25.9 % → 19.5 / 21.3 % (RTX 4090, 9800X3D, one-cache CPU) | default changed | Depends on the CPU layout. Ours is not recorded. |
| 12 | #2910 | Window growing + card memory ledger | Remorce | **RTX 4070 Ti 12 GB, 32 GB**: shared memory 7,604 → 5,776 MB (−24 %), fps 23.1 → 23.2 | `VICTORY_WINDOW_GROW` on; `VICTORY_CARD_MEMORY=0` turns off the ledger | Our exact GPU. A memory gain, not fps. The ledger is useful for #4314. Conflicts with #4750. Large (+2,558). |
| 13 | #4817 | First-touch copies outside write locks; cache buffer misses | Bazovsky | THIN CPU p95 124.90 → 108.30 ms (−13.3 %); world-entry worst frame 231.9 → 152.9 ms (RTX 5090, 9950X3D) | not stated as a switch | Overlaps our partial #4837 port (MISS_GAPS, `buffers_no_bump`). Port only after diffing against it. |
| 14 | #4613 | Landing threads cap 4 → 8 on high-core CPUs | TheOriginalF | land merge 31.40 → 27.59 ms; p95 frame 137.9 → 115.5 ms (RTX 4090, 5950X 32 threads, HW RT) | `VICTORY_LAND_THREADS` already exists | +17 lines. Changes nothing below 24 logical cores (`n/4` is at most 4 there). We can set `VICTORY_LAND_THREADS` instead. |
| 15 | #4082 | Reduce native CPU and memory overhead (six parts) | igorevv | "No game run or real-GPU performance comparison was performed" | `VICTORY_DUE_INDEX` on (`=0` off) | Small, safe parts: VecDeque held queue, shared-zero buffer retire (up to 252 MiB), borrowed DXIL. Unmeasured. |
| 16 | #3580 | Reflections: the miss program runs again where leaving it out left noise | BaRian29 | on screen: car-window grain gone; mirror and cell floor clean (RTX 4070 Ti SUPER, Series S) | `VICTORY_RAYMISS_KEEP=1` as before | Correctness. Part 2 is close to our `a615508b`. Part 1 (the alpha layer, glass) is not in our tree. Small (+51). |
| 17 | #4835 | Reference branch: busy scene 34 → 25–26 ms on an RTX 5080 | mstrmoos | `main` 27.7 ms median, p95 34.7 → branch 25.9, p95 28.0 (card-bound, 5080) | "not for merging" | A recipe, not a port. Setting ideas to A/B: `VICTORY_SCRATCH_CARD=1` (#4332); `VICTORY_SAMPLED_MARKS=0` (about −3 ms, but texture streaming loses its signal; we set `1`); `VICTORY_PRESENT_ASIDE=1 VICTORY_PACE=auto` (#4700). |
| 18 | #4771 | Super build: perf PRs behind `VICTORY_PERF_NEXT` | NICKNAMErutschovkonikovan | all parts on 21.2 vs all off 19.9 fps (RTX 5090, 5800X3D) | master switch on | +24,113 lines, not portable as a whole. Useful only as a list of switch pairs (for example, `WATCH_UNLOCKED_PROTECT` with `LOCKFREE_PUBLISH` only as a pair). |
| 19 | #4903 | Batched timestamp readbacks for per-pipeline profiling | adraenor | with profiling on: 8.30 → 13.95 fps (+67.9 %); **default (off): 14.12 / 14.22 vs 13.72 / 14.46** (RTX 4070 SUPER) | applies only with `VICTORY_CARD_METER_PIPELINES=1` | No gain in normal play. Port only if we profile per pipeline. |

Others with measured gains that do not fit our case:

- #4880, `VICTORY_FG_REFLEX_OFF`: 4x FG 27.7 → 37.6 rendered fps on an RTX 5080. Frame generation
  only.
- #4994, `VICTORY_REFRESH_DELTAS`: write-watch refresh portion 2.116 → 0.396 ms. Component timing
  only; the author says "there is no 3.8x game-FPS claim".
- #4683 and #4680: shader passes. Each changes the translator key, so a full preload (about
  25 min) follows. No timing given.
- #4995: global-load coalescing. No timing given.

Unmeasured and overlapping our ports:

- #4998 `VICTORY_WC_SUBRANGE_NO_BACK` (overlaps #4775);
- #4815 (four launcher defaults, "not run");
- #4860 `VICTORY_CARD_NO_MIRROR` ("not run in the game yet").

### 3.2 Notes on the named candidates

- **#4807 and #4808** (Jineggegg): both are based on `e1251c31`. Both touch `Batch` and refresh
  code that our #4774/#4876/#4877 ports changed, so expect hand merges.
  - #4807 credits borosf (`Co-authored-by` kept); keep that credit in any port.
- **#4873**: the PR does not handle pages that were written through another mapping first, or
  mapped elsewhere afterwards. These are logged if they happen.
- **#4903**: the title says "+68 %". That figure is with per-pipeline profiling on. With defaults
  both builds were about 14 fps.
- **#4835**: what the author ruled out may save us time:
  - `VICTORY_NARROW_BARRIERS=1` is slower on NVIDIA;
  - `VICTORY_HEAP_HOOKS=1` made the frame slower;
  - turning off Windows memory integrity (VBS/HVCI) gave 1–2 ms.
- **#4771**: it reports that `VICTORY_SUBMIT_DIRTY_PAGES` was 0.44 fps slower, so it is off there.
- **#4855**: the PR says all four stages are off by default ("zero default-path risk"). Stage 0
  (`VICTORY_THIN_PEEPHOLE`) is also PR #4885 on its own, which would be a smaller first step.

### 3.3 Hardware ray tracing risks (issues, not PRs)

Since #4693, F1 RAY TRACING turns on `VICTORY_HW_RT=1` on our card. These open issues apply:

- **#4792** (Cant-Code-ops): **RTX 4070 Ti**, 7800X3D, Series X 1080p to 1440p, DLSS Q, FG 3x
  with MFG Unlocker.
  - With ray tracing on, the game crashes with `DXGI_ERROR_DEVICE_REMOVED (0x887A0005)`.
  - It did not crash with RT off.
  - Also reported: flickering textures and wrong reflections.
- **#4962** (MrDenn), on v2026.11.30.03:
  - water flicker;
  - RT shadows that pulse or go black in the first minutes, then settle.
- **#4314** (Eliauk0): VRAM grows without stop with DXR. From about 10 of 14.5 GB at start to
  16.7 of 14.5 GB.

Our ports address part of this:

- #4337 (top levels name only submitted bottoms) is the PR's fix for 0x887A0005.
- #4144 adds a cache of up to 64 MiB.
- #4759 (on `mem`) covers postbuild sizes.

Nothing ported addresses #4314's growth or #4962's settling. Before we call RT supported on 12 GB:

1. Run a 20+ minute HW RT session on the 4070 Ti.
2. Track VRAM over time (the #2910 ledger would help).
3. Check whether frame generation 3x with MFG Unlocker matters, as #4792 used it.

## 4. NonbigR's own changes (not upstream)

From `git log 5fabb46e..nonbigr/nvidia5`, oldest first. Author LowBacon, with Claude Code.

| Commit | Change | Why |
|---|---|---|
| `e3e1e87c` | `VICTORY_AUDIO_DELAY_MS` (off) | Holds the title's sound back so speech meets the mouths. |
| `680be517`, `68cdb9e1`, `f0a1c47b`, `e6101ac0` | FidelityFX pseudo-module: AMD's PC FSR upscaler runs for the title's FSR calls (`VICTORY_FFX_DIR`, `VICTORY_FFX_DEBUG`, `VICTORY_FFX_ADD_FLAGS`), only with AMD's PC files present | The title's own upscaler path, as a stand-in. Constant null descriptors at a join read the null slot. Finer refusal reasons. |
| `288fcd45` | Shader signature parts as the validator builds them; one interpolation mode a row | Validation of translated programs. |
| `5b59efee`, `6b5a16b9` | Offline translate-and-validate and disassembly tests; tests brought up to the merged tree; `NONBIGR_VALIDATE_DIR` | Tests without the game. |
| `e1733859`, `5eba483d`, `ab2288c7` | NonbigR name in window, title-bar counter, messages, F1 menu (own palette per swap-chain format); two tests made exact | Branding (the project rule: NonbigR everywhere). The barrier and range-read tests were flaky. |
| `f267fd50`, `1b58efd4`, `edd05d99` | Preload per runtime and per set of translator switches (`pipelines/preloaded/<key>`); diagnostic switches (`VICTORY_D3D12_DEBUG` and others) left out of the key; `profile` build feature; card forwarding A/B in `ab` builds | Turning F1 RAY TRACING on after a preload made the game build hundreds of pipelines a second (0.2–0.9 fps seconds). A debug-layer start no longer forces a 25-minute preload. |
| `627a8e38`, `71bf0174` | Translator: a lane mask joined with a number is read as the number, only where a read fails with MASK_ELSEWHERE | The last program of the title's census (`CS_TraceShadowRays_FullAdaptive`) did not translate. Census now 25,694 of 25,694 emitted and validated. The first form broke six waterfall tests, hence the narrower second form. Test: `mask_number_join_tests`. |
| `5d3ed0de` | Texture copies between block-compressed families (BC3 → BC7) go through a buffer | "A host command list did not close (0x80070057)" while loading and about 6 min into a new game. The D3D12 debug layer named a `CopyTextureRegion` across format families. Blocks of different size (BC1 → BC3) are left out with a warning. Test: `texel_copy_tests`. |
| `83f2970b` | A closure without `mut` | Lint. |
| `0148eddb` (+ part of `b4ed2332`) | `VICTORY_SCOPED_FLUSH` (on): a copy into title memory flushes only the pending refreshes over its own range | The commit says "some 45 flushes of all a frame, each waking the helper threads, were most of the submitting thread's time". It falls back to a full flush where the memory is shown at other addresses. It invalidates #4774's no-op snapshot. A frame-line counter shows how often it applies. **No unit test yet. Needed:** a test that a range left pending still copies a later title write, and a `VICTORY_REFRESH_CHECK=1` run. |
| `46089aa2` | Translator `build.rs` reads its folder at run time | After the folder rename it hashed nothing and listed no switches: one cache key for every translator. `every_switch_of_the_translator_is_in_the_key` failed. |
| `38356f40` | `ask_once` uses #4877's gap again | Fix of the merge clash between #4757 and #4877 (section 2). |
| `a615508b` | Miss program kept for the fill only with the reflection estimate on | White grain on floors (#2224) when the program ran with nothing after it. Close to part 2 of upstream #3580. |

## 5. Licensing and attribution

- The runtime is GPL-3.0-or-later, from upstream VIctory-NVIDIA (pepezin-ai / trustno1-coder), on
  readmet3xt-lab's foxhound, on Marvisak's VIctory. NonbigR's changes are under the same licence.
- Every port in section 2 names its upstream PR and author in this document. Our port commits
  give the PR number and title, but **they do not carry a `Co-authored-by:` line for the PR's
  author**. When the patch is made again, add the authors in `COMMITS-<base>.txt` and in the
  patch README, or as trailers:
  - henriazz10 (#4774, #4775, #4757)
  - Kenzim (#4876, #4877)
  - Pototoooo (#4837)
  - harrisotiropoulos-jpg (#4337)
  - KruIN689 (#4693)
  - steven-seagull27 (#4144, #4759)
  - advxrsary and Ahyildiz (#4347, #818)
  - Lyrnc, dheerajc8073, Yoshi-233, yumaste and Gauss999 (#4535)
  - Mikey970 (#4576)
  - xteral67 (#4920)
  - Raesdf (#4926)
  - topangag (#4890)
  - readmet3xt-lab (foxhound `f00857a4`)
  - Grein-BR (foxhound `dd8c48ab`, the idea behind #4876)
- Measurements quoted here are the PR authors' own, on their hardware, as their PRs state them.
  None is a NonbigR measurement.
