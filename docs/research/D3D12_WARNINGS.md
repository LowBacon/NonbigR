# D3D12 debug-layer messages on the 0.4.x runtime

Read-only investigation, 2026-12-02. Nothing was built or run for it.

- **Run:** `E:\GTA\NonbigR-work\bench\runs\diag-crash-20261201-130134\play.log` (the debug-layer
  run that KNOWN_ISSUES.md mentions for runtime e1251c31). It ran with `VICTORY_D3D12_DEBUG=1` and
  `VICTORY_CARD_STEPS=2`, about 5 minutes into the intro, and it crashed.
- **Source read:** `E:\GTA\NonbigR-work\victory-nvidia4` at `62df24f1`, `crates/victory-gpu/src`.
  Line numbers below refer to this commit.
- **Correction to KNOWN_ISSUES.md:** the log shows these messages at `WARN` level, but their
  debug-layer severity is 1, which is `D3D12_MESSAGE_SEVERITY_ERROR`. They are errors, not
  warnings.

## Categories

The log has 94,401 lines that contain "D3D12". 94,138 of them are message id 538 (resource state
mismatch).

| # | ID | Message | Count | Resources | Lists |
|---|---|---|---|---|---|
| 1 | 538 | ExecuteCommandLists: a compute root SRV (`SetComputeRootShaderResourceView`) reads a buffer in `COPY_DEST` ("promoted from COMMON"). The expected state is `NON_PIXEL_SHADER_RESOURCE`. | 40,284 | 2,821 buffers | 14 (pooled) |
| 2 | 538 | `CopyBufferRegion`: the source buffer is in `COPY_DEST` ("assumed at first use"). The expected state is `COPY_SOURCE`. | 28,167 | 3 buffers | 1,465 |
| 3 | 538 | `DrawInstanced`: a depth texture in `NPSR\|PSR` (0xC0) is used for a depth read. The expected state is `DEPTH_READ`. | 25,322 | 1 texture | 120 |
| 3b | 538 | The same as #3, but for a stencil read | 183 | 1 texture | 161 |
| 3c | 538 | `SetGraphicsRootDescriptorTable`: a texture in `PIXEL_SHADER_RESOURCE` only, where `NPSR\|PSR` is expected | 182 | 1 texture | 160 |
| 4 | 971 / 970 | Pipeline library: a pipeline is missing from the library, or is already stored in it | 219 / 3 | | |
| 5 | 820 | Clear values differ from the ones the resource was made with | 24 | | |
| 6 | 874 | `CopyTextureRegion` from BC3 to BC7: the formats are incompatible. This made the list fail to close, which crashed the run. | 7 | | |
| 7 | 679 | The PSO's pixel shader writes RTV 0, but no RTV is bound there | 3 | | |
| 8 | 1003 | A root descriptor marked `DATA_STATIC_WHILE_SET_AT_EXECUTE` changed to a writable state, and it was not bound again | 2 | | |

The log does not name any resources: every one is "Unnamed". The runtime's `name()` does not reach
`SetName` in this build.

Categories #1 and #2 involve the same buffers. All three source buffers in #2
(`0x237A91FF810`, `0x23B7A856240` and `0x23B7B201AD0`) also appear in #1.

## Root causes

### #1 and #2: copies recorded "at their place" leave their buffers in COPY_DEST

`VICTORY_COPIES_IN_PLACE` is on by default. The log reports about 27 such copies per frame, all of
them out of buffers that shaders write. `HostList::place_copy` (`host/place.rs:520-670`) works
like this when `VICTORY_NARROW_BARRIERS` is off, which is the default:

1. It calls `wait_for_all` (`place.rs:568`).
2. It records `CopyBufferRegion(to.buffer, from.buffer)` (`place.rs:614`). This copy promotes
   `to.buffer` from COMMON to `COPY_DEST`.
3. It calls `wait_for_all` again (`place.rs:653`).

