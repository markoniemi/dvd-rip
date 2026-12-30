<#
.SYNOPSIS
    Rip a disc to tests/raw/rip/<Title>, then copy the raw files to tests/raw/ps/<Title>
    and tests/raw/rs/<Title>.

.DESCRIPTION
    Test material for the episode classification port. The raw MakeMKV output is kept
    exactly as MakeMKV wrote it: no renames, no episode numbers, no staging. The two
    copies let Scripts\NameEpisodes.ps1 and `dvdrip name-episodes` each run on their
    own copy, since both rename files in place.

    Everything under tests/raw is gitignored. Delete it when the implementation is done.

.PARAMETER Title
    Season folder name, for example Downton_Abbey_S03. Must parse as <Show>_S<season>.

.PARAMETER MinLengthSeconds
    Shortest title MakeMKV keeps. Default 300, so episodes and short bonus features
    both come through, as they do on a real disc.

.PARAMETER MakeMkv
    Path to makemkvcon. Default: MakeMKV_Exe from Scripts\config.json, or RipDisc.ps1's default.

.PARAMETER Force
    Replace existing output folders for this title.

.EXAMPLE
    .\tests\rip-raw.ps1 -Title Downton_Abbey_S03
    Rips the disc in the drive, then makes the two copies.
#>

param(
    [Parameter(Mandatory = $true)][string]$Title,
    [int]$MinLengthSeconds = 300,
    [string]$MakeMkv,
    [switch]$Force
)

$ErrorActionPreference = 'Stop'

. (Join-Path $PSScriptRoot '..\Scripts\Config.ps1')
$cfg = Get-RipConfig @{
    DriveLetter = 'J:'
    MakeMKV_Exe = 'C:\Program Files (x86)\MakeMKV\makemkvcon64.exe'
}
if (-not $MakeMkv) { $MakeMkv = $cfg.MakeMKV_Exe }
if (-not (Test-Path -LiteralPath $MakeMkv)) { throw "makemkvcon not found: $MakeMkv" }

if (-not (Get-SeriesInfo $Title)) {
    throw "'$Title' doesn't look like a season folder (expected <Show>_S<season>)."
}

$rawRoot = Join-Path $PSScriptRoot 'raw'
$ripDir = Join-Path $rawRoot "rip\$Title"
$copies = @(
    (Join-Path $rawRoot "ps\$Title"),
    (Join-Path $rawRoot "rs\$Title")
)

# Refuse to write over an earlier rip unless asked to.
$existing = @(@($ripDir) + $copies | Where-Object { Test-Path -LiteralPath $_ })
if ($existing) {
    if (-not $Force) {
        throw "output already exists (use -Force to replace): $($existing -join ', ')"
    }
    $existing | ForEach-Object { Remove-Item -LiteralPath $_ -Recurse -Force }
}

New-Item -ItemType Directory -Path $ripDir | Out-Null

Write-Host "====================================================="
Write-Host " Reading disc title table (MakeMKV disc:0)..."
$info = & $MakeMkv -r info disc:0
$info | Set-Content -LiteralPath (Join-Path $ripDir 'info.txt') -Encoding utf8

Write-Host " Ripping to $ripDir (titles of $MinLengthSeconds s or more)..."
$log = Join-Path $ripDir 'rip-log.txt'
& $MakeMkv mkv disc:0 all $ripDir "--minlength=$MinLengthSeconds" | Tee-Object -FilePath $log
if ($LASTEXITCODE -ne 0) { throw "makemkvcon exited with $LASTEXITCODE; see $log" }

$raw = @(Get-ChildItem -LiteralPath $ripDir -Filter '*.mkv' -File | Sort-Object Name)
if (-not $raw) { throw "no mkv files were ripped; see $log" }

foreach ($dest in $copies) {
    New-Item -ItemType Directory -Path $dest | Out-Null
    foreach ($file in $raw) {
        Copy-Item -LiteralPath $file.FullName -Destination (Join-Path $dest $file.Name)
    }
}

Write-Host "====================================================="
Write-Host " Ripped $($raw.Count) title(s):"
foreach ($file in $raw) { Write-Host " - $($file.Name)  ($([math]::Round($file.Length / 1MB, 1)) MB)" }
Write-Host ""
Write-Host " Raw (kept as MakeMKV wrote it): $ripDir"
foreach ($dest in $copies) { Write-Host " Copy: $dest" }
Write-Host "====================================================="
