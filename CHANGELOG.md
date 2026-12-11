# Changelog


## Unreleased

- **The game's intro plays again.** The launcher passed the game's `-skipToIIS` argument unless
  started with `-Intro`; now it plays unless `options.ini` says `intro = no`.
- **Runtime `dd08f1e`: the broken lower half of the picture is fixed** (seen in play). Five of
  VODKA's replacement shaders were written for a runtime that turns each 3-corner rectangle into
  6 vertices; NonbigR completes rectangles as the console does, so they drew light tiles in the
  wrong places. 16 of VODKA's 21 stay. Fat LTO measured against thin on the same runtime: 26.8
  against 20.1 fps at 8,000-10,000 draws; fat stays.
- **`docs/XBOX_PARITY_STATUS.md`**: where the picture and start differ from the console's and how
  each item stands. 89,733 of 89,733 pipelines made and 0 dropped draws in three sessions; the
  "29 pipelines skipped" and "draws dropped" rows were from an earlier runtime.

- **Runtime `02f0912`: the broken lower half of the picture with VODKA's shaders is fixed.** The
  deferred lighting replacement (and two foliage ones) had no quad mask variant, so draws the title
  limits with a quad sample mask were drawn whole. Those draws now use the translation's variant.
  Not yet seen in game.

- **Runtime `cffa400` (branch `nonbigr/runtime7`, from the stable `556f726`)**: 21 hand-written
  replacement shaders from VODKA by skuza (depth of field, foliage, terrain, deferred lighting, GI,
  clouds, hair, ped meshes, tiled lights), all of them programs the title creates here; the
  water-edge halo fix and HIGH residency for the render-target pool (from VODKA, after larpcity
  #1816); the ray tracing counters out of release builds; fat LTO; a BVH guard. 1285 of 1285 tests
  pass. **Not measured in game yet.** Comparison and reasons: `docs/VODKA_COMPARISON.md`.
- **2026-12-11, 55 min on `556f726` with DLSS performance and reflections low**: median 33.4 fps
  native (26.2 before), 27.6 at 10,000+ draws (20.5), under 25 fps 3 % of the time (39 %), card
  memory never over budget (34 % before), card busy 87 %.
- **2026-12-11: runtime `0215d1e` hung the card** (`0x887A0006`) nine minutes into play; the play
  folder went back to `556f726`. Cause not found (device-removed data was off).

- **Runtime `0215d1e`: seven more fixes from larp, merged by hand** (1318 of 1318 tests pass;
  **not yet seen in game**). Ray tracing builds in one batch that share scratch or destination
  memory now get a barrier between them, and an update whose geometry no longer matches becomes a
  full build (gsucristo). Shader cache files are synced before they are renamed into place
  (s3lverd), and a torn empty file is no longer moved into the shader pack (ours). Pipelines the
  memory guard keeps check the headroom as they finish (cjt42554-crypto); a relay keeps only what
  reached title memory (liam-mcelhaney122); heap locks and carded shadow copies (yaro); a twin
  copy's range clamped (al-elessar). Two were left out: one fixes a cache we never took, the other
  would tell the driver our strides table is static, and ours is written while lists run.

- **Runtime `eaed204`: nine stability fixes from larp** (1303 of 1303 tests pass; **not yet seen in
  game**). With frame generation on, its pacer thread presented on the graphics queue while the
  submission thread used it, a race inside NVIDIA's driver (`nvwgf2umx.dll` crashes); one lock now
  covers every use of that queue (larping-clanker, #5673). Eight guards: cross-queue ray tracing
  writes ordered against reads (gsucristo), the write-combined heap's locks, shadow retirement, table
  fills, texture subresource bounds and copy-back footprints (yaro), a periodic warning when dynamic
  descriptor slots run out (Saurabh Bhoir), queued retirements on a device loss (Youness El Alami).

- **Runtime `40c32d5`: less work on the card in the ray-traced passes** (1285 of 1285 tests pass;
  **not yet measured in game**). The six ray-traced passes that counted their rays did a wave-wide
  vote and an atomic add at 72 places in every build, though only diagnostics builds read the counts;
  they now count only there (on `08e50a381bf0a55d`: 11 atomics and 9 wave counts become 3 and 0).
  All 254 ray queries without it now skip procedural primitives, which the runtime never builds.
  After xinsys's larp `91bd9f7`, without its 16-bit part (partly undone upstream since). Also from
  larp: a barrier before a copied ray tracing structure is read (yaro), rectangles' fourth vertex
  rounded as the console does (Avttok), command allocators kept on their thread (brutalizer69).
- **The 2026-12-10 evening session (1 h 40 min, runtime `556f726`)**: matched by draws a frame it was
  as fast as `7f3c442` or faster (2,000-4,000: 31.2 against 28.1 fps; 8,000-10,000: 22.2 against
  22.8; 10,000 and more: 20.5) with the card 96-98 % busy. Six picture settings were raised in the
  menu at the start (BVH high, ray-traced moving shadows, lighting, fur, water and tree tessellation)
  and the upscaler went to balanced; the six were set back afterwards at the owner's word.

- **Runtime `556f726`: three stability fixes from larp** (1280 of 1280 tests pass; **not yet
  measured in game**):
  - the title's render-target alias pool gets the most pages its count holds (4 GiB less a page, from
    2 GiB), so a high render size with high quality options no longer breaks the title's placer at
    `+0x2473E88`; the pages are reserved and committed only where touched, so it costs no memory
    (gamingwithhomie, larp #4585);
  - a crash at a known title address says its cause and what helps, in the console and in
    `crashes.log` (bangforyourbuck-sudo, larp #5348);
  - the menu says ray-traced local shadows change at the next start, as they do (bangforyourbuck-sudo,
    larp #5260).
- **The owner's play folder starts borderless** (`display_mode = borderless`, the owner's choice): the
  last session's window was 2560x1369, so each 2560x1440 frame was shown at 95 % with bars at the
  sides; borderless fills the 1440p monitor and shows the frames 1:1.

- **Runtime `72a686c`: the shader cache is one pack file instead of a file per shader**
  (`NONBIGR_SHADER_PACK`, default on; 1274 of 1274 tests pass, 13 of them new; **not yet measured in
  game**). With real-time antivirus on, a cache file's first open costs about 3.4 ms and the start
  opened about 20,000 of them; a read from the open pack costs 0.02 to 0.04 ms. This shortens the
  loading at the start; in play the pipelines are all made within the first 32 s (2026-12-10 log), so
  it does not change fps. Old cached shaders move into the pack the first time they are read.
- **Corrected:** an earlier note said areas and cutscenes pay the cache's open cost again in play;
  the 2026-12-10 log shows they do not (10 late draws in 12 minutes).

- **Runtime `6178170` (0.6.4 preview 1): six fixes from larp and LarpCeption** (built, 1261 of
  1261 tests pass; **not yet measured in game**):
  - ray tracing's counters move into the card's own memory, so the ray-traced passes' atomic adds no
    longer cross PCIe (SteamEngineAmur, larp `1da3c20`);
  - streamed textures are made on the worker that unpacked them, not on the submitting thread, where
    each took 3-8 ms (REA, LarpCeption `28cdbec`; `NONBIGR_MIPS_PRECREATE=0` turns it off);
  - the sun shadow's min/max mips are built at the right texel on NVIDIA cards, so lit ground is no
    longer called shadowed in 16x16 tiles (aptenstudio, larp `332aebd` and three after it);
  - frame generation from 4x up keeps the title frame's deadline, and the frame-rate cap follows a
    live change in the title's settings (larp `1b477d9`, `b05906f`, `8a3e171`, `f93e8f7`).
- **The 2026-12-10 test on `7f3c442`** (12 minutes, DLSS ultra quality = 1968x1104 render,
  `stream_budget = 5000`): 27.1 fps median in the world, 22.8 at 8,000-10,000 draws a frame; the
  card's memory peaked at 93 % of its budget and never went over (the governor had nothing to do).
  The profiler's long frames (41, 11 s) were the title's main thread waiting on its own events (61 %)
  and sleeping in a loop (32 %): its own loading, not pipelines or the runtime.
- **Checked on PortWatch VI's list (2026-12-10):** LarpCity (git.larpcity.xyz, 171 commits newer than
  our last look), LarpCeption, bandaid and SlaktarnVI (Linux/AMD). Taken: the six fixes above. Most of
  the rest is for Wine, AMD or the launcher, or is CPU-side work in code that differs from ours.

- **Runtime `7f3c442`: texture detail drops by itself while the card's memory is over its budget**
  (built, 1255 of 1255 tests pass, in the play folder; **not yet measured in game**). After
  Androtim's governor in MiniXS (#500): over the system's budget for 2 s, or near it for 5 s,
  streamed textures are asked one level coarser (two at most), and the level comes back after 15 s
  with room. Both sessions of 2026-12-09 showed the game at about 32 fps with the card's memory under
  95 % of its budget and 15-26 fps over it. `NONBIGR_DYNAMIC_VRAM=0` turns it off.
- **Runtime `3f66e38`: the profiler shows what the game's threads did in each long frame**
  (`cpu_profile = yes`; DURING LONG FRAMES in the report), to find the pauses at cutscene changes.
- **Checked against upstream and MiniXS (2026-12-10):** 222 new larp commits since our base. Taken: the
  governor above. Not taken, with the reason: the frame generation midpoint pacer (#5629, off on
  Windows), the 25 ms fence-wait timeout (#5602, turns 5 rare missed wakes a session into 25 ms
  stutters), coalesced fed-heap writes (#936, our sharded heap feed differs too far; later), whole
  geometry in VRAM (#5499, 14 GB cards only). MiniXS's replacement shaders are the same as ours apart
  from refactoring; its sharper look comes from its default 3840x2160 output (DLSS Quality renders
  at 2560x1440 there, against 1707x960 at our 2560x1440 output) and no NIS sharpening.
- **No more automatic key presses.** At the owner's request, nothing in NonbigR presses keys in the
  game any more. `tools/play-bench.ps1` starts the game and waits for the player to reach the world
  before it measures. The tools that pressed Enter and walked a route by themselves
  (`tools/press.ps1`, `tools/bench.sh`, `tools/sweep.sh`) are removed.
- **A long session slows down as the card's memory fills** (measured 2026-12-09, runtime `b64c915`,
  60 cap, DLSS Quality, frame generation 2x, 2560x1440). At the same 2,000-6,000 draws a frame, the
  game's own frame rate fell from about 36 fps in the first 20 minutes to 23 fps after 70 minutes,
  while the card's memory in use rose from 9.0 GB to 11.1 GB, past the 10.9 GB the system allows the
  game. The card read 100 % busy but drew only about 125 W of its 285 W limit, which fits a card
  waiting on memory the system moved to the PC rather than one short of compute. Scenes changed
  through the session, so this is a strong lead, not proof. Runtime `0622818` logs which of its
  memory pools holds the card's memory (below), and the next test compares `stream_budget = default`
  with a lower one.
- **Runtime `64b4cec` and `0622818`: instruments for where a frame's time goes** (built, 1249 of 1249 tests pass, in the play folder; **not yet measured in game**). Everything here is off or quiet unless asked for:
  - The CPU sampler from fxceless's work in victory-gta6 is ported (`NONBIGR_PROFILE=1`, or
    `cpu_profile = yes` in `options.ini`). It looks at the runtime's threads and the game's
    busiest threads 1,000 times a second. Every 30 s it writes `cpu-profile.txt` beside the log,
    listing where each thread spends its time in ms per frame, with a flame-graph file.
  - With `card_times = yes` (`NONBIGR_CARD_TIMES=1`), the card's time is summed by what ran,
    and how long each graphics queue stood waiting for the other is logged.
  - The log now gives the frames frame generation shows each second next to the game's own,
    so a frame-generation count is never taken for the game's frame rate.
  - Every 5 minutes, and at once when the card's memory passes its budget, the log lists the
    runtime's card memory by pool (streamed textures, copies of the game's memory, ray tracing,
    frame generation and others).
- **Runtime `b7db769`: placing a texture no longer walks a full heap's free space** (built, 1249 of 1249 tests pass, in the play folder; **not yet measured in game**). Port of larp #3700 by popgirl993: the texture-heap allocator (AMD's D3D12
  Memory Allocator, which the runtime carries) went through every free piece of a heap before it
  refused a texture that does not fit. A texture is offered to every heap of its pool in turn, and
  twice when the card is over its memory target, so a long session with fragmented heaps paid that
  walk again and again. The author measured 12-64 ms of it inside most of their long frames, and
  0-3 ms with the fix. It is the two-line fix VulkanMemoryAllocator made to the same function in
  2023, and it finds the same place for every texture. That over-target case is the one tonight's
  long session ended in, where the runtime's preparing time per draw also rose from about 1.5 to
  2.5 µs. The author's three tests come with it.
