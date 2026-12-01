# ==============================================================================
# Shared config loader and naming helpers - dot-source this from other scripts.
# It takes no parameters, so it has no comment-based help; the keys and how
# they are resolved are documented in docs/Configuration.md.
#
# Usage (in another script):
#   . (Join-Path $PSScriptRoot "Config.ps1")
#   $cfg = Get-RipConfig @{
#       VideoRoot = "I:\Video"
#       MinLengthSeconds = 3600
#   }
#   $VideoRoot = $cfg.VideoRoot
# ==============================================================================

function Get-RipConfig([hashtable]$Defaults) {
    $config = $Defaults.Clone()
    $configPath = Join-Path $PSScriptRoot "config.json"

    if (Test-Path $configPath) {
        $overrides = Get-Content $configPath -Raw | ConvertFrom-Json
        foreach ($prop in $overrides.PSObject.Properties) {
            # Keys this script doesn't declare belong to another script -
            # config.json is shared, so silently skip them.
            if (-not $Defaults.ContainsKey($prop.Name)) { continue }
            $config[$prop.Name] = $prop.Value
        }
    }

    return $config
}

# ==============================================================================
# TV series naming, shared by RipDisc.ps1 / ConvertNext.ps1 / NameEpisodes.ps1.
#
# A raw folder named "<Show>_S<season>" (e.g. "The_Crown_S01", "TheCrownS01")
# is a TV season rather than a movie. RipDisc.ps1 -Index names the files in it
# E01.mkv, E02.mkv, ... and ConvertNext.ps1 turns "The_Crown_S01\E05.mkv" into
# "The Crown - S01E05.mkv", which Plex/Jellyfin parse. A file holding several
# episodes (a DVD "Play All" title) is named for its range instead,
# "E01-E03.mkv" -> "The Crown - S01E01-E03.mkv".
#
# Get-SeriesInfo returns $null for anything that doesn't look like a season
# folder - that's how every script decides "this is a movie, behave as before".
# ==============================================================================

function Get-SeriesInfo([string]$DirName) {
    if ($DirName -notmatch '^(?<show>.+?)[_ ]?S(?<season>\d{1,2})$') { return $null }
    return [pscustomobject]@{
        Show   = ($Matches.show -replace '_', ' ').Trim()
        Season = [int]$Matches.season
    }
}

# Episode tag out of a raw file name: "E05" -> one episode, "E01-E03" (or
# "E01-03") -> one file holding episodes 1 to 3, which is what a DVD "Play All"
# title is. Tag is the canonical, zero-padded form to put in the output name;
# Plex/Jellyfin read "<Show> - S01E01-E03.mkv" as all three episodes.
#
# $null for anything else, which is also how RipDisc.ps1 spots files an
# earlier disc of the same season already renamed.
function Get-EpisodeTag([string]$BaseName) {
    if ($BaseName -notmatch '^E(?<first>\d{1,3})(-E?(?<last>\d{1,3}))?$') { return $null }

    $first = [int]$Matches.first
    $last = if ($Matches.last) { [int]$Matches.last } else { $first }
    if ($last -lt $first) { return $null }

    return [pscustomobject]@{
        First = $first
        Last  = $last
        Tag   = if ($last -gt $first) { "E{0:D2}-E{1:D2}" -f $first, $last } else { "E{0:D2}" -f $first }
    }
}

# ==============================================================================
# Reading MakeMKV's own output, used by RipDisc.ps1 and tested by
# Test-Config.ps1. These live here because RipDisc.ps1 rips a disc when it is
# dot-sourced, so nothing in it can be tested in place.
# ==============================================================================

# A title length as MakeMKV writes it, "0:20:26" or "20:26", in seconds. $null
# for anything else, so an unparseable duration is never mistaken for zero.
function ConvertTo-Seconds([string]$Duration) {
    if ($Duration -match '^(\d+):(\d{2}):(\d{2})$') { return ([int]$Matches[1] * 3600) + ([int]$Matches[2] * 60) + [int]$Matches[3] }
    if ($Duration -match '^(\d+):(\d{2})$')         { return ([int]$Matches[1] * 60) + [int]$Matches[2] }
    return $null
}

