# NonbigR: starts the game with NonbigR's runtime in this folder and waits for it to end.
# Adapted from larp's package launcher (gamingwithhomie/larp, GPL-3.0-or-later). Started by
# Play-NonbigR.cmd (the game sees an Xbox Series X) and Play-NonbigR-SeriesS.cmd (-SeriesS);
# The game's intro plays unless options.ini says intro = no or -NoIntro is given (-Intro is
# kept for older shortcuts and changes nothing now).
#
# The game's folder is read from game-dir.txt, the frame-rate cap and the stream budget from
# options.ini, both in this folder, at each launch. The shader cache, the game's saves and
# settings and the log stay here too: cache\, data\, logs\play.log (written anew each launch).
# Nothing is downloaded. The game's own folder is only read.
# -DataDir and -LogPath (tools/play-bench.ps1) put the saves and settings and the log elsewhere,
# so a bench run works on its own copy and never on data\ or logs\play.log.
param([switch]$Intro, [switch]$NoIntro, [switch]$SeriesS, [string]$DataDir, [string]$LogPath)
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
$opt = @{ frame_rate = '30'; stream_budget = 'default'; wait_at_menu = 'no'; list_threads = 'off'; cache_folder = 'default'; cpu_profile = 'no'; card_times = 'no'; intro = 'yes' }
if (Test-Path $ini) {
    foreach ($line in Get-Content $ini) {
        $t = ($line -replace '[;#].*$', '').Trim()
        if (-not $t) { continue }
        $k, $v = $t -split '=', 2 | ForEach-Object { $_.Trim() }
        $k = $k.ToLowerInvariant()
        if ($null -eq $v -or -not $opt.ContainsKey($k)) { throw "${ini}: not an option: $line" }
        if ($k -ne 'cache_folder') { $v = $v.ToLowerInvariant() }
        $opt[$k] = $v
    }
}
if ($opt['frame_rate'] -notin '30', '40', '60') {
    throw "${ini}: frame_rate is 30, 40 or 60, not $($opt['frame_rate'])"
}
if ($opt['wait_at_menu'] -notin 'yes', 'no') {
    throw "${ini}: wait_at_menu is yes or no, not $($opt['wait_at_menu'])"
}
if ($opt['list_threads'] -notin 'off', 'on', 'auto') {
    throw "${ini}: list_threads is off, on or auto, not $($opt['list_threads'])"
}
foreach ($k in 'cpu_profile', 'card_times', 'intro') {
    if ($opt[$k] -notin 'yes', 'no') { throw "${ini}: $k is yes or no, not $($opt[$k])" }
}
$cache = if ($opt['cache_folder'] -ieq 'default') { Join-Path $here 'cache' } else { $opt['cache_folder'] }
if ($cache -notmatch '^[A-Za-z]:[\\/]') {
    throw "${ini}: cache_folder is default or a full folder path (as D:\NonbigR-cache), not $($opt['cache_folder'])"
}
New-Item -ItemType Directory -Force -Path $cache -ErrorAction Stop | Out-Null
if ($opt['stream_budget'] -notmatch '^(default|[1-9][0-9]{0,6})$') {
    throw "${ini}: stream_budget is default or a number of MB (as 2000), not $($opt['stream_budget'])"
}

# Only these switches: none taken over from the shell this is started in.
Get-ChildItem env:NONBIGR_*, env:LARP_* -ErrorAction SilentlyContinue | ForEach-Object { Remove-Item "env:$($_.Name)" }
$env:NONBIGR_CACHE_DIR = $cache
$env:NONBIGR_DATA_DIR = if ($DataDir) { $DataDir } else { Join-Path $here 'data' }
$env:NONBIGR_FRAME_RATE = $opt['frame_rate']
if ($opt['wait_at_menu'] -eq 'no') { $env:NONBIGR_PIPELINE_HOLD = '0' }
$env:NONBIGR_DEFER_LISTS = @{ off = '0'; on = '1'; auto = 'auto' }[$opt['list_threads']]
$env:NONBIGR_DLSS_PATH = Join-Path $bin 'dlss'
$env:NONBIGR_FSR_PATH = Join-Path $bin 'fsr'
$env:NONBIGR_DS_TRIGGERS = '1'
$env:NONBIGR_PROMPTS = 'auto'

