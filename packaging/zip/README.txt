NonbigR
=======

NonbigR runs your own copy of an Xbox Series title on Windows, through NonbigR's runtime
(NonbigR-Runtime.exe: Darner, GPL-3.0-or-later, with NonbigR's changes on top). This ZIP holds
no game files: you need your own copy of the game.

https://github.com/LowBacon/NonbigR
Discord: https://discord.gg/g6FZ9XwW8j
Fluxer:  https://fluxer.gg/Z36ZMTp9


What you need
-------------
- Windows 10 2004 (build 19041) or newer, or Windows 11, 64-bit.
- A Direct3D 12 graphics card with 8 GB of video memory or more, and a current driver.
- Microsoft's Visual C++ Redistributable 2015-2022 (x64).
- 32 GB of memory recommended (16 GB can run with lighter settings on the F1 menu's memory page).
- 20 GB or more free for the shader and pipeline caches.
- Your own copy of the game (the folder with game_scarlett_master.exe).


Starting
--------
1. Extract the whole ZIP into a folder of its own (any drive; spaces in the path are fine).
   Starting Start.bat from inside the ZIP window does not work.
2. Open config\nonbigr.toml in Notepad and set game_dir to your game's folder, e.g.
       game_dir = 'D:\My games\GTA VI'
   (or skip this and start Start.bat with the game's path, see below).
3. Double-click Start.bat.

The first start prepares the game's shaders and pipelines once (it can take half an hour or
more); later starts are quick. F1 in the game opens NonbigR's settings menu.

From a command prompt, any play option can follow:
    Start.bat "D:\My games\GTA VI\game_scarlett_master.exe" --dlss balanced
    NonbigR-Runtime.exe play --help      lists the options

Start.bat and Diagnose.bat download and install nothing. The runtime fetches other makers'
files only after asking you, each from its maker: AMD's FSR 3 files (on a card without DLSS
Frame Generation), Microsoft's newer Direct3D 12 runtime (on Windows 10, into D3D12\ beside the
program), and the MFG Unlocker mod when you turn it on in F1. By hand: NonbigR-Runtime.exe
get-dlss, get-fsr, get-d3d12 or get-mfg.


Where things are
----------------
This folder           the program, its configuration (config\), licenses, Diagnose.bat's notes (logs\)
%LOCALAPPDATA%\NonbigR\home         the runtime's home (or NONBIGR_HOME when set):
    data\                 the game's saves. Back this folder up; deleting NonbigR keeps it.
    cache\                shader and pipeline caches (several GB; safe to delete, made again)
    logs\                 one log per play, and crashes.log
    nonbigr-settings.txt  the F1 menu's choices

Your earlier runtimes' folders (%LOCALAPPDATA%\victory, %LOCALAPPDATA%\darner) and the saves in
them are never moved, changed or linked.

To remove NonbigR: delete this folder, and %LOCALAPPDATA%\NonbigR\home\cache for the caches.
Keep home\data if you want your saves.


When something goes wrong
-------------------------
- Start.bat says which file is missing, or shows the runtime's exit code and where its log is.
- Diagnose.bat writes config.txt and pc.txt into logs\ and zips the newest play and crash logs
  (no saves, settings or game files). Read them before you share them: they hold folder paths.
- A config\nonbigr.toml with a line the runtime does not know stops the start with that line
  named. Copy nonbigr.example.toml's lines, or delete the file to use the defaults.


Frame rate
----------
No frame rate is promised. NonbigR's own measured runs (RTX 4070 Ti, Ryzen 7 5800X3D) were
13.7 to 20.5 fps median in the game's world; 30 fps has not been reached in any measured run.
It depends on your card, processor and settings. CHANGELOG.md says what changed in this version.


Checking the download
---------------------
SHA256SUMS.txt holds the SHA-256 of every file here. In PowerShell, in this folder:
    Get-FileHash NonbigR-Runtime.exe -Algorithm SHA256
and compare with its line.


Licenses
--------
NonbigR-Runtime.exe is GPL-3.0-or-later; its source is Darner with NonbigR's patch
(patches\nonbigr-runtime in NonbigR's repository). licenses\ holds the GPL, THIRD_PARTY.md
(who wrote what NonbigR stands on) and the license of every library built into the program.
NonbigR is not made by, endorsed by or affiliated with the game's publisher.
