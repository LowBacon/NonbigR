# NonbigR play-folder bench: measures the game standing still where a save leaves it, with
# settings changed only in the run's own copy. Without -Yes it only says what it would do.
#
#   powershell -File tools\play-bench.ps1 -Label base -Trials 2 -Yes
#   powershell -File tools\play-bench.ps1 -Label odd075 -Set object_detail_distance=0.75 -Trials 2 -Yes
#
# Safe by construction:
# - every run works on its own copy of the data folder (saves, settings.ini, menu_style.ini),
#   made from -From (default: the play folder's data\ as it is when the bench starts, copied once);
#   the play folder's data\ and logs\ are never written (launch.ps1 -DataDir / -LogPath);
# - it does not start while a game is running, and it waits for the RAM of the one before;
# - every run has its own folder <Out>\<label>-<time>-t<n>-<id>\ with run.log (the runtime's own),
#   bench.log (what the bench did), result.json and summary.txt (written whole or not at all),
#   and pictures of the window. Nothing is shared between runs, and a reader of any file (an
#   editor, tail -f) cannot stop the bench: its own notes are written with sharing allowed and
#   a failed note is skipped, not fatal.
#
# A run is "complete" when the world was drawn (2,000+ draws a frame three times in a row) and
# measured for -WorldSeconds; the first -SkipSeconds of it are left out (streaming). Otherwise
# "did-not-start", "no-world" (none in -NoWorldMinutes, 25 by default) or "ended" (the game went away). Only complete
# runs count in the label's summary, which gives the median of the runs and every run's figures.
param(
    [Parameter(Mandatory)][string]$Label,
    [string[]]$Set = @(),
    [int]$Trials = 1,
    [int]$WorldSeconds = 240,
    [int]$SkipSeconds = 60,
    [int]$NoWorldMinutes = 25,
    [string]$Play = 'E:\GTA\NonbigR-work\NonbigR-play',
    [string]$From,
    [string]$Out = 'E:\GTA\NonbigR-work\bench\play',
    [switch]$Yes
)
$ErrorActionPreference = 'Stop'
$tools = $PSScriptRoot
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
if ($Label -notmatch '^[A-Za-z0-9_.-]+$') { throw "label: letters, digits, _ . - only, not $Label" }
foreach ($s in $Set) { if ($s -notmatch '^[a-z0-9_]+=[^=\r\n]+$') { throw "-Set takes key=value, not $s" } }

