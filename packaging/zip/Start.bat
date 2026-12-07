@echo off
rem NonbigR V1: starts NonbigR's runtime from the folder this file is in.
rem
rem   Start.bat                                    the game from config\nonbigr.toml (game_dir)
rem   Start.bat "D:\My dump\game_scarlett_master.exe"   that game
rem   Start.bat ... --dlss balanced --set NAME=VALUE    any of the runtime's play options
rem
rem Nothing is downloaded or installed by this file. Exit code: the runtime's own,
rem or 2 when a file this folder needs is missing (nothing was started then).
rem Set NONBIGR_NO_PAUSE=1 to end without "Press any key" after an error.

setlocal EnableExtensions DisableDelayedExpansion
set "NB_HERE=%~dp0"
set "NB_RUNTIME=%NB_HERE%NonbigR-Runtime.exe"
set "NB_RC=0"

if not exist "%NB_RUNTIME%" (
    echo NonbigR: NonbigR-Runtime.exe is not in "%NB_HERE%".
    echo Extract the whole ZIP into one folder first, then start Start.bat from that folder.
    echo Starting it from inside the ZIP window does not work: Windows extracts only Start.bat.
    set "NB_RC=2"
    goto :ended
)
if not exist "%NB_HERE%licenses\THIRD_PARTY.md" (
    echo NonbigR: the folder "%NB_HERE%" is incomplete ^(licenses\THIRD_PARTY.md is missing^).
    echo Extract the whole ZIP again; SHA256SUMS.txt lists every file it holds.
    set "NB_RC=2"
    goto :ended
)

rem The runtime reads NONBIGR_CONFIG, else nonbigr.toml in the current folder. One set
rem before this file was started is kept.
if defined NONBIGR_CONFIG goto :config_chosen
if exist "%NB_HERE%config\nonbigr.toml" set "NONBIGR_CONFIG=%NB_HERE%config\nonbigr.toml"
:config_chosen

"%NB_RUNTIME%" play %*
set "NB_RC=%ERRORLEVEL%"
if not "%NB_RC%"=="0" (
    echo.
    echo NonbigR's runtime ended with code %NB_RC%.
    echo If it found no game: set game_dir in config\nonbigr.toml to your game's folder,
    echo or start Start.bat with the game's path ^(see README.txt^).
    echo Its log is in %%LOCALAPPDATA%%\NonbigR\home\logs ^(or NONBIGR_HOME\logs^).
    echo Diagnose.bat in this folder zips what a bug report needs.
)

:ended
if not "%NB_RC%"=="0" if not defined NONBIGR_NO_PAUSE pause
endlocal & exit /b %NB_RC%
