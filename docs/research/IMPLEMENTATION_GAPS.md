# Implementation gaps

Audit date: 2026-12-02. Runtime `victory-nvidia4`, branch `nonbigr/nvidia5` at `f46009f8`; launcher
`NonbigR` at `9324793`. Read-only: nothing was built or run.

**Evidence levels used here.**
- **Confirmed**: read in the code at the `file:line` given (the gap exists in the source).
- **Observed**: reported from a game session or a log, as recorded in `docs/KNOWN_ISSUES.md` (not
  re-observed for this audit).
- **Inferred**: a reasonable reading that was not traced to the end, or a link between a code gap and
  an observed symptom that has not been proven.

**How it was searched.** `grep` over `apps/` and `crates/` (test files excluded) for
`unimplemented!`, `todo!`, `left out`, `dropped`, `not supported`, `not implemented`, `stub`, the
codebase's own marker for a deliberate simplification `shortcut:` (181 occurrences), and `once!(warn`.
Results:

| Marker | Count (non-test) | Where |
|---|---|---|
| `unimplemented!` / `todo!` | 0 / 0 | none in either repository |
| `shortcut:` | 181 | gpu 85, shader 52, hle 38, formats 4, loader 2 |
| `left out` | 160 | gpu 126, shader 21, app 8, loader 3, hle 1, game 1 |
| `dropped` | 370 | gpu 288, shader 40, hle 35, core 7 (most are comments about data flow, not gaps) |
| `stub` | 267 | loader 178 (mostly hook stubs, not gaps), gpu 40, hle 32 |
| `not implemented` | 19 | hle 15, gpu 3, formats 1 |
| `once!(warn` | 23 | streamline 18, hle FidelityFX 4, xaudio2 1 |

The tables below keep the entries that change what the title gets. They are grouped by subsystem. The
codebase favours logging a gap once and carrying on over failing, so most gaps are silent in play.

---

## 1. Loader and import binding

| Gap | Evidence | Location |
|---|---|---|
| Any import no module implements is bound to a 32-byte generated stub. `play` binds with `UnimplementedPolicy::Trap`: a call logs, breaks into a debugger if attached, then aborts. | Confirmed | `victory-loader/src/thunks.rs:1-13`, `:28-35`; `apps/victory/src/main.rs:653` |
| `GetProcAddress` on an HLE module for a name it does not export returns nothing and logs "not implemented". | Confirmed | `victory-hle/src/modules/kernel.rs:267` |
| Write-site patches write a remembered region "all the same" even if it was freed or reprotected since. | Confirmed | `victory-loader/src/console_insn.rs:546` |
| TLS detection is a byte match, not a decode. | Confirmed | `victory-loader/src/tls.rs:86` |

## 2. Console OS libraries (`victory-hle`)