function Note([string]$dir, [string]$msg) {
    $line = '{0:HH:mm:ss} {1}' -f (Get-Date), $msg
    Write-Host $line
    if (-not $dir) { return }
    for ($i = 0; $i -lt 20; $i++) {
        try {
            $fs = [IO.File]::Open((Join-Path $dir 'bench.log'), 'Append', 'Write', 'ReadWrite, Delete')
            try { $b = [Text.Encoding]::UTF8.GetBytes($line + "`r`n"); $fs.Write($b, 0, $b.Length) } finally { $fs.Dispose() }
            return
        } catch { Start-Sleep -Milliseconds 100 }
    }
}
function Write-Whole([string]$path, [string]$text) {
    $tmp = "$path.tmp"
    [IO.File]::WriteAllText($tmp, $text, (New-Object Text.UTF8Encoding $false))
    Move-Item -LiteralPath $tmp -Destination $path -Force
}
function Game { Get-Process nonbigr-runtime -ErrorAction SilentlyContinue | Select-Object -First 1 }
function FreeGB { (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
function Median([double[]]$v) {
    if (-not $v -or $v.Count -eq 0) { return $null }
    $s = $v | Sort-Object; $n = $s.Count
    if ($n % 2) { return $s[($n - 1) / 2] } else { return ($s[$n / 2 - 1] + $s[$n / 2]) / 2 }
}

if (-not (Test-Path "$Play\bin\launch.ps1")) { throw "no play folder at $Play" }
if (-not (Select-String -Path "$Play\bin\launch.ps1" -Pattern '\$DataDir' -Quiet)) {
    throw "$Play\bin\launch.ps1 has no -DataDir: copy packaging\play\bin\launch.ps1 there first"
}
$plan = @(
    "label $Label, $Trials run(s), $WorldSeconds s of world each (the first $SkipSeconds s left out)",
    "settings changed in each run's copy: $(if ($Set) { $Set -join ', ' } else { 'none (the copy as it is)' })",
    "data copied from: $(if ($From) { $From } else { "$Play\data (snapshot at the start)" })",
    "runs in: $Out"
)
if (-not $Yes) { $plan | ForEach-Object { Write-Host $_ }; Write-Host 'dry run: add -Yes to start the game'; exit 0 }
if (Game) { throw 'a game is running: the bench starts only when none is (it never closes yours)' }

New-Item -ItemType Directory -Force $Out | Out-Null
if (-not $From) {
    $From = Join-Path $Out "data-from-$stamp"
    Copy-Item -LiteralPath "$Play\data" -Destination $From -Recurse
}
$results = @()
for ($n = 1; $n -le $Trials; $n++) {
    $id = '{0:x4}' -f (Get-Random -Maximum 65536)
    $run = Join-Path $Out "$Label-$stamp-t$n-$id"
    New-Item -ItemType Directory -Force $run | Out-Null
    $plan | ForEach-Object { Note $run $_ }

    # Wait for the game before (its memory) and never start beside another.
    $waited = 0
    while ((Game) -or (FreeGB) -lt 16) {
        if ($waited -ge 600) { break }
        Start-Sleep 5; $waited += 5
    }
    if (Game) { Note $run 'a game is still running after 10 min: run skipped'; continue }
    Note $run ('free RAM {0:N1} GB' -f (FreeGB))

    $data = Join-Path $run 'data'
    Copy-Item -LiteralPath $From -Destination $data -Recurse
    foreach ($ini in Get-ChildItem $data -Recurse -Filter settings.ini) {
        $lines = [Collections.Generic.List[string]](Get-Content -LiteralPath $ini.FullName)
        foreach ($s in $Set) {
            $k, $v = $s -split '=', 2
            $at = -1
            for ($i = 0; $i -lt $lines.Count; $i++) { if ($lines[$i] -match "^\s*$([regex]::Escape($k))\s*=") { $at = $i } }
            if ($at -ge 0) { $lines[$at] = "$k = $v" }
            else {
                $sec = $lines.IndexOf('[untested]')
                if ($sec -ge 0) { $lines.Insert($sec + 1, "$k = $v") } else { $lines.Add('[untested]'); $lines.Add("$k = $v") }
            }
        }
        [IO.File]::WriteAllLines($ini.FullName, $lines)
        Note $run "settings: $($ini.FullName)"
    }

    $log = Join-Path $run 'run.log'
    $launcher = Start-Process powershell -PassThru -WindowStyle Minimized -ArgumentList @(
        '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$Play\bin\launch.ps1`"",
        '-DataDir', "`"$data`"", '-LogPath', "`"$log`"")
    $status = $null; $t0 = $null; $t1 = $null; $started = Get-Date; $world = 0; $shots = 0
    while (-not $status) {
        Start-Sleep 5
        $g = Game
        if (-not $g) {
            if ($launcher.HasExited -or ((Get-Date) - $started).TotalSeconds -gt 120) {
                $status = if ($t0) { 'ended' } else { 'did-not-start' }
            }
            continue
        }
        $draws = 0
        if ($g.MainWindowTitle -match '([\d,]+) draws') { $draws = [int]($Matches[1] -replace ',', '') }
        if (-not $t0) {
            if ($draws -gt 2000) { $world++ } else { $world = 0 }
            if ($world -ge 3) { $t0 = (Get-Date).ToUniversalTime(); Note $run 'in the world' }
            elseif (((Get-Date) - $started).TotalMinutes -gt $NoWorldMinutes) { $status = 'no-world' }
            elseif ($g.MainWindowHandle -ne 0 -and (((Get-Date) - $started).TotalSeconds % 10) -lt 5) {
                & powershell -NoProfile -ExecutionPolicy Bypass -File "$tools\press.ps1" nonbigr-runtime Enter | Out-Null
            }
            continue
        }
        $since = ((Get-Date).ToUniversalTime() - $t0).TotalSeconds
        if ($since -ge 90 * ($shots + 1)) {
            $shots++
            & powershell -NoProfile -ExecutionPolicy Bypass -File "$tools\shot.ps1" nonbigr-runtime (Join-Path $run "shot-$shots.png") | Out-Null
        }
        if ($since -ge $WorldSeconds) { $t1 = (Get-Date).ToUniversalTime(); $status = 'complete' }
    }
    Note $run "status: $status"
    if (Game) { Get-Process nonbigr-runtime | Stop-Process -Force }
    try { $launcher.WaitForExit(30000) | Out-Null } catch {}

    # The run's figures from its own log, inside the measured window.
    $fps = @(); $draws = @(); $prep = @(); $p99 = @(); $longest = 0; $over = @(0, 0, 0); $vram = 0; $budget = 0; $tally = $null
    $measureFrom = if ($t0) { $t0.AddSeconds($SkipSeconds) } else { $null }
    foreach ($f in @($log, "$log.err")) {
        if (-not (Test-Path $f)) { continue }
        $fs = [IO.File]::Open($f, 'Open', 'Read', 'ReadWrite, Delete')
        $rd = New-Object IO.StreamReader $fs
        while ($null -ne ($l = $rd.ReadLine())) {
            $l = $l -replace "$([char]27)\[[0-9;]*m", ''
            if ($l -notmatch '^(\S+Z)\s') { continue }
            $ts = [datetime]::Parse($Matches[1], $null, 'RoundtripKind').ToUniversalTime()
            if ($l -match 'frames since the start: ') { $tally = $l.Substring($l.IndexOf('frames since')) }
            if (-not $measureFrom -or $ts -lt $measureFrom -or $ts -gt $t1) { continue }
            if ($l -match 'nonbigr_gpu::host: ([\d.]+) fps, [\d.]+ ms/frame \(([\d.]+) ms preparing.*?, (\d+) draws/frame') {
                $fps += [double]$Matches[1]; $prep += [double]$Matches[2]; $draws += [double]$Matches[3]
            } elseif ($l -match 'times between presents over \d+ frames: .*?99th ([\d.]+), longest ([\d.]+)') {
                $p99 += [double]$Matches[1]; $longest = [math]::Max($longest, [double]$Matches[2])
                if ($l -match 'over 33\.3 ms (\d+), over 50 ms (\d+), over 100 ms (\d+)') {
                    $over = @(($over[0] + [int]$Matches[1]), ($over[1] + [int]$Matches[2]), ($over[2] + [int]$Matches[3]))
                }
            } elseif ($l -match "card's own in use (\d+) MB of a budget of (\d+) MB") {
                $vram = [math]::Max($vram, [int]$Matches[1]); $budget = [int]$Matches[2]
            }
        }
        $rd.Dispose()
    }
    $r = [ordered]@{
        label = $Label; trial = $n; status = $status; settings = $Set; folder = $run
        world_utc = if ($t0) { $t0.ToString('o') } else { $null }
        measured_seconds = if ($t0 -and $t1) { [int]([datetime]$t1).Subtract([datetime]$measureFrom).TotalSeconds } else { 0 }
        samples = $fps.Count
        fps_median = Median $fps; fps_lowest_sample = if ($fps) { ($fps | Measure-Object -Minimum).Minimum } else { $null }
        draws_median = Median $draws; preparing_ms_median = Median $prep
        p99_ms_median = Median $p99; longest_ms = $longest
        frames_over_33ms = $over[0]; frames_over_50ms = $over[1]; frames_over_100ms = $over[2]
        vram_mb_max = $vram; vram_budget_mb = $budget; session_line = $tally
    }
    Write-Whole (Join-Path $run 'result.json') ($r | ConvertTo-Json)
    $text = ($r.GetEnumerator() | ForEach-Object { '{0,-20} {1}' -f $_.Key, ($_.Value -join ', ') }) -join "`r`n"
    Write-Whole (Join-Path $run 'summary.txt') $text
    Note $run "fps median $($r.fps_median), draws $($r.draws_median), p99 $($r.p99_ms_median) ms, longest $longest ms, over 50 ms $($over[1])"
    $results += [pscustomobject]$r
}

$ok = @($results | Where-Object { $_.status -eq 'complete' -and $_.samples -gt 0 })
$sum = @("label $Label ($($ok.Count) of $($results.Count) runs complete)", "settings: $($Set -join ', ')")
if ($ok) {
    $sum += 'median of the complete runs: fps {0}, draws {1}, preparing {2} ms, p99 {3} ms, frames over 50 ms {4}' -f `
        (Median $ok.fps_median), (Median $ok.draws_median), (Median $ok.preparing_ms_median), (Median $ok.p99_ms_median), (Median $ok.frames_over_50ms)
}
$sum += $results | ForEach-Object { 'run {0} {1}: fps {2} (lowest sample {3}), draws {4}, p99 {5} ms, longest {6} ms, over 50 ms {7}, VRAM {8}/{9} MB  {10}' -f `
    $_.trial, $_.status, $_.fps_median, $_.fps_lowest_sample, $_.draws_median, $_.p99_ms_median, $_.longest_ms, $_.frames_over_50ms, $_.vram_mb_max, $_.vram_budget_mb, $_.folder }
Write-Whole (Join-Path $Out "$Label-$stamp.txt") ($sum -join "`r`n")
$sum | ForEach-Object { Write-Host $_ }
