NonbigR - play folder (the runtime built on larp)
==================================================

NonbigR's runtime is larp (https://github.com/gamingwithhomie/larp, GPL-3.0-or-later) renamed,
with two changes from larp-amd (https://github.com/iceboerg00/larp-amd): even frame pacing and a
bigger performance panel. Credits: larp's README, kept in the runtime's sources.

Start
-----
1. game-dir.txt: one line, your game's folder (the one holding game_scarlett_master.exe).
2. Play-NonbigR.cmd (as an Xbox Series X) or Play-NonbigR-SeriesS.cmd (as a Series S, for cards
   with 8-12 GB of video memory).
3. The first start translates and compiles the game's shaders (the counter at the top). With
   wait_at_menu = no (options.ini, the default) you can play at once: the compiling goes on
   beside the game and a pipeline it has not made yet is made when first drawn (short stutters).
   wait_at_menu = yes holds the game at its first screen until 100 %. Later starts are quicker.

In the game
-----------
F1 (or F10)  settings menu: tabs for display, upscaling, frames, quality, shadows, textures,
             water, memory, controls, HUD. Frames has even pacing (on), the pipeline wait,
             compile threads and pipeline keeping; Memory the streaming threads and texture
             cache; Display HDR10; Controls the mouse camera. Kept in data\.
F3 (or F9)   performance panel: small, medium, off. Shows fps (coloured against 30), frame time,
             the share of the last minute held at 30, 1 % and 0.1 % lows,
             the graph of the last frames, CPU, GPU, RAM, VRAM, ray tracing, upscaler.
F7           first person.

Folders
-------
bin\         the runtime (nonbigr-runtime.exe), its replacement shaders, DLSS, FSR, D3D12
cache\       translated shaders and pipelines (may be deleted; it is made again)
data\        the game's saves and settings: back it up
logs\        play.log of the last start
options.ini  frame-rate cap (30), stream budget, wait_at_menu

NVIDIA cards: once, from an Administrator PowerShell, raise the driver's shader heap:
  & "<this folder>\bin\nonbigr-runtime.exe" nv-profile --mb 2048
(--mb 1024 for 8 GB cards). Without it the card can stop with 0x887A0005.

Nothing is downloaded. The game's own folder is only read.
Community: Discord https://discord.gg/g6FZ9XwW8j  Fluxer https://fluxer.gg/Z36ZMTp9