# The title index out of a raw file name MakeMKV wrote: "C1_t00.mkv" -> 0, and
# "C1_d2_t03.mkv" -> 3, because Move-RippedFiles inserts the disc counter
# before the _tNN part. $null once the file has been renamed to E<nn>.mkv,
# which is also how a file from an earlier disc is told apart.
function Get-TitleIndexFromRawName([string]$Name) {
    if ($Name -notmatch '_t(\d+)\.[^.]+$') { return $null }
    return [int]$Matches[1]
}

# Cells MakeMKV dropped, out of whatever it printed while opening or ripping a
# disc. Each warning is attributed to the "Title #N was added" line above it.
#
# This is the only direct evidence that a title was truncated: when CellTrim is
# in force the durations MakeMKV reports are the post-trim ones, so the title
# table agrees with the files and nothing else looks wrong. The robot-mode info
# scan wraps the same text in a MSG line, which is why neither pattern is
# anchored.
function Get-CellTrimWarnings([string[]]$Lines) {
    $warnings = @()
    $title = $null

    foreach ($line in $Lines) {
        if ($line -match '(?i)title\s*#(\d+)\s+was\s+added') {
            $title = [int]$Matches[1]
            continue
        }
        if ($line -match '(?i)\bcells?\s+\S+\s+(?:were|was)\s+(?:removed|skipped)\b') {
            $warnings += [pscustomobject]@{ Title = $title; Line = $line }
        }
    }

    return $warnings
}

# Whether a ripped file is as long as the title table promised. Either side
# $null means there is nothing to compare, which is not a failure.
#
# This catches a rip that stopped early. It does not catch cell trimming: the
# table is written from an info scan that trims the same way, so both numbers
# are the truncated one and they agree.
function Test-DurationMatch($ExpectedSeconds, $ActualSeconds, $ToleranceSeconds = 5) {
    if ($null -eq $ExpectedSeconds -or $null -eq $ActualSeconds) { return $true }
    return ([math]::Abs([double]$ExpectedSeconds - [double]$ActualSeconds) -le $ToleranceSeconds)
}

# Which DVD opening mode MakeMKV is set to, for the record in titles.txt. The
# default, Auto, runs CellWalk and falls back to CellTrim when a disc's
# structure protection defeats it, and CellTrim is what truncates titles - so
# "no settings.conf" is the answer worth writing down, not a missing value.
#
# The key's name is MakeMKV's own and is not documented, so every line that
# mentions DVDs is reported as it stands rather than one key being guessed at.
function Get-DvdOpeningMode([string]$SettingsPath) {
    if (-not (Test-Path -LiteralPath $SettingsPath)) { return "MakeMKV default (no settings.conf)" }

    $dvd = @(Get-Content -LiteralPath $SettingsPath | Where-Object { $_ -match '(?i)dvd' })
    if (-not $dvd) { return "MakeMKV default (settings.conf says nothing about DVDs)" }

    return (($dvd | ForEach-Object { $_.Trim() }) -join '; ')
}

# ==============================================================================
# Reading seconv's results, used by ConvertNext.ps1 and tested by
# Test-Config.ps1.
# ==============================================================================

# What one OCR pass actually produced: "ok", "failed", or "no-srt" - seconv
# reporting it found a subtitle image, then exiting 0 with nothing written.
# That third case is the one that used to pass unnoticed, so the file seconv
# was supposed to produce is as much part of the verdict as its exit code.
function Get-OcrTrackVerdict([int]$ExitCode, $SrtProduced) {
    if ($ExitCode -ne 0) { return 'failed' }
    if (-not $SrtProduced) { return 'no-srt' }
    return 'ok'
}
