# Xbox parity status

[← README](../README.md) · [Known issues](KNOWN_ISSUES.md) · [VODKA comparison](VODKA_COMPARISON.md)

Where NonbigR's picture and start differ from the console's, and how each item stands, on runtime
`dd08f1e` (branch `nonbigr/runtime7`), 2026-12-11. Evidence is the runtime's log from three play
sessions on an RTX 4070 Ti (54 min on `556f726`, 10 and 11 min on `02f0912`), the code, and what
the owner saw. **No frame has been compared with a capture from a console**: there is no console
reference yet, so no item is called the same as the console's picture.

Statuses: **Fixed and verified** (seen right in play or counted in the log), **Implemented, not
fully verified**, **Partly fixed**, **Not implemented**, **Blocked** (needs something we do not have).

| Area | Status | What is known |
|---|---|---|
| The game's intro | Implemented, not fully verified | It was skipped on purpose: the launcher passed the game's own `-skipToIIS` argument (from larp's launcher) unless started with `-Intro`. The runtime does not skip movies (`NONBIGR_SKIP_BINK` and `NONBIGR_SKIP_INTRO` are off unless set). The launcher now plays it unless `options.ini` says `intro = no`. Not yet seen playing. |
| Pipelines the game asks for | Fixed and verified | 89,733 of 89,733 queued pipelines made in each session; 0 "method: not implemented" warnings. Device methods `0x1c8` and `0x218` are the title's fast path into a precompiled pipeline library; they fail on purpose and the title falls back to a creation method the runtime implements. The "29 pipelines skipped" row was from runtime `9d6300fa`. |
| Draws dropped | Fixed and verified | 0 dropped for a missing pipeline and 0 for a missing descriptor table in every 5-second report of all three sessions (865 reports). |
| Indirect executions | Partly fixed | Draws, indexed draws, dispatches and mesh dispatches run on the card. One indirect mesh dispatch signature is dropped once a session (logged once; the per-frame count stays 0). Cause not yet traced. |
| VODKA's replacement shaders | Partly fixed | 16 of 21 in use and seen right. 5 held out because they were written for VODKA's runtime, which expands each 3-vertex rectangle into 6 vertices (see `shaders/disabled/README.md` in the runtime): the tiled light rectangles broke the lower half of the picture; the depth of field tile grid was held for the same cause; the deferred lighting pixel program `43e24028` is held with them and can be checked alone. The game's translated programs draw instead. |
| Textures until they load | Implemented, not fully verified | The 16-frame late upload was the earlier runtime's. This one fills a texture at the game's own fill statements and copies on the card (`texture.rs`, `texevents`); nothing waits for a later frame. Not yet compared with the console's picture. |
| 64-lane console programs on 32-lane NVIDIA waves | Implemented, not fully verified | The 22 compute programs that use all 64 lanes as data translate and validate for 32-lane waves (2,682 of 2,682 compute programs, 2026-12-09). Not yet compared with the console's picture. |
| Ray tracing scene | Implemented, not fully verified | The console's structure builder (`XboxBvhBuilder.dll`) never runs; its calls are answered by structures built with D3D12 (`bvh.rs`). Ray queries skip procedural primitives (the title has none). Whether every object is in the scene as on the console: not checked. |
| Reflections, quality high | Not implemented | 35 errors at *Reflection quality* high (a read of a buffer the card owns); the setting stays on the untested page. |
| Picture settings | Lowered on the owner's PC | DLSS performance, reflections low, GI and particles medium, ray-traced shadows low, two ray-traced shadow kinds off: chosen 2026-12-11 for 30 fps. Not the console's settings. |
| Visual comparison with the console | Blocked | Needs frames captured on a console at the same place, time and weather. None exist here. |
| Physics | Not changed | The game's own code runs as on the console; no difference measured. |

## Performance on the same runtime

From the sessions above, fps by draws a frame: under 4,000 draws 45.5 (42.0 on `556f726`);
8,000-10,000 draws 26.8 (28.5); 10,000+ 23.1 (27.6). The CPU's preparation grows with draws
(about 1.3-1.5 ms per 1,000). Fat LTO against thin LTO on the same runtime: 26.8 against 20.1 fps at
8,000-10,000 draws, so fat LTO stays.