# NVIDIA's shader heap: at the driver's default 512 MiB the card can stop with 0x887A0005
# (device removed) mid-game. Read-only check each start; the fix is asked for, never made
# silently: it changes a driver setting, so Windows asks for Administrator rights.
$exe = Join-Path $bin 'nonbigr-runtime.exe'
$heap = (& $exe nv-profile 2>$null | Out-String)
if ($heap -match '512 MiB') {
    $mb = if ($SeriesS) { 1024 } else { 2048 }
    Write-Host ''
    Write-Host 'NVIDIA shader heap is at the driver default (512 MiB).' -ForegroundColor Yellow
    Write-Host 'With it the game can crash with 0x887A0005 (GPU device removed).' -ForegroundColor Yellow
    Write-Host "Fix, once for this PC: raise it to $mb MiB (a driver profile for nonbigr-runtime.exe only)."
    $answer = Read-Host 'Fix it now? Windows will ask for Administrator rights [Y/n]'
    if ($answer -notmatch '^\s*[nN]') {
        try {
            $fix = Start-Process -FilePath $exe -ArgumentList 'nv-profile', '--mb', $mb -Verb RunAs -Wait -PassThru
            $heap = (& $exe nv-profile 2>$null | Out-String)
            if ($fix.ExitCode -eq 0 -and $heap -notmatch '512 MiB') {
                Write-Host "Done: $($heap.Trim())" -ForegroundColor Green
            } else {
                Write-Host "Not changed (exit $($fix.ExitCode)): $($heap.Trim())" -ForegroundColor Yellow
            }
        } catch {
            Write-Host 'Not changed: the Administrator prompt was declined.' -ForegroundColor Yellow
        }
    } else {
        Write-Host 'Starting without the fix.' -ForegroundColor Yellow
    }
    Write-Host ''
}

$logs = Join-Path $here 'logs'
New-Item -ItemType Directory -Force $env:NONBIGR_CACHE_DIR, $env:NONBIGR_DATA_DIR, $logs | Out-Null
$log = if ($LogPath) { $LogPath } else { Join-Path $logs 'play.log' }
# The runtime's sampling profiler: a report beside the log every 30 s and at exit.
if ($opt['cpu_profile'] -eq 'yes') {
    $env:NONBIGR_PROFILE = '1'
    $env:NONBIGR_PROFILE_OUT = Join-Path (Split-Path -Parent $log) 'cpu-profile.txt'
}
# The card's time by what ran, and where the title's frame waits: lines in the log every 5 s.
if ($opt['card_times'] -eq 'yes') { $env:NONBIGR_CARD_TIMES = '1' }
Set-Location $here
$args_ = @('run', "`"$title`"", '--execute')
if ($SeriesS) { $args_ += @('--console', 'series-s') }
if ($opt['stream_budget'] -ne 'default') { $args_ += @('--stream-budget', $opt['stream_budget']) }
$args_ += '--'
# -skipToIIS is the game's own argument that starts it past its intro (straight to the first
# interactive screen); it is given only when asked for.
if ($NoIntro -or ($opt['intro'] -eq 'no' -and -not $Intro)) { $args_ += '-skipToIIS' }
Write-Host "NonbigR runtime (github.com/LowBacon/NonbigR)"
Write-Host "game: $title, as an Xbox Series $(if ($SeriesS) { 'S' } else { 'X' })"
Write-Host "options.ini: $($opt['frame_rate']) fps cap, stream budget $($opt['stream_budget']), wait at menu $($opt['wait_at_menu']), list threads $($opt['list_threads']), cache $cache, CPU profile $($opt['cpu_profile']), card times $($opt['card_times']), intro $($opt['intro'])"
Write-Host "in the game: F1 = settings (even pacing, compile threads, HDR... under Frames, Memory, Display), F3 = performance panel"
Write-Host "log:  $log"
$p = Start-Process -FilePath $exe -ArgumentList $args_ -NoNewWindow -PassThru `
    -RedirectStandardOutput $log -RedirectStandardError "$log.err"
$null = $p.Handle
$p.WaitForExit()
Get-Content "$log.err" | Add-Content $log
Remove-Item -LiteralPath "$log.err"
Write-Host "exit $($p.ExitCode)"
exit $p.ExitCode