`wait_for_all` (`place.rs:394-430`) records one of two barriers. When enhanced barriers are
available, it records a global barrier (`SYNC_ALL`, `ACCESS_COMMON`). Otherwise it records a null
aliasing barrier. Neither one is a legacy state transition. A buffer that was promoted therefore
stays in `COPY_DEST` until the `ExecuteCommandLists` call ends. Two things go wrong after that:

- A later `place_copy` or `place_source` (`place.rs:579, 614, 786, 812`) reads the same buffer as
  `from.buffer`. This produces #2.
- The title's compute dispatch binds that buffer as a root SRV, through
  `root_view` → `SetComputeRootShaderResourceView` (`draw.rs:3251-3269`). This produces #1. Root
  views are checked at `ExecuteCommandLists`, so that is where #1 is reported.

`place_constant` (`place.rs:737-751`) does not have this problem, because it uses legacy
transitions.

**Benign or real:**

- **Enhanced barriers on** (likely on this RTX card): the global `SYNC_ALL` barrier orders the
  write before the read. The debug layer's legacy state tracker cannot see that barrier, so on
  this path the messages are mostly false positives.
- **Legacy fallback** (no `ID3D12GraphicsCommandList7`): a null aliasing barrier is not a
  transition. The spec does not promise that the copy's writes are visible to an SRV read or a
  copy read after it. On this path these are real hazards that can read stale data.
- **Either way:** the state is wrong as far as the API is concerned, and that hides real errors.
  Nothing yet ties these messages to the white screen or the missing textures.

### #3, #3b and #3c: a cached depth state goes stale (a real tracking bug)

`prepare_for` (`draw.rs:2886-2907`) moves the depth target to `DEPTH_READ` or
`DEPTH_READ|SHADER_RESOURCE` with `ensure_state`. It does so only when
`state != self.last_depth_state` (`draw.rs:2904`).

The texture-read path (`draw.rs:8081-8091`) moves that same texture to `SHADER_RESOURCE` only.
This happens when `TESTED_DEPTH` does not match it. `bind()` sets `tested = 0` for every compute
dispatch (`draw.rs:2987-2992`), so a compute dispatch that samples the depth texture takes this
path. That call does not clear `last_depth_state`.

`last_depth_state` is cleared in only four places: `set_targets` (2361), `replay` (2527),
`synced` (7070) and the resets at 2123 and 2174. So the following sequence leaves the texture in
the wrong state:

1. A draw tests depth, and its view is read-only.
2. A dispatch samples the depth texture.
3. Another draw tests depth, with no title barrier in between.

The third draw skips the transition, and the texture stays in `NPSR|PSR`, which is the "Actual
State" the log reports.

On NVIDIA, `DEPTH_READ` and the SRV state usually share one layout, so this looks benign there.
On cards that compress depth (AMD HTILE), it can give wrong depth tests and flicker. Commit
`a45bea7d` fixed the same message for the ambient pass (`draw.rs:5708-5716`), but not for this
cache.

### Others

- **#6:** this is the cause of the crash. The fix is commit `5d3ed0de` ("Texture copies between
  block-compressed families go through a buffer"), which is already in HEAD. The bench exe
  (`HybridGt-work/target-ab`) may have been built before it.
- **#4, #5 and #7:** benign.
- **#8:** rare, but a real misuse of a root signature flag. It is worth a look later.

## Upstream

The `gh search` calls on trustno1-coder/VIctory-NVIDIA failed: GitHub returned HTTP 403 for its
secondary rate limit. Searching local history found no fix for #1, #2 or #3. The related commits
there are `a45bea7d` (the ambient depth state) and `5d3ed0de` (the BC copy). **To do: repeat the
search** for "debug layer", "barrier", "resource state" and "538".

## Proposed fixes