| Gap | Evidence | Location |
|---|---|---|
| Speech synthesis is silent (needs COM bindings present only in diagnostics builds). | Confirmed | `modules/speech.rs:3-8` |
| HDR output not done; the title is told HDR is disabled and renders SDR. | Confirmed | `modules/display.rs:60-66` |
| Bink: movies are skipped (`SkipMovies`); GPU frame paths (`BinkGetFrameBuffersInfo`, textures) are not wrapped. | Confirmed | `modules/bink.rs:18-20`, log at `:144` |
| Runtime API areas (`XGameRuntime` providers) not implemented are logged and refused. | Confirmed | `modules/xgameruntime.rs:159`, `:336-343` |
| GameInput: dispatcher, aggregate device, reading callbacks and several method slots not implemented; trigger motors dropped (XInput has none); Stadia rumble not sent back; keyboard readings carry no characters. | Confirmed | `modules/gameinput.rs:1236`, `:1374`, `:1516`, `:1520`, `:1601`, `:1672-1701`, `:3999`; `gameinput/stadia.rs:23` |
| Audio: cache size limits not enforced; a voice ending on an overlapped context loses its tail; other SHAPE units' commands not done; APU resampling is linear interpolation; some DSP transforms not done; XAudio2 decodes a buffer whole on submit. | Confirmed | `modules/audio.rs:182`, `:279`, `:416`, `:1046`, `:1138`; `apu.rs:497`; `dsp.rs:16`; `xaudio2.rs:17` |
| Package and store: every package selector counts as installed; removal accepted but nothing removed; package metadata, languages, chunks and features not known. | Confirmed | `modules/xpackage.rs:188`, `:260`, `:329`, `:368`, `:388`, `:447` |
| Networking: one socket holds one loopback address; local name spaces refused. | Confirmed | `modules/net.rs:540`, `:671` |
| DirectStorage: no counters; requests are never cancelled. The PC DirectStorage bridge is opt-in (`VICTORY_DSTORAGE_IO=windows`), its DLL is not built or shipped, and its README says not to enable it before parity is reviewed. | Confirmed | `modules/dstorage.rs:344`, `:2276`; `dstorage/native_dstorage.rs:1-2`; `tools/native-dstorage-bridge/README.md` |
| Memory: every committed page reports graphics memory and no tag; memory-type cache attributes (write-combined etc.) not modelled; some flags logged, not acted on. | Confirmed | `modules/xmem.rs:641`, `:814`, `:3927`, `:4198` |
| Files: a read that continues after the call (overlapped) is written synchronously (*inferred* from the truncated comment). | Confirmed (comment), detail inferred | `modules/files.rs:1348` |
| Audio-coprocessor, media source resolver and XG texture-computer method slots not implemented (logged). | Confirmed | `modules/audio.rs:1046`, `media.rs:258`, `xg.rs:906` |

## 3. GPU front end: lists, queues, device (`victory-gpu`)

| Gap | Evidence | Location |
|---|---|---|
| Any device/list/queue method slot without an implementation logs "method not implemented" once per slot and returns. | Confirmed | `object.rs:380-392` |
| `DispatchMeshX` with indirect arguments is dropped (logged once). | Confirmed | `list.rs:3189-3206` |
| `ExecuteIndirect` signatures that change root arguments are dropped; without the argument-clamp pipeline all indirect execution is dropped. | Confirmed | `list.rs:3305-3308`; `indirect.rs:245-253` |
| Variable-rate shading is not applied (every pixel full rate); the console's "force Z order" switch is not applied. | Confirmed | `list.rs:3008-3013`; `list.rs:2990-2995` |
| Clearing a buffer's UAV is not done (logged once). | Confirmed | `list.rs:2455-2460` |
| Texture copies between block-compressed formats with different block sizes are left out (warned once). Same-size families now go through a buffer (NonbigR fix). | Confirmed | `list.rs:2014`, `:2045-2052` |
| Copies between a stand-in render target and title-format texels skipped. | Confirmed | `list.rs:1528` |
| A queue wait holds the whole list (and submission) back, not only the commands after it. | Confirmed | `list.rs:3495`, `queue.rs:257` |
| Present: two planes at most, one resource each, linear. | Confirmed | `queue.rs:1280` |
| Display modes are fixed (3840x2160 unless set), not the host display's. | Confirmed | `dxgi.rs:234-237`, `:276` |
| Frame events: offsets ignored (every event at the tick). | Confirmed | `frame.rs:9` |
| Series S memory figure is the launch amount (later system updates gave more). | Confirmed | `console.rs:28` |

## 4. GPU memory model (host copies, write watch, copy-back)

