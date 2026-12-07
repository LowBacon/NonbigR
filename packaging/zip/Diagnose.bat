@echo off
rem NonbigR V1: what a bug report needs, without starting the game.
rem
rem Writes into logs\ (or %LOCALAPPDATA%\NonbigR\diagnose when this folder cannot be written):
rem   config.txt   the configuration the runtime resolves, and whether it is valid
rem   pc.txt       the PC as the game would see it, and the picks for it (nothing is changed)
rem and then zips the runtime's newest play log and crash logs into its reports folder
rem (no saves, settings or game files) and shows that zip in File Explorer.
rem Exit code: 0, or 2 when NonbigR-Runtime.exe is missing.

setlocal EnableExtensions DisableDelayedExpansion
set "NB_HERE=%~dp0"
set "NB_RUNTIME=%NB_HERE%NonbigR-Runtime.exe"
set "NB_RC=0"

if not exist "%NB_RUNTIME%" (
    echo NonbigR: NonbigR-Runtime.exe is not in "%NB_HERE%". Extract the whole ZIP first.
    set "NB_RC=2"
    goto :ended
)
if defined NONBIGR_CONFIG goto :config_chosen
if exist "%NB_HERE%config\nonbigr.toml" set "NONBIGR_CONFIG=%NB_HERE%config\nonbigr.toml"
:config_chosen

set "NB_OUT=%NB_HERE%logs"
if not exist "%NB_OUT%" mkdir "%NB_OUT%" 2>nul
(echo.>"%NB_OUT%\.write-check") 2>nul && del "%NB_OUT%\.write-check" 2>nul && goto :out_chosen
set "NB_OUT=%LOCALAPPDATA%\NonbigR\diagnose"
if not exist "%NB_OUT%" mkdir "%NB_OUT%"
:out_chosen

echo Writing to "%NB_OUT%" ...
"%NB_RUNTIME%" config > "%NB_OUT%\config.txt" 2>&1
echo config.txt: exit code %ERRORLEVEL%
"%NB_RUNTIME%" rig > "%NB_OUT%\pc.txt" 2>&1
echo pc.txt: exit code %ERRORLEVEL%
"%NB_RUNTIME%" zip-logs
echo zip-logs: exit code %ERRORLEVEL%
echo.
echo Attach the zip File Explorer shows, with config.txt and pc.txt, to your report.
echo Read them first: they hold your folder paths.

:ended
if not defined NONBIGR_NO_PAUSE pause
endlocal & exit /b %NB_RC%
