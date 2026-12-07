@echo off
rem NonbigR: the game as an Xbox Series S (less video memory). See bin\launch.ps1.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\launch.ps1" -SeriesS %*
pause