| Gap | Evidence | Location |
|---|---|---|
| Only ranges draws are known to read are refreshed; buffers read through directly indexed heaps keep what their first use copied. | Confirmed | `shadow.rs:13-16` |
| The late/relay model assumes memory the title rewrites between two submissions, without waiting, may be seen by the first's shaders. | Confirmed (stated assumption) | `host.rs:4774-4776` |
| Root views have no size: constant buffers taken as 64 KiB. | Confirmed | `draw.rs:1783` |
| A texture change detiles the whole texture; whole textures are copied, not the mips written; whole textures have one resource state. | Confirmed | `texture.rs:13`; `resource.rs:361`; `draw.rs:7625` |
| What shaders write through descriptor-placed views stays in the host copy, not title memory. | Confirmed | `descriptor/host.rs:6920` |
| Tiles are not taken back while a host copy lives. | Confirmed | `tiles.rs:41` |
| Textures the title rewrites in memory without telling the runtime are re-uploaded up to 16 frames later ("a texture picked by index changed after its upload", 150-200 a session). | Observed (KNOWN_ISSUES "Textures blurry...") | message source not traced (*inferred* in `texture.rs`) |
| `play` turns on the copy-back classes `VICTORY_UNIFIED_BACK=wc,coherent,cpu-only,unknown`, `VICTORY_WC_PIECES=1`, `VICTORY_WC_NO_BACK_PC=1`, `VICTORY_WC_NO_BACK_MIN_BYTES=1024` directly below a comment saying the #3838 classes (with `WC_PIECES=2`) "pulled faces and hair to a point on every card". The values differ (`1` vs `2`), so this may be deliberate, but nothing in the file says why the risk no longer applies. | Confirmed (both lines), risk inferred | `apps/victory/src/play.rs:150-169` |
| Resource-state hazards: ~94,000 debug-layer state mismatches in 6 minutes (buffer promoted to copy-destination then read without barrier; depth texture in shader-read state used for depth). | Observed (Logged) | KNOWN_ISSUES "Found on the 0.4.x runtime"; `f46009f8` (depth back from SHADER_RESOURCE, `draw.rs`) addresses part of the depth case, not yet re-measured |

## 5. Descriptors

| Gap | Evidence | Location |
|---|---|---|
| The host view heap is capped (NVIDIA: 1,000,000); title descriptors past the cap are left out and read a null slot. The title asks for 1,245,184; NonbigR gives it 606,783 plus 393,216 dynamic slots. First use of each new highest slot is logged as "title slot past the host heap". | Confirmed (code); suspected cause of the white screen while driving (*inferred*) | `descriptor/host.rs:3374-3384`, log `:6024`; KNOWN_ISSUES |
| No free dynamic descriptor slots: the table is not made and the draw dropped. | Confirmed + Observed (Logged) | `descriptor/host.rs:3644` |
| A view of another format (sRGB of UNORM) reads without its conversion; unknown slot kinds become a null 2D view. | Confirmed | `descriptor/host.rs:7047`, `:8090` |

## 6. Pipelines

| Gap | Evidence | Location |
|---|---|---|
| Device methods `0x1c8` (`DeserializeGraphicsPipelineStateX`) and `0x218`: graphics pipelines are never made, compute only with `VICTORY_LOOSE_PIPELINES=1`; the calls fail with `out` null. 29 pipelines skipped in logs. | Confirmed + Observed | `device.rs:668-700`; KNOWN_ISSUES "29 pipelines skipped" |
| `CreateComputePipelineStateX` ignores the console extensions and the rest of the description. | Confirmed | `pipeline.rs:837-840` |
| Pipelines are made on first use by workers; past a per-frame budget (default 0.5 s) a draw whose pipeline is not ready is dropped. 88,782 pipelines recorded; ~290 draws a frame skipped in one interior until `victory warm`. | Confirmed + Observed | `pipeline/make.rs:10-16`; KNOWN_ISSUES "Draws skipped..." |
| Driver pipeline libraries are compiled every run (driver disk cache relied on). | Confirmed | `pipeline/library.rs:328` |
| `pipeline.rs:12-14` says mesh, tessellation and geometry stages get no host pipeline, but `pipeline/host.rs:1081-1138` makes mesh pipelines. The header is stale for mesh; for title geometry/tessellation stages it matches the translator (section 7). | Confirmed (both texts) | as cited |

## 7. Shader translator (`victory-shader`)

