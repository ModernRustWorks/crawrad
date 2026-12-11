<#
.SYNOPSIS
  How long the IDE takes to show its main window: cold and warm shader cache.

.DESCRIPTION
  #228 measured 9.9 s for a release build (09/12/2026). Almost all of it was
  DirectX compiling the 127 shaders; the vendored Makepad keeps a disk cache
  of them (vendor/makepad-platform/src/os/windows/shader_cache.rs). This
  script holds that gain where a CI timer cannot: CI machines vary too much
  run to run for a time limit to mean anything, so the same measurement is
  kept here, run the same way, to compare against.

  Each round starts the IDE twice on an EMPTY shader cache of its own:
    cold  - the first start of a build: every shader is compiled;
    warm  - the next start: every shader comes from the cache.
  It times process start -> the "CrawRAD Studio" window (the splash closes
  then), on an isolated profile (APPDATA and instance of its own), so the
  person's settings and running IDE are never touched.

  Reference, release build, 11/12/2026 (3 rounds, median):  cold 4.8 s   warm 1.8 s.
  #228's baseline was 9.9 s.
  The splash shows each step's time; on a warm start "Loading the interface"
  is ~1.6 s: Makepad generating the shaders' code inside makepad-draw, before
  it asks the cache.

.EXAMPLE
  cargo build --release -p crawrad-ide
  pwsh tools/measure_startup.ps1 -Exe target/release/crawrad-ide.exe -Rounds 3
#>
param(
    [Parameter(Mandatory)] [string]$Exe,
    [int]$Rounds = 3,
    [string]$Project = ''
)

$ErrorActionPreference = 'Stop'
$exePath = (Resolve-Path $Exe).Path
$scratch = Join-Path ([IO.Path]::GetTempPath()) "crawrad-startup-$PID"
$appData = Join-Path $scratch 'appdata'
$cache = Join-Path $scratch 'shader-cache'
New-Item -ItemType Directory -Force -Path $appData | Out-Null

function Measure-Start {
    $env:CRAWRAD_INSTANCE = 'measure-startup'
    $env:APPDATA = $appData
    $env:MAKEPAD_SHADER_CACHE = $cache
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $p = if ($Project) {
        Start-Process -FilePath $exePath -ArgumentList $Project -PassThru
    } else {
        Start-Process -FilePath $exePath -PassThru
    }
    $ms = $null
    while ($clock.Elapsed.TotalSeconds -lt 90) {
        $p.Refresh()
        if ($p.MainWindowTitle -eq 'CrawRAD Studio') { $ms = $clock.ElapsedMilliseconds; break }
        Start-Sleep -Milliseconds 50
    }
    Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 800
    if ($null -eq $ms) { throw 'the main window never appeared within 90 s' }
    $ms
}

$rows = foreach ($round in 1..$Rounds) {
    if (Test-Path $cache) { Remove-Item -Recurse -Force $cache }
    $cold = Measure-Start
    $compiled = (Get-ChildItem $cache -File -ErrorAction SilentlyContinue).Count
    $warm = Measure-Start
    $after = (Get-ChildItem $cache -File -ErrorAction SilentlyContinue).Count
    [pscustomobject]@{
        Round = $round
        'Cold (s)' = [math]::Round($cold / 1000, 2)
        'Warm (s)' = [math]::Round($warm / 1000, 2)
        'Cache files' = $compiled
        'New on warm' = $after - $compiled
    }
}
$rows | Format-Table -AutoSize
$median = { param($xs) $s = $xs | Sort-Object; $s[[int][math]::Floor(($s.Count - 1) / 2)] }
'median  cold {0} s   warm {1} s' -f (& $median $rows.'Cold (s)'), (& $median $rows.'Warm (s)')
# A few new files on a warm start are shaders first drawn AFTER the window
# (a panel opened next): normal. Half the cold count means the cache missed.
$missed = $rows | Where-Object { $_.'New on warm' -gt $_.'Cache files' / 2 }
if ($missed) { 'THE SHADER CACHE MISSED: a warm start compiled like a cold one.' }
else { 'The shader cache was hit on every warm start.' }
Remove-Item -Recurse -Force $scratch -ErrorAction SilentlyContinue
