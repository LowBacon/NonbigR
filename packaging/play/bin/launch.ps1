# NonbigR: starts the game with NonbigR's runtime in this folder and waits for it to end.
# Adapted from larp's package launcher (gamingwithhomie/larp, GPL-3.0-or-later). Started by
# Play-NonbigR.cmd (the game sees an Xbox Series X) and Play-NonbigR-SeriesS.cmd (-SeriesS);
# -Intro keeps the game's intro video.
#
# The game's folder is read from game-dir.txt, the frame-rate cap and the stream budget from
# options.ini, both in this folder, at each launch. The shader cache, the game's saves and
# settings and the log stay here too: cache\, data\, logs\play.log (written anew each launch).
# Nothing is downloaded. The game's own folder is only read.
param([switch]$Intro, [switch]$SeriesS)
$ErrorActionPreference = 'Stop'
$bin = $PSScriptRoot
$here = Split-Path -Parent $bin

$gameFile = Join-Path $here 'game-dir.txt'
if (-not (Test-Path $gameFile)) { throw 'no game-dir.txt: write your game folder into it (one line)' }
$gameDir = (Get-Content $gameFile -TotalCount 1).Trim().Trim([char]0xFEFF).Trim('"')
$title = Join-Path $gameDir 'game_scarlett_master.exe'
if (-not (Test-Path $title)) { throw "no game at ${title}: fix game-dir.txt" }

# options.ini: `key = value` lines, `;` starts a comment. A key left out keeps the value below.
$ini = Join-Path $here 'options.ini'
$opt = @{ frame_rate = '30'; stream_budget = 'default'; wait_at_menu = 'no' }
if (Test-Path $ini) {
    foreach ($line in Get-Content $ini) {
        $t = ($line -replace '[;#].*$', '').Trim()
        if (-not $t) { continue }
        $k, $v = $t -split '=', 2 | ForEach-Object { $_.Trim().ToLowerInvariant() }
        if ($null -eq $v -or -not $opt.ContainsKey($k)) { throw "${ini}: not an option: $line" }
        $opt[$k] = $v
    }
}
if ($opt['frame_rate'] -notin '30', '40', '60') {
    throw "${ini}: frame_rate is 30, 40 or 60, not $($opt['frame_rate'])"
}
if ($opt['wait_at_menu'] -notin 'yes', 'no') {
    throw "${ini}: wait_at_menu is yes or no, not $($opt['wait_at_menu'])"
}
if ($opt['stream_budget'] -notmatch '^(default|[1-9][0-9]{0,6})$') {
    throw "${ini}: stream_budget is default or a number of MB (as 2000), not $($opt['stream_budget'])"
}

# Only these switches: none taken over from the shell this is started in.
Get-ChildItem env:NONBIGR_*, env:LARP_* -ErrorAction SilentlyContinue | ForEach-Object { Remove-Item "env:$($_.Name)" }
$env:NONBIGR_CACHE_DIR = Join-Path $here 'cache'
$env:NONBIGR_DATA_DIR = Join-Path $here 'data'
$env:NONBIGR_FRAME_RATE = $opt['frame_rate']
if ($opt['wait_at_menu'] -eq 'no') { $env:NONBIGR_PIPELINE_HOLD = '0' }
$env:NONBIGR_DLSS_PATH = Join-Path $bin 'dlss'
$env:NONBIGR_FSR_PATH = Join-Path $bin 'fsr'
$env:NONBIGR_DS_TRIGGERS = '1'
$env:NONBIGR_PROMPTS = 'auto'

$logs = Join-Path $here 'logs'
New-Item -ItemType Directory -Force $env:NONBIGR_CACHE_DIR, $env:NONBIGR_DATA_DIR, $logs | Out-Null
$log = Join-Path $logs 'play.log'
Set-Location $here
$args_ = @('run', "`"$title`"", '--execute')
if ($SeriesS) { $args_ += @('--console', 'series-s') }
if ($opt['stream_budget'] -ne 'default') { $args_ += @('--stream-budget', $opt['stream_budget']) }
$args_ += '--'
if (-not $Intro) { $args_ += '-skipToIIS' }
Write-Host "NonbigR runtime (built on larp, github.com/gamingwithhomie/larp)"
Write-Host "game: $title, as an Xbox Series $(if ($SeriesS) { 'S' } else { 'X' })"
Write-Host "options.ini: $($opt['frame_rate']) fps cap, stream budget $($opt['stream_budget']), wait at menu $($opt['wait_at_menu'])"
Write-Host "in the game: F1 = settings (even pacing, compile threads, HDR... under Frames, Memory, Display), F3 = performance panel"
Write-Host "log:  $log"
$p = Start-Process -FilePath (Join-Path $bin 'nonbigr-runtime.exe') -ArgumentList $args_ -NoNewWindow -PassThru `
    -RedirectStandardOutput $log -RedirectStandardError "$log.err"
$null = $p.Handle
$p.WaitForExit()
Get-Content "$log.err" | Add-Content $log
Remove-Item -LiteralPath "$log.err"
Write-Host "exit $($p.ExitCode)"
exit $p.ExitCode