| Gap | Evidence | Location |
|---|---|---|
| Only vertex, pixel, compute and mesh programs translate; title geometry, hull and domain programs are not translated. 195 geometry programs (voxelised lighting) don't translate. | Confirmed + Observed (Offline) | `emit/mod.rs:703-714`; KNOWN_ISSUES "Voxelized lighting missing" |
| Wave64 programs with no wave32 lowering fail on 32-lane hosts (NVIDIA). 22 compute programs (particles, decal trails, hair shadows). | Confirmed + Observed (Offline) | `emit/mod.rs:767`, `:1245`; KNOWN_ISSUES |
| Mesh programs whose live outputs exceed D3D12's 32 KiB are refused. 71 mesh programs (fire, decals, spatter on characters). | Confirmed + Observed (Offline) | `emit/mesh_link.rs:60-66`; KNOWN_ISSUES |
| Other refusals: irreducible control flow (`ir.rs:1319`, `structure.rs:1508`), unknown opcodes (`ir.rs:193`), `s_movrels_b32` (`ir.rs:2247`), phis/copies that do not settle (`emit/lower.rs:230`, `resource.rs:572`), several per-lane descriptor patterns (`resource.rs:3662-5603`), wave-wide branches across several console waves (`emit/mod.rs:1677`), min-precision / other-stream / system-value signature elements (`emit/mod.rs:2124-2157`). | Confirmed | as cited |
| Loops are cut short to avoid GPU hangs: pixel >128, vertex/mesh >256, compute >4,096 iterations (general limit 2^20); a genuine longer loop is cut too. | Confirmed | `emit/lower.rs:694-698`, `:14815-14820` |
| Numeric approximations: no fused f32 FMA (FMad lets the driver fuse); reciprocal is a divide; f16 FMA done in f32; denormal and float MODE register not modelled; `d16` results taken as floats; channel swizzle taken as identity; no anisotropic filtering for some samples; some samples read level 0. | Confirmed | `emit/lower.rs:9855`, `:10068`, `:11155`, `:6669`, `:7112`, `:13536`, `:8228`, `:13264`, `:13202` |
| Two programs left out by default in `play`: decal heap `CS_DefragHeap_ComputeRelocations` (02384a60fda6f2d0, "face relocation", 11.85 ms a frame) and a heat-haze pass (731a39171b568298). F1 can run them ("SLOWER, SMEARS"). | Confirmed | `apps/victory/src/play.rs:124`; `pipeline/make.rs:222-232`; `host/menu.rs:212` |

## 8. Ray tracing and lighting

| Gap | Evidence | Location |
|---|---|---|
| The title's acceleration-structure builder runs only with `VICTORY_BVH_BUILDER=1`; by default `play` sets `VICTORY_BVH_MISS=1`, so every ray misses every node. | Confirmed | `pipeline.rs:318-324`; `apps/victory/src/play.rs:116` |
| Indirect light is a stand-in estimate (`VICTORY_AMBIENT=0.8`), not the title's traced result. | Confirmed | `ambient.rs:1-15`; `play.rs:110-111` |
| Reflections: rays miss and return the sky light (blue, too bright indoors, cyan on glass). The reflection estimate covers opaque surfaces only; `VICTORY_AMBIENT_SPECULAR` is off in `play` (garbage colours seen on vehicles). | Observed + Confirmed (switch) | KNOWN_ISSUES "Reflections look wrong"; `play.rs` comment below `:111` |
| Hardware RT (DXR 1.1) is gated by `VICTORY_HW_RT=1`; `play` sets it when the builder is asked for and the card has DXR 1.1. Not verified in game by NonbigR. | Confirmed (gate) / not observed | `hwrt.rs:1-16`, `:55`; `apps/victory/src/play.rs:1103-1124` |

## 9. Upscaling, frame generation, presentation

| Gap | Evidence | Location |
|---|---|---|
| FSR 3 frame generation: if the generation rectangle cannot be found for the formats given, or the context is not made, presents stay plain (warned once). | Confirmed | `streamline/fg_rect.rs:384`; `streamline/fsr.rs:1040` |
| NonbigR's FidelityFX upscaler stand-in runs only when `VICTORY_FFX_DIR` holds AMD's PC DLLs; descriptor layouts are assumed to be PC SDK 2.x. | Confirmed | `victory-hle/src/modules/mod.rs:70-77`; `modules/ffx.rs:25`, `:233-237` |
| Two-plane composer may fail to be made; then only the base plane shows. | Confirmed | `host.rs:17284`, `:17328` |
| Frame generation's 1.5-2 GB leaves textures without room ("the card has no room for new ones", ~79,500 times a session). | Observed (Logged) | KNOWN_ISSUES "Black or late textures" |