- **Runtime `d6f190a`: the game's fence waits sleep instead of spinning** (built, 1249 of 1249 tests pass, in the play folder; **not yet measured in game**). Port of larp #4477 by ExzoTikStyle: the game's busy-wait for a fence spins 64
  times, then sleeps until the fence's value is set (`WaitOnAddress`, woken when the runtime sets
  it) instead of spinning on a CPU core. It falls back to the game's own wait for any case it does
  not cover, and is skipped on other game builds. `NONBIGR_OPT_FENCE_WAIT=0` turns it off.
- **`tools/frame_report.py`: a benchmark report from any play log.** Separates menus and loading
  from the world. Gives the game's own frame rate (mean, median, 5th percentile), frame times (P50,
  P95, P99, the longest, counts over 33/50/100 ms), and figures by draws a frame. A table over the
  run shows whether a long session slows down. Also reads the card-time and memory lines when
  present. `--from`/`--to` pick a stretch by local time; two logs give a comparison; `--json`
  writes the figures. Tested in CI on a made-up log.
- **Launcher: choose where the shader cache goes.** The cache grows to several GB, and the launcher's
  default folder is on the system drive. The Play page now shows the cache folder and the free space on
  its drive, with a **Cache folder** button that opens Windows' folder dialog; every folder in Settings
  has a **Browse...** button. The play folder's `options.ini` gets the same choice: `cache_folder =
  default` (beside it, as before) or a full path such as `D:\NonbigR-cache`. A new folder starts empty,
  so the next start prepares the shaders again.
- **Runtime `b64c915`: cheaper per-draw table setup** (1236 of 1236 tests pass; **not yet measured in
  game**). Port of larp #3072 by muffincobra: at the end of each command list only the root slots that
  list used are emptied, programs that take no table entry as a slot skip that scan, and whether a view
  is of a texture is worked out once when the view is made instead of at every draw. The author's
  profile put this per-draw setup at about 46 % of the recording threads' time in the city.
- **Runtime `1ca6ebe`: fewer graphics API calls a draw** (1235 of 1235 tests pass; **not yet measured
  in game**). Port of larp #3043 by lixonik: indirect draws reuse the pipeline they already found and
  borrow their argument buffer and command signature instead of copying them, and root views take an
  offset the buffer copy already holds instead of asking the driver. The tester measured indirect draws'
  CPU time from 6.11 to 5.64 ms a frame. Our frame rate is limited by CPU work per draw (21.5 fps above
  10,000 draws a frame, the card 76 % busy), so this goes where our frames are lost.
- **Runtime `3be1c81`: ray-tracing guards** (1232 of 1232 tests pass; **not yet seen in game**). A ray
  traced from a negative start distance, which DXR leaves undefined, or with a zero-length direction is
  skipped. The ray-tracing structure build no longer reads past an empty vertex buffer. After MiniXS
  `f8cf6cc` (Androtim), found by the tester Sott. Reviewed the same day: victory-bogdy's ray-tracing
  and memory fixes are open larp pull requests about speed (#3700, #3568, #3569, #3629, #3043), kept
  for the speed work that comes after the picture.
- **Runtime `b6ededf`: the 71 character effect shaders made for their pixel shader** (1232 of 1232 tests
  pass; **not yet seen in game**). Ped decals, spatter and fire use mesh shaders whose outputs pass
  D3D12's 32 KiB limit (66 values a vertex for 128 vertices). Drivers take them, but Microsoft's
  validator refuses them. The runtime now translates such a shader again for the pixel shader it is
  drawn with, keeping only the outputs that pixel shader reads, and the pixel shader declares only the
  inputs it reads. A pair that cannot be linked is logged and drawn as before. `NONBIGR_MESH_LINK=0`
  turns it off. Ported from VIctory `8fdfef0e` by mikey. Checked offline: all 156 pairs (the 85 met in play,
  and all 71 without a pixel shader) link, validate and make pipelines, so 25,694 of 25,694 shaders pass
  the validator and all 71 character effects are ready.
- **Runtime `0762adb`: shaders and imports checked again on the current runtime** (1228 of 1228 tests pass;
  **not yet seen in game**). Every vertex, pixel and compute shader of the game now passes Microsoft's
  validator on its own: 81 programs (water, character effects, foliage, mirror reflections) had their
  input and output tables written in a different order from the validator's, or packed two interpolation
  modes in one row. 25,623 of 25,694 in all; the 71 left are character effect mesh programs over D3D12's
  32 KiB mesh output, which the drivers take. The board's earlier 100 % was the previous runtime's figure.
  The game's crash reporter gets the one `rpcrt4.dll` function it asks for (`UuidCreate`) instead of a
  refusal. Imports audited against this runtime: 587 of 587 bound, 0 missing, matching its own bind
  report; 583 in full and 4 in part (memory and audio functions whose source says what it simplifies;
  `XApuConnect` and `XGSuggestSwizzleMode` are complete now).
- **Runtime `c64912d`: picture fixes** (1222 of 1222 tests pass; **not yet seen in game**): **Object detail
  distance now works** (it never reached the game: the option's key was renamed upstream and the code
  still looked for the old one), tiled cascade shadow flags, local-shadow denoising, water culling reading
  unset memory, cube reflections' least level, and a copy barrier for read-back textures (phone photos).
  Shaders change, so the first start compiles again. Searched the web and the other ports the same day:
  no public project has visual fixes this one lacks.
- **Runtime `04ed925`: less CPU per draw** (1214 of 1214 tests pass; **not yet measured in game**). The
  owner's 40-minute play on 2026-12-09 showed fps falling with draws a frame (30 under 3,000, about 20 at
  8,000-10,000) while the card was not busy. Three upstream PRs that cut that cost are in: descriptor tables
  placed from a slab of the list's own (no lock each), texture read transitions noted once per list, and
  the draw's pipeline kept between draws instead of looked up each time.
  Also 12 merged upstream fixes: two shader optimizer passes, typed buffer checks, ray TMin, frame
  generation, DirectStorage and dialog guards.
- **Runtime `826b283`: 29 more commits of upstream work for the game's CPU-bound threads, stutter, loading
  and the picture** (1163 of 1163 tests pass; **not yet measured in game**): at most 2 background
  compilers in play, ReBAR staging, texture detile off the title's placing thread, archives read about
  4x faster, no double shader compiles, upload heaps reused; car paint and glass reflections without 4x4
  squares, tiled shadow edges and black or flickering objects fixed on NVIDIA; a panic after about 32
  minutes fixed. List translation on threads of the runtime's own is in, off by default: `list_threads =
  auto` in options.ini tries it. The translated shaders change, so the first start compiles again.
- **F7 no longer switches first person** (runtime `b70fb56`): F7 is Kerosene's menu key, so
  opening that menu switched the view too. First person stays in F1 → Picture and in `settings.ini`.
  0.6.1 and 0.6.2-preview1 still switch it on F7.
- **Fix for screen-space reflections on water, boats and glass resolving in 4x4 squares**
  (NVIDIA): the shader translator rounds a reciprocal correctly where a rounding reads it soon
  after. Taken from upstream with its author; not yet looked at in game here; credited in
  [THIRD-PARTY-NOTICES.txt](packaging/play/THIRD-PARTY-NOTICES.txt). The translated shaders change,
  so the first start after updating compiles its pipelines again (like a first start).
- **Faster starts after an update** (runtime `87c5986`): the list that lets a start skip pipelines
  already made was tied to the whole exe, so any new build made the next start remake all ~88,000
  pipelines behind a black screen (about an hour on 2026-12-08). It now follows only the code that
  shapes a pipeline; updates that change other code keep it. An update that changes the shader
  translator (like the reflection fix) still remakes them once.
- **Less work on the game's own threads** (runtime `c0d8e33`, from upstream's open pull requests,
  with their authors): the fed heap through 8 shards instead of one lock; the game's Opus decode and
  reverb on worker threads instead of its audio thread (`NONBIGR_AUDIO_ASYNC=0` turns that off);
  batched submission; no repeated vertex and index buffer binds; FSR bookkeeping without
  allocations. Picked because NonbigR's profile shows the game's own threads, not the card, limit
  the frame with ray tracing at its lowest. All tests pass; **not yet measured in game**.
- **Stability fixes from larp-amd**: the placement budget reserved atomically, tile mapping after the
  copies already sent, and buffer views whose byte range overflows made null.
- **New docs**: [LARPCITY_COMPARISON.md](docs/LARPCITY_COMPARISON.md) (what was taken from upstream and
  larp-amd, what was not and why), [BENCHMARKS.md](docs/BENCHMARKS.md),
  [OPTIMIZATION_ROADMAP.md](docs/OPTIMIZATION_ROADMAP.md), [ARCHITECTURE.md](docs/ARCHITECTURE.md); a
  current section in [KNOWN_ISSUES.md](docs/KNOWN_ISSUES.md).
- **Credits**: everyone whose work is in the runtime is named in THIRD-PARTY-NOTICES.txt; the README
  points there.
- **Second A/B of `f37bcd9` and `ec1f632`**: one hands-off run each before it was stopped; the
  scenes differed (32 % more draws in one), so no build is shown faster or slower
  ([PERFORMANCE.md](docs/PERFORMANCE.md)).

## 0.6.1 - 2026-12-08: draw later, frame generation, output sized to the monitor

- **`NonbigR-0.6.1-windows.zip`**: NonbigR's runtime `f37bcd9` (19 commits on upstream `06c7b85`,
  source in [patches/nonbigr-runtime-current](patches/nonbigr-runtime-current)), its replacement
  shaders, DLSS / FSR / D3D12 / Visual C++ runtime files, `Play-NonbigR.cmd`, `HOW-TO-PLAY.txt`,
  licences and notices. The game is not in it. 1087 of 1087 runtime tests pass.
- **How far it was played** (test PC): the runtime of `b6144ea` in the owner's own play on the story
  save (14 and 37 minutes, about 25 more), `19b8649` 45 minutes standing in the world, `f37bcd9`
  itself four minutes in the world in the bench; no crash in any. The changes after `b6144ea`
  (reverb on AVX2, faster draw binding) are measured offline only.

- **Bench that cannot touch your data** (`tools/play-bench.ps1`): every run works on its own copy
  of the data folder with its own log (new `launch.ps1 -DataDir / -LogPath`), never starts while a
  game is running, writes `result.json` and `summary.txt` whole, and a reader of its files cannot
  stall it (the 2026-12-08 A/B stopped on a log file a watcher held open). Dry run without `-Yes`.
- **Frame-time figures for benchmarks**: the 5-second line of times between presents now counts the
  frames over 33.3, 50 and 100 ms, and once a minute a line gives the whole session: mean fps, 1% and
  0.1% lows (the mean of the slowest frames, as the F9 panel takes them), longest frame and the
  same counts. Seen in game 2026-12-08 (runtime `ec1f632`, a two-minute run at the menu): both
  lines written as designed.
- **Reverb on AVX2**: the game's convolution reverb (on its busiest thread, the audio one) runs eight
  lanes wide where the CPU has AVX2, with the same samples bit for bit. Offline: 8 % faster at 8
  partitions, 28 % at 32, 49 % at 64 (relative to the reference in the same run). Not yet seen in game.
- **Faster draw binding** (runtime `3d22e6a`): the check of which bound views a changed range of the
  game's memory meets, about 30 % of the runtime's bind time in the 2026-12-08 profile (208 of 707
  samples), now looks the ranges up in start order instead of testing every one. Offline 2x to over
  1,000x faster depending on how many ranges are watched and changed, with the same results (checked
  by a randomized test). The list of entries a draw views by their bytes' place reuses one buffer
  instead of a new one each draw. Not yet seen in game.
- **No false sound warning at exit** (runtime `f37bcd9`): every saved session log of 2026-12-08 ended
  with "the title found no audio output it could use and runs without sound", written as the window
  closed: the game lets its output go as it suspends to end. That is an info line now; the warning
  stays for an output lost in play.
- **White screen while driving closed**: the owner no longer sees it on NonbigR's runtime, and the
  runtime's warning for a view slot past the host heap never fired in the day's session logs. Taken
  off the progress board.
- **Bench fix** (`tools/play-bench.ps1`): it stopped with an error after every complete run, before
  writing `result.json` (a subtraction of two times PowerShell found ambiguous); fixed and checked.
- **GPU device removed (`0x887A0005`) closed**: no device removal in about 75 minutes of the owner's
  play and 45 minutes standing on 2026-12-08 with the 2048 MiB shader heap (`crashes.log` has no
  entry after 2026-12-07). Progress 90.8 % to 91.9 %.

- **Output sized to the monitor**: with resolution at `default` the game made every frame at
  its own 3840x2160 and shrank it to fit; now the largest 16:9 size that fits the primary monitor
  is used (the file keeps `default`). Found in the test PC's session of 2026-12-08: 2560x1440 on a
  1920x1080 monitor. `NONBIGR_RESOLUTION_FIT=0` keeps the game's own.
- **First run of the next runtime** (2026-12-08, `19b8649`): 45 minutes, no crash, the game held at
  30.0 fps median with DLSS frame generation 2x on a 60 Hz monitor, no stall over 0.5 s in the
  world. The character stood still; nobody played.
- **Draw later** (F1 → Frames → Pipeline wait per frame): a pipeline met for the first time in
  play no longer holds the whole frame 1-2 s while it compiles; that draw is left out until it is
  made. The cause of the stalls of the 2026-12-08 sessions, found in their logs. Not seen in game.
- **DLSS model** row (F1 → Upscaling): K by default (2-7 % faster than M on RTX 40 cards in
  published tests), M or L.
- **Faster starts after a settings change**: the frame cap, even pacing, the DLSS model and other
  play switches no longer invalidate the list of pipelines already on disk.
- **Runtime brought up to date** (base `06c7b85`): held queue waits keep their fence, ray-traced
  index buffers sized from every block, the world LOD scale held at what `lod_scale` asks (it was
  ignored about 40 s into a session), a pipeline cache file written by another worker read as a hit,
  less scratch memory in buffer ranges and copy-backs, and others. 1077 of 1077 tests pass.
- **NonbigR's own name** everywhere a player sees it; everyone whose work is in the build is named
  in the README's Third party section and THIRD-PARTY-NOTICES.txt. The runtime's source patch moved
  to `patches/nonbigr-runtime-current` (with BASE.txt).
- Tried and dropped: a faster mip-tail untiling from an open upstream branch, measured 2-4 % slower
  on full-size texture levels on the test PC.
- **Runtime moved to larp's newest main** (`f288cf6`): 180 larp commits newer than 0.6.0's base
  (performance: empty command lists not submitted, repeated state skipped, the frame interval
  reused; fixes: sparse unmaps, barrier scopes, wave32 lanes, DLSS frame generation reprojection
  and history resets, settings.ini kept, the shader heap size in play.log, and many crash and
  parse fixes). NonbigR's 11 commits on top. 1025 of 1025 tests pass. Not played yet.
- **Italian** in the F1 menu: NonbigR's 44 new rows in English until translated.
- **Frame generation** set on in the test PC's play folder (DLSS 2x, Reflex on); not measured yet.

- **Hold 30 taken out** (runtime `390679f`): measured 2026-12-08, each of its render-size steps
  froze the picture 2.3-2.6 s and the smaller sizes did not raise the frame rate.
- **First session with the shader heap at 2048 MiB** (2026-12-08): 7 minutes, no crash, median
  30.0 fps with ray-traced shadows at their lowest and DLSS balanced.

- **Crash fix offered at start**: both play sessions of 2026-12-07 on the test PC ended with
  `0x887A0005` (GPU device removed) after 5-7 minutes, with the NVIDIA shader heap still at its
  512 MiB default. `Play-NonbigR.cmd` now checks the heap at every start and offers the one-time
  fix (`nv-profile --mb 2048` through Windows' Administrator prompt). Waiting for a game test.

- **Hold 30** (runtime `a6080f5`): a new Upscaler mode that lowers the DLSS / FSR render size
  (down to 0.42 of the output) when the frame rate stays under 29 with the graphics card the limit,
  and raises it again when the card has room. Opt-in: F1 > Upscaling > Upscaler mode > hold 30.
  Built and unit-tested; not yet measured in game.
- **NonbigR's own look**: the window is titled NonbigR with the repo link; the F3 panel and the F1
  menu are repainted (graphite and mint, NonbigR's name, github.com/LowBacon/NonbigR, fps coloured
  against 30, the share of the last minute held at 30).

- **2026-12-07, F1 menu: 13 more settings** (the owner: "make the F1 menu even better with more
  settings"). larp's switches that only an environment variable reached are now F1 rows, taken
  at the next start: even frame pacing (on by default), pipeline wait per frame, the HUD kept out
  of generated frames, compile threads and priority, keeping drawn, world-load or every pipeline,
  fade-in variants prepared ahead (Frames); streaming threads and kept texture levels (Memory);
  HDR10 (Display); the mouse camera, direct or as a stick (Controls). Every row is in all ten
  languages. Tests, all passing, 0 failed (2026-12-07): runtime 912 of 912, launcher 90 of 90,
  graphics checks 13 of 13, textures 14 of 14, ZIP tool 12 of 12; the README's test rows show
  these. Not run in the game.

- **2026-12-07, NonbigR's runtime is now larp, renamed, with credit** (the owner: "merge our
  runtime with the other builds and rename it to NonbigR"). Base: gamingwithhomie/larp `5fda31e`,
  the code behind the 27-29 fps builds; from larp-amd, even frame pacing (`NONBIGR_EVEN_PACING`)
  and a bigger performance panel (CPU, RAM, GPU, ray tracing, upscaler, frame generation). F1
  opens larp's tabbed settings menu (display, upscaling, frames, quality, shadows, textures,
  water, memory, controls, HUD) and F3 steps the panel; F10 and F9 still do. `LARP_*` switches
  still read. ReVictory-RDNA3 and Whiplash were looked at; their gains are in larp already or
  they are another code line (`patches/nonbigr-runtime-larp/README.md`). Release tests: 912
  passed, 0 failed. New: `packaging/play` and `tools/assemble_play.py` (a play folder with
  `Play-NonbigR.cmd`, 60 fps cap, even pacing on) and `tools/larp_to_nonbigr.py`. Not run in
  the game yet: no frame rate is claimed until the owner's go and a measured run.

- **2026-12-07, game imports: 584 of 587 bound in full (was 579), 3 in part (was 8).** Five
  labels in `docs/COMPATIBILITY.md` were behind the code, which was read again in 0.5.0's runtime
  and NonbigR's own (the same in both): `XMemIsToolsMemAvailable` returns the retail console's
  exact answer; `D3D12SerializeVersionedRootSignature` passes every version to Windows' own
  function (the old note "E_NOTIMPL on unhandled versions" was wrong); `WinHttpOpen`,
  `WinHttpConnect` and `WinHttpSetOption` keep the game offline exactly as the socket wrappers
  always counted in full do. The game stays offline on purpose. Still in part, with what each
  needs: `XMemGetWorkingSetStatistics` (a game run that logs the memory-class flags),
  `XApuConnect` and `XGSuggestSwizzleMode` (inputs they refuse; none of 228 game logs shows a
  refusal). Character effects (50 of 71) and the open problem steps move only with game runs.
  Launcher tests on the map: 90 of 90.

- **2026-12-07, NonbigR's runtime moved onto current Darner** (`8ac9e815`, 689 commits past
  `e6245bf5`, with larp's submission ports behind switches and `GPU_RO_SKIP` on by default).
  NonbigR's 12 commits were carried over, and 3 were added: clippy on NonbigR's own modules, the
  test suite passing on the renamed tree (three tests expected names from before the rename;
  Darner's policy test failed on D3D12 Memory Allocator's C++ files), and `play` finding the game
  through the configuration's `game_dir`, which V1's ZIP needs. Release tests on the test PC:
  3,608 passed, 0 failed; the two shader tests that failed on `e6245bf5` pass. New patch:
  `patches/nonbigr-runtime/nonbigr-runtime-on-darner-8ac9e815.patch` (15 commits). Not run in
  the game: that, and its frame rate against 0.5.0's runtime, wait for the owner's go
  (`docs/engineering/MEASUREMENT_PLAN.md`).

- **2026-12-07, V1 becomes one ZIP, without the graphical launcher** (the owner's V1 brief;
  `docs/engineering/V1_ZIP_PLAN.md`). `packaging/zip/` holds what the ZIP carries besides the
  runtime: `Start.bat`, which finds its own folder, checks its files, gives the runtime
  `config