1. **`place_copy` and `place_source`** (`place.rs:567-569, 651-654, 810-815`): where the code is
   not on the narrow path, record legacy transitions after the copy instead of the second
   `wait_for_all`, or in addition to it:
   - `to.buffer`: `COPY_DEST` → `COMMON`;
   - `from.buffer`: `COPY_SOURCE` → `COMMON`, when it differs from `to.buffer`.

   An explicit transition orders the work and also resets the debug layer's state. After it, the
   next use promotes the buffer again. `VICTORY_NARROW_BARRIERS=place` already records explicit
   buffer barriers. Its legacy fallback should get the same transitions.
2. **The depth cache** (`draw.rs:2904`): remove the `last_depth_state` short-circuit.
   `list.transition()` in `ensure_state` (`list.rs:1453`) already does nothing when the texture is
   in the asked state. Or, if keeping the cache is preferred, clear `last_depth_state` in
   `bind(.., compute = true)` and in the read path when `*resource == self.depth`.
3. **Regression tests:**
   - Extend the opt-in debug-layer tests (commit `38f23bc6`) with an `ID3D12InfoQueue` check that
     no id 538 is logged after `place_copy` followed by a compute root SRV read of the
     destination, and after two chained `place_copy` calls.
   - Add a unit test next to `draw.rs:9070`: a read-only depth draw, then a compute dispatch that
     samples the depth texture, then a second draw. Assert that the second draw records the
     `SHADER_RESOURCE` → `DEPTH_READ` transition.
4. **After the fixes:** repeat the debug-layer bench run on the same save, and compare the count
   of id 538 messages with this run's 94,138.

## What was done (2026-12-02)

Built and unit-tested on runtime branch `nonbigr/nvidia6`; **no debug-layer game run yet**, so the
effect on the counts above is not measured.

- **#3 (depth cache):** fixed by keeping the cache but noting a shader read of the bound depth
  texture, so the next draw moves it back (`depth_state_due`, `note_depth_read`; test
  `depth_state_tests::a_shader_read_of_the_bound_depth_texture_makes_the_next_draw_move_it_back`).
- **#1 and #2, first part:** `place_copy` now moves its destination back to `COMMON` with a legacy
  transition after the copy, wherever it does not use enhanced buffer barriers
  (`VICTORY_PLACE_SETTLE`, on; `0` turns it off for an A/B). Only the destination is moved: the
  copy wrote it, so it is in `COPY_DEST` and nothing else, and the transition's "before" state is
  certain. The source is not moved: a read state may have been combined with others, and a wrong
  "before" would be a new error. The frame line of in-place copies counts the transitions.
- **The unit test could not reproduce #1 or #2.** With `VICTORY_D3D12_DEBUG=1` in a diagnostics
  test build, the system's debug layer reported nothing for a copy into a buffer followed by a
  copy out of it, in one list or in two lists of one submission, with or without the fix. The
  game loads its own D3D12 runtime, whose layer reported these messages. The new test
  (`a_placed_copy_leaves_its_destination_usable`) therefore checks the bytes and that the
  transition itself draws no message.
- **The refresh list ruled out (read, 2026-12-02):** the list that brings host copies up to date
  (`Own::record`, `host/send.rs`, and the copies beside it in `host.rs`) is executed in an
  `ExecuteCommandLists` call of its own, so promoted states end with it and cannot reach the
  title's lists. Inside it, every host copy that its hash pass binds as a root view is moved from
  `COPY_DEST` to `NON_PIXEL_SHADER_RESOURCE` first, on both paths. The exception is the upload
  check (`VICTORY_UPCOPY_CHECK=1`, off), which leaves looked-at copies in `COPY_DEST`. That leaves
  the in-place copies, recorded into the title's own lists ahead of its compute work, as the
  source of #1 and #2: what `VICTORY_PLACE_SETTLE` addresses.

**Next:** a diagnostics build, `VICTORY_D3D12_DEBUG=1`, on the frozen save, twice: with
`VICTORY_PLACE_SETTLE=0` and without. Count id 538 by message text in each.