## 10. Launcher

| Gap | Evidence | Location |
|---|---|---|
| AMD cards: "not yet tested with this build". | Confirmed (message) | `crates/nonbigr-launcher/src/setup.rs:261` |
| No `unimplemented!`, `todo!` or `shortcut:` markers found in the launcher crates. | Confirmed | grep |
| Documentation drift (not code): `THIRD_PARTY.md` names runtime base `84bd61e2`; `KNOWN_ISSUES.md` names `e1251c31` as current; the patch folder names `5fabb46e`; the branch is 37 commits past `5fabb46e`. | Confirmed | `THIRD_PARTY.md`, `docs/KNOWN_ISSUES.md`, `patches/victory-nvidia/README.md`, `git log` |

---

## 11. Known open issues (from `docs/KNOWN_ISSUES.md`)

Restated with their evidence level from that file; code links added where this audit found them.

| Issue | KNOWN_ISSUES evidence | Code link found in this audit |
|---|---|---|
| White screen while driving | Upstream report; not yet in NonbigR logs | Descriptor heap cap, `descriptor/host.rs:3374-3384` (*inferred* link) |
| Resource-state mismatches (~94,000 in 6 min) | Logged | Partly addressed by `f46009f8` for depth (*not re-measured*) |
| Clear values differ from creation values (24) | Logged | not traced |
| Phone screen garbled/black | Upstream reports | not traced |
| Reflections wrong (blue, cyan sparkle, grain) | Seen, Logged | Section 8 |
| White screen that fades slowly (suspected DLSS history) | Seen, not confirmed | not traced |
| Black or late textures with frame generation | Seen, Logged | Section 9 |
| Draws skipped until pipelines are made | Seen, Logged | `pipeline/make.rs:10-16` |
| High system RAM (20-23 GB) | Seen, Logged | not traced |
| Cars odd with 6x frame generation (third-party MFG Unlocker) | Seen | not a runtime gap (*inferred*) |
| Textures blurry or wrong colour until they load | Seen, Logged | Section 4 |
| Eyes and close-up faces wrong in cutscenes | Seen | Descriptor cap (*inferred*); face-relocation program left out by default (`play.rs:124`) (*inferred* relevance) |
| Water dark pixels | Seen (earlier runtime) | not traced |
| Hair and heads soft (temporal upscaler at ~14 fps) | Seen | performance, not a code gap |
| Some draws dropped in busy scenes (no free dynamic slots) | Logged | `descriptor/host.rs:3644` |
| 29 pipelines skipped (device method 0x218) | Logged | `device.rs:668-700` |
| Voxelised lighting missing (195 geometry programs) | Offline | `emit/mod.rs:703-714` |
| Particles, decal trails, hair shadows missing on NVIDIA (22 wave64 programs) | Offline | `emit/mod.rs:767` |
| Fire, decal, spatter on characters (71 mesh programs > 32 KiB) | Offline | `emit/mesh_link.rs:60-66` |
| ~14 fps in the world (CPU-bound preparation and copy-back) | Measured (9d6300fa); indicative later | `host.rs:10113` (`submit`) stages, `ARCHITECTURE_AUDIT.md` section 3 |
| Stalls when a new effect appears | Seen, Logged | `pipeline/make.rs` |
| Graphics memory near the card's size; system RAM pressure | Seen, Logged | not traced |
| Mouths trail the voice | Seen | `VICTORY_AUDIO_DELAY_MS` (`victory-hle/src/audio_delay.rs`) is a workaround |
| Not yet verified on the current runtime: FSR 3.1 stand-in, the title's RT, DLSS speed, Performance preset, launcher UI, memory modes, RT shadow programs | - | - |

`KNOWN_ISSUES.md` itself is written against runtime `e1251c31`/`df2daafe`/`9d6300fa`; none of its rows
were re-checked on `5fabb46e` + the NonbigR branch for this audit.