onbigr.toml` and passes on the runtime's exit code (2 when a file is missing, nothing
  started); `Diagnose.bat` (configuration, PC report, log zip); a player's README.txt; the
  configuration. `tools/package_zip.py` builds the ZIP with the GPL, THIRD_PARTY.md, every
  crate's license files and SHA256SUMS.txt. It refuses a program that is not NonbigR's runtime
  or that names a user folder. Its `verify` checks a ZIP as a player gets it: safe names,
  checksums, licenses, and both scripts in a moved folder whose path has spaces, `&`,
  parentheses and non-ASCII letters. 12 tests, run in CI (`Package`). No ZIP is published:
  starting it, and the runtime in it, waits for the owner's go.

- **2026-12-07, V1 step 4: storage kept bounded; folders checked.** The logs folder keeps the 20
  newest logs of each job kind (game, build, preparation, ...); the updates folder keeps the 2
  newest launcher backups, the newest launcher a roll back replaced, and the newest download
  (trimmed at every start). Home's checks now make sure the shader cache and logs folders can be
  written (a small file written and deleted; a folder not made yet is judged by the nearest one
  that exists, and is not made by the check); one that cannot be written blocks
  Play with the reason. Settings → Reset and repair can delete the old logs (two clicks; a running
  job keeps its log) and the downloaded updates (the backups stay for a roll back). The saves
  folder is never probed. The dependency checks' tests no longer make folders in the player's
  `%LOCALAPPDATA%\NonbigR`. Step 5 (PNG through `png` instead of `image`) is dropped: eframe
  0.29.1 needs `image` itself, so nothing would be saved. Launcher tests: 90 passed, 0 failed;
  clippy clean with `-D warnings`.

- **2026-12-07, the in-game measurement plan** (`docs/engineering/MEASUREMENT_PLAN.md`): the runs
  toward 30 fps in order, for when the owner says go: the rebased runtime against 0.5.0's, then
  Darner's larp switches one at a time (A B B A, two rounds, three minutes each), with what would
  count as 30 fps. Nothing was run.

- **2026-12-07, V1 step 3: settings can no longer be lost to a torn file.** Before, the launcher
  wrote its settings with a plain write and read a file that did not parse as the defaults, which
  the next save then wrote over: a crash during a save lost every folder, preset and look without
  a word. Now every launcher file (settings, activity, playtime, build history) is written to a
  temporary file, flushed and renamed into place (`store.rs`). A settings file that does not parse
  is kept as `nonbigr-launcher.json.broken` and the player is told. A save that fails is shown in
  the message line or the step's status: setup's Configuration step reports Blocked instead of
  claiming the settings were saved. 4 new regression tests; workspace 112 passed, 0 failed; clippy
  clean with `-D warnings`.

- **2026-12-07, V1 steps 1-2: formatting, clippy, CI, notices.** `rustfmt.toml` records the
  existing style (width 140) and the workspace is formatted once; clippy is clean with warnings as
  errors (one `is_multiple_of`, one documented exception for an 8-argument function); CI now checks
  formatting of every crate, runs clippy with `-D warnings`, runs on changes to any crate, and
  publishes `NonbigR.exe.sha256` beside the artifact. THIRD_PARTY.md lists egui's embedded fonts
  (Hack, Ubuntu Light, Noto Emoji, emoji-icon-font) and their licences.

- **2026-12-07, V1 Phase 0: the engineering audit** (`docs/engineering/`). Measured on the test
  PC: 108 tests pass (launcher 81, gfxdiag 13 on WARP, texture 14); clippy 2 warnings; `cargo fmt
  --check` fails in all 30 files (no `rustfmt.toml`); a clean release build of the launcher 34 s,
  6 s after one changed file. Found: settings written without a temporary file, so a torn file is
  read as defaults and overwritten (settings lost without a message); CI runs neither fmt nor
  clippy and skips two crates; egui's embedded fonts missing from THIRD_PARTY.md; `image` pulls in
  about 20 s of colour-management compile time for PNG-only use. The plan orders the fixes;
  launcher screenshots and in-game measurements wait for the owner's go.

- **2026-12-07, a Goal column and the player's texture test:** the README board and
  docs/PROGRESS.md show each area's goal (100 %) next to its progress, and the step at 60 % reads
  "fixed and waiting for a game test" (also on the launcher's Home page). Black or late textures:
  done (100 %), from the player's own play test (no black textures seen, reported 2026-12-04). The
  same test saw stutter and frame drops while moving the character; recorded, not measured, cause
  not known. Overall: 74 % (73.9 %). The README's merge-conflict lines from 2026-12-04 are gone:
  the board is generated again from docs/progress.json, and the "What is done" marks follow its
  legend (the runtime and the F1 menu yellow, reflections and the white screen red).

- **2026-12-04, progress from the logs:** mouth movement, the crash after loading a save and the
  GPU failure (0x80070057) are done (100 %). Mouth movement: seen right in game on 0.4.4 and
  confirmed by the player. The crash after loading: 32 complete bench runs loaded the save and ran
  their full time, none crashed. The GPU failure: the 17 complete runs after the fix have none.
  Overall: 72 % (71.5 %), from docs/progress.json. Frame rate (16 of 30 fps), textures, heads,
  hardware ray tracing, reflections, the white screen and F1 settings across restarts stay where
  their evidence puts them: the logs do not show them done.

- **2026-12-03, built and unit-tested, the game not started: NonbigR's own runtime.** Built on
  **Darner** `e6245bf5` (TrustNo1's VIctory-NVIDIA under a new name, codefloe.com, GPL-3.0-or-later)
  and renamed NonbigR: crates `nonbigr-*`, program `nonbigr-runtime.exe`, switches `NONBIGR_*`
  (`VICTORY_` and `DARNER_` still read), home `%LOCALAPPDATA%\NonbigR\home`. 12 commits of one
  subject each in `patches/nonbigr-runtime/`: the audio delay, the FidelityFX stand-in, the shader
  translator's last program, `PLACE_SETTLE`, Arbor-mix's `FORCE_PRESSURE` and `PORT_L0` (off), a
  submission-wake benchmark, safety (the old saves folder never moved, no update check), the preload
  per set of switches, NonbigR's name (the F1 credit to Darner kept), the mechanical rename
  (`tools/to_nonbigr.py`), the runtime's own home, and three spots the rename broke (found by its tests). Left out where Darner has its own (the BC3
  copy, depth state, ray tracing index cap, pipeline library trim); the 12 ported pull requests and
  the scoped flush wait for measurements against Darner's rewrite. Tests: core 32, loader 94, app 126 pass; hle and GPU suites: the rename's 15 failures fixed, re-check pending; shader 559 pass on the same code before the rename (2 fail, Darner's own); the launcher 81 passed. The launcher
  builds `apps\nonbigr-runtime` (and Darner's and VIctory's layouts) and knows its `NONBIGR_` marker.
  `bench/measure-next.sh nonbigr` is prepared (0.5.0's runtime against it, alternating, its own home
  and cache), not run. Darner's own figures (RTX 5070, 1440p DLAA): 16.3-16.7 fps against 14.1; not
  measured on NonbigR's test PC; 30 fps not reached in any measured run.

## 0.6.0 - 2026-12-07: the portable ZIP

- **Release is a ZIP now, no launcher.** `NonbigR-0.6.0-windows.zip`: NonbigR's runtime (larp
  `5fda31e` renamed, plus NonbigR's commits up to `c415aa5`), its replacement shaders, DLSS / FSR /
  D3D12 / Visual C++ runtime files as larp's package ships them, `Play-NonbigR.cmd`,
  `HOW-TO-PLAY.txt`, licences and notices. The game is not in it. The launcher's 10 releases are
  removed (tags kept).
- **Play during the first compile** (`wait_at_menu = no`, the default): the game's input is no
  longer held until every pipeline is made.
- **30 fps cap by default** (`frame_rate = 30`) with even frame pacing.
- **Measured** (RTX 4070 Ti, Ryzen 7 5800X3D, 2560x1440, DLSS): median 21.9 fps with the game's
  ray tracing at its default, 30.0 at its lowest; GPU-bound. First-start compile about 30 min,
  97 % of it in NVIDIA's driver. See [docs/PERFORMANCE.md](docs/PERFORMANCE.md). Not a steady 30
  yet: heavy scenes 26 to 29, dips while areas load.

## 2026-12-03 - NonbigR 0.5.0: a redesigned launcher, a new runtime inside

The release's `NonbigR.exe` carries the runtime built from VIctory-NVIDIA `5fabb46e` and all 44
commits of the patch (0.4.4 carried an older base). Commits 1-37 ran the hands-free bench in game
(2026-12-01, 13.7-20.5 fps median), 38-41 one warm-up run (2026-12-02); 42-44 are built and
unit-tested, not yet run in the game. After updating, Prepare runs once more (new shader keys).
Since 0.4.4, in the order they were made (newest first):

- **2026-12-03, release:** the Steady preset's description says it is not measured here as a
  whole and that two of its switches ran slower in single runs of an earlier sweep (2026-12-01:
  `SUBMIT_SPLIT` with `ASK_FIRST` and `OFF_LINE` 14.2 fps, `THIN_THREADS=6` with others 14.8, the
  baselines 16.5 and 18.9). A benchmark of the runtime's fault-safe copy on the test PC's
  processor: as fast as `memcpy` from 4 KiB up, so nothing to gain there. README, ENGINEERING_STATUS
  and docs/dev/DEVELOPMENT.md brought up to date.


- **2026-12-03, latest, built and unit-tested, the game not started:** Arbor-mix's
  `VICTORY_PORT_L0` ported to the runtime (commit `e403230d`, off by default; only with
  `VICTORY_PORT_CONSTANTS=1 VICTORY_PORT_L0=1`): the title's 32-bit graphics heap remade as a
  driver L0 heap at its own addresses instead of imported memory, which NVIDIA serves 8-22 times
  slower. New unit tests on WARP pass (the heap mapped and read by the card, a thread held still,
  the groomed mapping landing in the hole); victory-gpu 1,140 and victory-hle 473 tests pass. The
  patch now has 44 commits. Not measured in the game: docs/research/PORT_L0_PLAN.md.

- **2026-12-03, later, built and unit-tested, the game not started:** a **Steady** preset in the
  launcher with 0Arbor0/Arbor-mix's measured profile (31.0 fps on their RTX 5070 Ti / Ryzen 7
  9700X; not yet measured on NonbigR), its `VICTORY_FORCE_PRESSURE` ported to the runtime (off by
  default), a survey of Arbor-mix, VIctory-Hydra, longroad and VIctory-LITE, and a benchmark of
  `VICTORY_PASSES_HOT` on this PC's processor (`1` worse under load: the default stays off).
  docs/research/OTHER_PROJECTS.md has the details.

- **2026-12-03, launcher 0.5.0, built and unit-tested (79 tests), the game not started:** a new
  look you set yourself. Settings has sections (Appearance, Game & graphics, Downloads, Updates,
  Folders, Advanced); Appearance holds 8 themes plus a custom one from three colours, drifting
  colours, brighter text, navigation as a side rail, top tabs or a dock, five backgrounds (aurora,
  neon grid, gradient, solid, the game's own art), four card styles (glass, solid, outline, neon),
  slanted or upright headings, roundness, size and density, and a pointer light. The Play page is
  rebuilt around one button that shows the next step, with five status lights. Messages now show
  as a toast (before, some were never shown). Memory: the launcher shows its own use (the game not
  counted), a Lite mode keeps no art and redraws little, the window gives its memory back when
  minimized, the launcher minimizes when the game starts (or stays, or closes: your choice), and
  the embedded runtime is no longer read at every start. A settings file from before keeps every
  setting. CI builds and tests the launcher on every push (`.github/workflows/launcher.yml`).

- **2026-12-02, evening, built and unit-tested, not yet measured in the game:** the hardware ray
  tracing path's decoded index buffers have a memory cap (`VICTORY_HWRT_DECODED_IB_MB`, 256 MB)
  and their size is logged (runtime patch: 42 commits). docs/research/OTHER_PROJECTS.md surveys the
  forks still online after the takedowns for ways to 30 fps: the in-place heap ports do not suit
  NVIDIA (measured upstream), the title's Series S profile is untested here and is next.

- **2026-12-02, later, built and unit-tested, not yet measured in the game:** in-place copies
  move their destination buffer back to COMMON after the copy (`VICTORY_PLACE_SETTLE`, on), aimed
  at the 68,451 COPY_DEST debug-layer messages; the view heap pass's pool takes half the hardware
  threads, 4 to 8 (from VIctory-NVIDIA #4875 by Kenzim); #4759 and #4920 merged (opt-in); tests
  for the scoped flush's split and for the views' pool size.
- **2026-12-02, runtime patch (37 commits; 41 with the entry above), built and unit-tested, not yet measured in the game:**
  copies into title memory flush only the refreshes over them; ports of VIctory-NVIDIA pull requests
  #4774, #4876, #4877, #4757, #4775, #4837 (part), #4576, #4337, #4693, #4144, #4347, #4535 (authors
  in THIRD_PARTY.md); a depth-state fix for 25,322 D3D12 debug-layer errors; the translator's build
  script fixed after the folder rename. Docs: ENGINEERING_STATUS.md rewritten from evidence,
  docs/COMPATIBILITY.md (587 of 587 imports bound, 0 missing), docs/REVERSE_ENGINEERING.md,
  docs/research/ (architecture, dependencies, gaps, upstream comparison, D3D12 warnings).
  `tools/ab_report.py` reads in-run A/B logs.
- **Every shader program translates**: 25,694 of 25,694 pass Microsoft's DXIL validator. Before
  this, 25,693; the 0.4.x releases still have 25,693. The last one, the adaptive shadow tracer
  `CS_TraceShadowRays_FullAdaptive`, reused registers for a lane mask on one path and a number
  on another. The translator now reads such a value as the number it is, only where it
  otherwise could not, so every other program translates exactly as before. A regression test
  fails without the fix.
- **Hands-free in-game bench** (`tools/bench.sh`, `tools/sweep.sh`): it starts the game, presses
  Enter through the menus (real keys into the game's window), walks a fixed route, measures, and
  closes the game. Each run writes its own `result.json`: status (complete / crashed / ended /
  no-world), exit code, fps, frame times, stutter counts and memory.
- **Measured** (ten runs, docs/PERFORMANCE.md):
  - baseline 15.6-16.8 fps median;
  - none of the memory or residency switches beat that spread;
  - Series S uses about 3.5 GB less memory and 1 GB less video memory.
  - 30 fps is not reached. The CPU work that copies the console's memory to the card (about 50 ms
    of a 60-64 ms frame) is the limit.
- **Cutscenes seen working in game** (a new game from the start): mouth movement and sound
  right, some stutter, a few details late.
- A diagnostics start with the D3D12 debug layer no longer forces a 25-minute preload.
- README: one progress board, written from docs/progress.json. docs/TESTING.md added.
- **GPU failure fixed** ("a host command list did not close", 0x80070057, which ended runs while
  loading and about 6 minutes into the new game's intro). The D3D12 debug layer named it: a
  texture copy from BC3 into BC7. The console copies the bytes; D3D12 refuses copies between
  format families. Such copies now go through a buffer on the card. The save that failed at
  5 min 17 s of world ran 10 minutes clean (one run so far).
- The bench starts every run from one frozen save. The game autosaves into its folder, so runs
  had been starting where the previous one ended.

## 2026-11-30 - NonbigR 0.4.4: first in-game test of 0.4.x, stutter fix

- **Tested in game** (RTX 4070 Ti): the 0.4.3 runtime preloaded every shader and all 76,595 recorded
  pipelines before the first start (26.3 min, once), started, and ran in the world. With the game's
  ray tracing on and frame generation off: 10.9 fps median (p10 2.1, p90 12.8). The card is idle
  most of a frame (1-9 ms of 78): the CPU-side copy work (about 50 ms a frame) is the limit.
  Details: docs/PERFORMANCE.md.
- **Stutter fix**: switching F1's ray tracing on after a preload left its shaders unmade, so the
  game made 400-500 pipelines a second mid-play (seconds at 0.2-0.9 fps). A preload is now
  recorded per runtime and per set of shader-affecting switches (`pipelines/preloaded/<key>`); a
  change preloads once at the next start instead of stuttering.
- Progress board: 65 % (pipelines made ahead now measured at 100 %).

## 2026-11-30 - NonbigR 0.4.3: every test passes, progress board, NonbigR everywhere

- **Every test passes.** Runtime: 2,321 passed, 0 failed, 95 ignored (shader, GPU, HLE, loader,
  app). Launcher and tools: 96 passed, 0 failed. Two tests were made exact: the barrier test
  now knows a UAV load nothing reads is removed first (checked with dxc: zero loads left), and
  the range-read test no longer counts other tests' remappings against itself.
- **Runtime on VIctory-NVIDIA `e1251c31`** (two upstream commits newer: the pipeline book survives
  a translator update; shaders preload on a new version's first start). PortWatch ranks this
  base first (90 %).
- **NonbigR everywhere a player looks**: the runtime file is `NonbigR-Runtime.exe`; the game
  window, the title bar's fps counter, the GPU name the game reads, Windows' power request, the
  runtime's messages and its help all say NonbigR. The launcher replaces the unpacked runtime
  whenever it differs byte for byte (it compared only sizes before).
- **F1 menu redesigned**: NonbigR's colours by kind of line (pink title band, violet band on the
  picked line, gold values, pink changes, cyan note) for every swap-chain format.
- **Progress board**: "Road to a 100 % playable build" (61 %) in the README and on Home, from
  `docs/progress.json`; a done / not done / not tested table.
- Fluxer community link (https://fluxer.gg/Z36ZMTp9) beside Discord.

## 2026-11-30 - NonbigR 0.4.2: every character effect draws

- **Mesh linking on by default** (`VICTORY_MESH_LINK=1`, VIctory-NVIDIA #854; Settings → Graphics →
  Draw every character effect). The 71 mesh programs whose outputs pass Direct3D 12's 32 KB
  (characters with blood decals, spatter or fire, and some mirror reflections) were skipped. Now
  each is translated again against the pixel program it draws with, keeping only the outputs
  that program reads. Checked offline: all 85 mesh + pixel pairs recorded in play link, pass
  Microsoft's validator and make pipelines on an RTX 4070 Ti.
- Offline census: **25,693 of 25,694 programs validate** (was 25,622). Left: one compute shadow
  tracer.
- `tools/book_pairs.py`: lists the mesh + pixel pairs a pipeline book recorded for chosen
  programs (matched by the BLAKE3 of their code), for the offline batch's `VICTORY_PAIRS`.
- Run **Prepare** again after updating: the switch is part of the shader cache's key.

## 2026-11-30 - NonbigR 0.4.1: fixes for 0.4.0's runtime and shader cache

### Runtime: VIctory-NVIDIA 84bd61e2
- The base moved from `c71899d9` to `84bd61e2` (16 upstream commits newer, the same day). They
  fix two faults 0.4.0's base had:
  - its new copy-back classes (#3838) broke characters' heads; play's defaults no longer turn
    them on (78978f86);
  - the renderer's port constants were read from in-place memory over the bus (3 fps where it
    happened); now off unless set (ffe92c57).
- Also: draws wait for their pipeline (66124155), slot eviction race fixes (#3750, #3994),
  512 MB kept below 4 GiB for the title's 32-bit reservations (#4043), native output at
  2560x1440 on every monitor (cbb4fe61), and `victory shaders`, `warm` and `preload` now take
  play's defaults (#4067).
- NonbigR's 10 commits replayed without a conflict. Tests: 2,239 passed, 1 failed (upstream's
  barrier-coalescing hardware test), 94 ignored.
- Offline shader census: 25,622 of 25,694 programs validate (99.7 %). Left: 71 mesh programs
  of characters with decals, spatter or fire whose outputs pass D3D12's 32 KB limit, and one
  compute shadow tracer.

### The shader cache Prepare makes is now the one the game uses
- On 0.4.0, **Prepare** translated shaders without three switches `victory play` turns on that
  are part of the shader cache's key (`VICTORY_BVH_MISS`, `VICTORY_NAN_SCRUB`,
  `VICTORY_SAMPLED_MARKS`). The prepared cache therefore missed in game and shaders were
  translated again while playing. With the runtime taking play's defaults for `shaders` and the
  launcher now passing the F1 menu's home (`VICTORY_HOME`) to preparation as it does to play,
  both carry the same key. **Run Prepare again after updating.**

### Presets
- Performance: page-mapping copies take their lock once a call (`VICTORY_MAP_ONCE`, upstream
  #3850; measured upstream: worst streaming frame 170-210 ms where it was 300-555 ms).
- Cards of 8 GB or less: render targets and depth resident first (`VICTORY_RESIDENCY_PRIORITY`,
  upstream #3804).

## 2026-11-30 - NonbigR 0.4.0 (the project takes the name NonbigR)

### The project is NonbigR
- The project is NonbigR: the repository, crates (`nonbigr-launcher`, `nonbigr-texture`,
  `nonbigr-gfxdiag`), the executable (`NonbigR.exe`), window titles, folders
  (`%LOCALAPPDATA%\NonbigR`), environment words (`NONBIGR_*`), the runtime's F1 menu
  ("NONBIGR SETTINGS", "GITHUB.COM/LOWBACON/NONBIGR - BUILT ON VICTORY-NVIDIA") and the docs.
- The launcher moves the 0.3.x settings folder to `%LOCALAPPDATA%\NonbigR` on its first start
  and reads the old settings file once, its paths pointed at the new folder. Nothing is deleted.
- New logo, from the owner's artwork: sunset and palms, a slanted glowing N with a small star
  (`tools/make_logo_from_art.py`; the full set in `branding/`).

### Runtime: VIctory-NVIDIA c71899d9
- The base moved from VIctory-NVIDIA `df2daafe` to trustno1-coder/VIctory-NVIDIA `c71899d9`
  (30 Nov 2026): 513 merges newer, among them hardware ray tracing through DXR 1.1
  (`VICTORY_HW_RT`, #3706), shadow rays without structures treated as occluded (#3874), the
  particle light atlas as local waves (#3896), folded light-atlas lane-mask joins (#3871), copies
  that remember the ranges they took whole (#3818), page-mapping locks once a call (#3850),
  copy-back by memory class (#3838), residency priority for 8 GB cards (#3804), occlusion queries
  measured on the card (#3715), and the mouth fix #927.
- NonbigR's patch replayed on it: 10 commits, 17 files
  (`patches/victory-nvidia/nonbigr-on-victory-nvidia-c71899d9.patch`). Two earlier NonbigR
  commits are upstream now in their own form (heap view addresses for the shadow tracers, the
  level of detail without an array slice; the #927 mouth fix) and were dropped.
- Tests brought up to the merged tree (upstream's own stale tests: the card compare's capture
  argument, occlusion queries counted as work, the fuzzer's switch names).
- Tests (0.4.0 base): 2,219 passed, 2 failed, 94 ignored; one failure fixed since; the other is
  upstream's barrier-coalescing hardware test in code the patch does not touch.

### Launcher 0.4.0: redesigned
- A new look: a Miami night drawn in code (sunset sky, striped sun, sea, skyline, swaying palms,
  slow neon glows) under dark frosted glass; a top bar; NonbigR Display, the project's own slanted
  face (`tools/make_font.py`, from Poppins under the SIL OFL), for headings and buttons.
- Seven pages: Home, Library, Performance, Build Manager, Settings, Diagnostics, About.
- Live graphs of CPU, GPU 3D engine, video memory and system memory from Windows' performance
  counters; the runtime's own memory and video memory while it runs.
- Get everything: DLSS, FSR 3 and the MFG Unlocker where the PC needs them; with developer tools,
  rustup (SHA-256 checked) and Visual Studio Build Tools (signature checked). Real sizes, speeds
  and times left.
- Build Manager: the runtime built in 13 stages with live progress from cargo's own messages,
  a live log, cancel, history; the built runtime checked and installed.
- Updates from GitHub Releases: a window with versions, notes and size; download checked against
  GitHub's SHA-256 digest; a backup kept; roll back in Settings.
- Network code in one file (`net.rs`), HTTPS through Windows' TLS to a fixed list of hosts,
  enforced by tests. No telemetry.
- The Ray tracing preset now runs the card's RT cores (`VICTORY_HW_RT=1`); All in one keeps the
  compute tracer.
- `--page <name>` opens on a page. Measured: window up in 190 ms, 117 MB of memory.
- 64 tests.

## 2026-11-28 - NonbigR 0.3.0 on the merged runtime

The coming release, v0.3.0, will be NonbigR.exe with the merged runtime
inside (not yet released). Earlier releases: v0.1.0, v0.2.0, v0.2.1.

### Runtime base
- The runtime base moved from VIctory-NVIDIA 9d6300fa to VIctory-NVIDIA
  df2daafe (pepezin-ai / trustno1-coder, GPL-3.0-or-later; on
  readmet3xt-lab's foxhound, on Marvisak's VIctory). df2daafe is 50
  upstream commits newer.
- Upstream brought: open water without dark blocks (35c15608); placed views
  ignore padding words (PR #58, "confetti on faces"); ambient probe purple
  blotch fix; BC7 rotation fix (BCPack); raw buffer views clamped; an
  in-game F1 settings menu and F3 stats panel; DLSS Super Resolution and
  DLSS Frame Generation through NVIDIA Streamline; AMD FSR 3 frame
  generation for cards without DLSS Frame Generation; an MFG Unlocker
  option (someone else's MIT mod, github.com/dashdogy/MFG-Unlocker, for
  RTX 20/30, off by default); PS5 DualSense input; fullscreen, mouse and IME
  window options; optional Bink skip; `victory play` (one-command start);
  and `victory get-dlss`, `get-fsr`, `get-mfg`, `get-d3d12` download
  commands (they fetch from NVIDIA's, AMD's or the mod author's own GitHub
  with SHA-256 checks).
- NonbigR's patch on df2daafe:
  [nonbigr-on-victory-nvidia-df2daafe.patch](patches/victory-nvidia/nonbigr-on-victory-nvidia-df2daafe.patch),
  commit list [COMMITS-df2daafe.txt](patches/victory-nvidia/COMMITS-df2daafe.txt)
  (9 commits, 32 files). The older patch on 9d6300fa
  ([nonbigr-on-victory-nvidia-9d6300fa.patch](patches/victory-nvidia/nonbigr-on-victory-nvidia-9d6300fa.patch),
  [COMMITS.txt](patches/victory-nvidia/COMMITS.txt)) stays for reference.
- The 9 commits carry: audio delay (`VICTORY_AUDIO_DELAY_MS`); FidelityFX
  pseudo-module stages 1-2 and logging (NonbigR's stand-in for the title's
  FSR upscaler with AMD's PC DLLs, `VICTORY_FFX_DIR`); the fxceless #927
  mouth fix (tippythetaidum); validator signature fixes; a level-of-detail
  query fix and heap descriptors read from title memory for 4 shadow
  tracers, plus offline translate-and-validate and disassembly tests; the
  F1 menu shows "NONBIGR SETTINGS" and "GITHUB.COM/LOWBACON/NONBIGR -
  BUILT ON VICTORY-NVIDIA" (credit kept); the FidelityFX stand-in only when
  `VICTORY_FFX_DIR` names a folder with `amd_fidelityfx_loader_dx12.dll` and
  `amd_fidelityfx_upscaler_dx12.dll`; and `victory play` keeps
  `VICTORY_HOME` across its restarts.

### Crash fixed
- Before the fix, the merged build crashed twice at the same place, about
  50 s after loading a save: integer divide by zero (0xc0000094) in the
  game's own code.
- Cause: NonbigR's FidelityFX module claimed
  `amd_fidelityfx_upscaler_xbox.dll` with no AMD PC files. The title's
  upscaler context failed. Upstream's DLSS interposer saw no context (0
  upscales by DLSS; log: "an upscale dispatch on a context we did not see
  made"). The title then divided by zero.
- Fix: the FidelityFX stand-in is used only when `VICTORY_FFX_DIR` names a
  folder with both AMD PC DLLs.
- After the fix: DLSS took the upscales (324 and counting), the warning did
  not appear, and a play session ran about 12 minutes past the old crash
  point and closed normally.

### F1 menu settings
- Started through `victory play`, F1 settings save to a settings file in the
  home folder (`VICTORY_HOME`). Before the fix, the planned first-start
  restart dropped `VICTORY_HOME` and fell back to `%LOCALAPPDATA%\victory`.
  Fixed: `VICTORY_HOME` is now kept.

### Launcher (crates/hgt-launcher 0.3.0)
- Only NonbigR's own runtimes are started or picked by the scan.
  `deps::is_ours` reads the file for NonbigR markers
  ("GITHUB.COM/LOWBACON/NONBIGR" or "VICTORY_AUDIO_DELAY_MS"); the file is
  not run.
- Non-Classic presets start through `victory play` (`presets::play_command`)
  so the F1 menu saves and applies, with `VICTORY_HOME` =
  `%LOCALAPPDATA%\NonbigR\home`. F1-owned settings are passed as play
  options (`--dlss`, `--framegen`, `--fps`, `--series-s`), not `--set`.
- Settings has "Get NVIDIA DLSS", "Get AMD FSR 3" and "Get MFG Unlocker
  (mod)" buttons. They run the runtime's own `get-dlss`, `get-fsr` and
  `get-mfg`. Downloads happen only when pressed. The launcher itself still
  has no network code (enforced by `offline.rs` tests).
- New Performance preset: DLSS Quality and frame generation 2x where
  NVIDIA's files are; worker pools by CPU count (`VICTORY_THIN_THREADS` 12,
  `VICTORY_UNDER_THREADS` 8, `VICTORY_LAND_THREADS` 6 for 16-23 logical
  CPUs; `VICTORY_LAND_THREADS` 8 at 24+; none set below 16);
  `VICTORY_PLACED_ORDER=1`; High process priority. Upstream measured that
  pool and placed-order tuning at +22-29 % in heavy scenes on an RTX 4070
  SUPER. Not yet measured by NonbigR.
- The scan finds NVIDIA Streamline and AMD FidelityFX files in NonbigR's
  home, `%LOCALAPPDATA%\victory`, or a runtime checkout.
- [tools/vendor](tools/vendor) has VIctory-NVIDIA's download scripts
  (`Get-NVIDIA-DLSS.cmd`, `Get-AMD-FSR.cmd`) unchanged, with credit.
- 34 unit tests pass; clippy clean.

### Measurements (test PC: RTX 4070 Ti 12 GB, Ryzen 7 5800X3D, 32 GB, Windows 11)
Figures from 2026-11-28 are indicative. They are not a same-route
back-to-back benchmark.

| What | Result |
|---|---|
| Upstream df2daafe build, tester's own session, DLSS on, frame generation on | world median 13.2 fps; 10th percentile 10.2; 90th percentile 16.6; 441 world seconds |
| Merged NonbigR build, an interior, pipelines still being made (about 290 draws a frame skipped) | 17.3-17.9 fps per-second readings |
| Merged build, same interior, frame generation off (F3 panel) | 12.8 fps; 77.9 ms frame; longest 103 ms |
| Same F3 reading, where the time goes | runtime submitting thread busy 65.7 ms a frame; GPU busy 37.5 ms, idle 35.6 ms waiting for the runtime; copy-back of what the GPU wrote 16.5 ms |
| Same F3 reading, memory | VRAM 7.7 of 11.0 GB plus 6.0 GB shared (system memory); RAM 23.1 GB |
| Earlier, 2026-11-27, same route back to back | 14.2 fps median on 9d6300fa vs 5.8 on the earlier Classic runtime; 5.6 vs 9.2 GB |

- The tester remembered "20 fps" on the upstream build; that was the best
  moments.
- On an RTX 4070 Ti, DLSS Frame Generation runs at 2x. The runtime reports
  "MORE THAN 2X NEEDS AN RTX 50 CARD". With 6x through the MFG Unlocker the
  tester saw 80-100+ fps shown, with cars looking and handling oddly while
  driving. Frame generation shows frames; it does not raise the game's own
  rate, and generated frames guess motion.
- Target remains 30 fps in the world; not reached. The measured limit is
  CPU-side: preparing title memory for the GPU and copying back.

### Shader validation and tests
- Offline validation (Microsoft dxil.dll, 32-lane): 25,600 of 25,889
  programs validate (98.9 %); every vertex and pixel program (14,247); mesh
  8,694/8,765; compute 2,659/2,682; geometry 0/195. Measured on the 9d6300fa
  build; re-checked on df2daafe on 2026-11-28: the same counts.
- Runtime suite on the 9d6300fa build: 1,031 of 1,032 pass. One upstream
  test (`victory-gpu watch::tests::what_is_put_in_beside_the_guards_is_told_at_every_view`)
  fails only when tests run in parallel and passes alone; all 408
  victory-gpu tests pass with `--test-threads 1`. Merged df2daafe suite:
  1,078 passed, 0 failed, 52 ignored (2026-11-28).

### Known issues seen on the merged build (2026-11-28)
- Reflections look wrong. The runtime does not build the title's
  ray-tracing structures, so reflection rays miss and get the title's sky
  light (blue, far brighter than rooms). The runtime's reflection estimate
  (`VICTORY_AMBIENT_SPECULAR`) replaces it on opaque surfaces only (log:
  "surfaces: opaque", about 110 dispatches per 10 s). Glass and other
  transparent surfaces keep the sky light (cyan sparkle).
  `VICTORY_AMBIENT_SPECULAR_ALPHA=1` covers them too, but upstream left it
  off because on water it made dark patches (it reads the depth under the
  water). A test with it on is prepared, not yet reported. Floors keep
  grainy half-resolution reflection noise.
- A white screen sometimes while driving that fades slowly. Suspected: the
  temporal upscaler (DLSS) history after a bad frame. Not confirmed. Test:
  F1, DLSS off.
- Black or late textures: graphics memory full ("the card has no room for
  new ones", about 79,500 times in one session with frame generation on).
  Frame generation takes 1.5-2 GB and the runtime then caps textures at
  80 %.
- Draws are skipped until their pipelines are made: 88,782 pipelines
  recorded. `victory warm` makes them ahead (about 35 minutes with the game
  closed).
- RAM: about 20-23 GB for the game process on a 32 GB PC.
- The game's save body is encrypted (entropy 7.999 bits/byte). NonbigR
  does not edit saves.

## 2026-11-24
- Milestone: 3D models and lighting visible on RTX 4070 Ti using the fxceless/victory-gta6 fork (user report). Not playable: 0.4 fps, flicker on first start.
- VIctory patch 0014: mesh programs the wave64 emulation cannot follow fall back to host waves (counted). Offline translate: 8,214 of 8,713 mesh programs emit (1,486 emulated, 6,728 fallback), was 1,629 with 0013 alone.
- VIctory patches 0012–0013: guarded wave ops by predication; wave64 emulation in mesh shaders.
- gfxdiag: divergent wave64 ballot by predication proven correct (compute + mesh, RTX 4070 Ti).
- gfxdiag: wave64 check also runs as a mesh shader (passes on RTX 4070 Ti and WARP).
- gfxdiag: `wave64` check — measures host wave size and proves two-half
  wave64 ballot emulation against the console answer (RTX 4070 Ti: 32 lanes).
- Patch series 0001–0011 exported (adds wave64 emulation, queue waits, title).
- Found: run 19's empty G-buffer coincides with 469 mesh shaders refused by an
  unfinished experiment; removing it exposes a GPU removal at world start.
- Docs: MASTER_STATUS, KNOWN_FAILURES, ROOT_CAUSE_ANALYSIS, TEST_RESULTS,
  NVIDIA_WAVE64_COMPATIBILITY.
