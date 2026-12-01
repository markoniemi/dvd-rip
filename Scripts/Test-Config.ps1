# ==============================================================================
# Unit tests for the helpers in Config.ps1 - the pure functions the pipeline
# scripts share. No parameters, so no comment-based help of its own.
#
# RipDisc.ps1, ConvertNext.ps1 and NameEpisodes.ps1 all run work when
# dot-sourced, so a function that needs a test lives in Config.ps1 and is
# tested here. Exits 1 when anything fails, so it can gate a commit.
# ==============================================================================

$ErrorActionPreference = "Stop"

. (Join-Path $PSScriptRoot "Config.ps1")

$failures = New-Object System.Collections.Generic.List[string]
$checks   = 0

function Test-Equal($expected, $actual, $what) {
    $script:checks++
    $e = if ($null -eq $expected) { "<null>" } else { "$expected" }
    $a = if ($null -eq $actual)   { "<null>" } else { "$actual" }
    if ($e -cne $a) { $script:failures.Add("$what : expected [$e], got [$a]") | Out-Null }
}

# --- ConvertTo-Seconds ----------------------------------------------------
# MakeMKV writes a title's length as H:MM:SS, and the title table is sorted and
# compared on it.

Test-Equal 1226 (ConvertTo-Seconds "0:20:26") "ConvertTo-Seconds h:mm:ss"
Test-Equal 3661 (ConvertTo-Seconds "1:01:01") "ConvertTo-Seconds over an hour"
Test-Equal 626  (ConvertTo-Seconds "10:26")   "ConvertTo-Seconds mm:ss"
Test-Equal $null (ConvertTo-Seconds "")       "ConvertTo-Seconds empty"
Test-Equal $null (ConvertTo-Seconds "nonsense") "ConvertTo-Seconds unparseable"

# --- Get-TitleIndexFromRawName --------------------------------------------
# MakeMKV names its output "<label>_t<nn>.mkv", and Move-RippedFiles inserts a
# disc counter before the _tNN part when the name is taken. The index is how a
# ripped file is matched back to its row in the title table.

Test-Equal 0 (Get-TitleIndexFromRawName "C1_t00.mkv")    "title index, plain"
Test-Equal 3 (Get-TitleIndexFromRawName "C1_d2_t03.mkv") "title index, disc counter"
Test-Equal 12 (Get-TitleIndexFromRawName "DVDVolume_t12.mkv") "title index, two digits"
Test-Equal $null (Get-TitleIndexFromRawName "E01.mkv")   "title index, already renamed"
Test-Equal $null (Get-TitleIndexFromRawName "")          "title index, empty"

# --- Get-CellTrimWarnings -------------------------------------------------
# MakeMKV drops cells when CellTrim is in force, and says so in passing. These
# lines are the only direct evidence that a title was truncated, because the
# durations it reports are the post-trim ones and agree with the files.

$trimLog = @(
    'Title #1 was added (4 cell(s), 0:20:26)',
    'Cells 1-4 were removed from title start',
    'Cells 10-13 were removed from title end',
    'Title #2 was added (5 cell(s), 0:21:10)',
    'Cells 4-15 were removed from title end',
    'Title #3 was added (3 cell(s), 0:18:23)'
)
$warnings = @(Get-CellTrimWarnings $trimLog)

Test-Equal 3 $warnings.Count                  "cell warnings found"
Test-Equal 1 $warnings[0].Title               "first warning belongs to title #1"
Test-Equal 1 $warnings[1].Title               "second warning belongs to title #1"
Test-Equal 2 $warnings[2].Title               "third warning belongs to title #2"
Test-Equal 'Cells 1-4 were removed from title start' $warnings[0].Line "warning keeps the line"

# A clean rip must produce nothing, or the warning means nothing.
Test-Equal 0 @(Get-CellTrimWarnings @(
    'Title #1 was added (13 cell(s), 0:50:12)',
    'Saving 1 titles into directory I:\Work\X'
)).Count "clean rip has no cell warnings"

# Structure protection skips cells instead of removing them.
$skipLog = @(
    'Title #1 was added (9 cell(s), 0:42:00)',
    'Cells 49-end were skipped due to cell commands (structure protection?)'
)
Test-Equal 1 @(Get-CellTrimWarnings $skipLog).Count "skipped cells warn too"

# The info scan runs in robot mode, where the same text arrives wrapped in a
# MSG line. It has to be read there as well, because the open happens twice.
$robotLog = @(
    'MSG:3007,0,2,"Title #1 was added (4 cell(s), 0:20:26)","%1",""',
    'MSG:3025,0,1,"Cells 10-13 were removed from title end","%1",""'
)
$robot = @(Get-CellTrimWarnings $robotLog)
Test-Equal 1 $robot.Count   "robot-mode cell warning found"
Test-Equal 1 $robot[0].Title "robot-mode warning keeps the title number"

# A warning before any title line still has to be reported, title unknown.
Test-Equal $null @(Get-CellTrimWarnings @('Cells 1-2 were removed from title start'))[0].Title `
    "warning with no title context"

# --- Test-DurationMatch ---------------------------------------------------
# What the title table promised against what the file holds. Catches a rip that
# stopped early; it does NOT catch cell trimming, because the table is written
# from an info scan that trims identically.

Test-Equal $true  (Test-DurationMatch 1226 1226) "duration match, exact"
Test-Equal $true  (Test-DurationMatch 1226 1228) "duration match, within tolerance"
Test-Equal $false (Test-DurationMatch 3012 1226) "duration match, truncated file"
Test-Equal $true  (Test-DurationMatch 3012 1226 2000) "duration match, wide tolerance"
Test-Equal $true  (Test-DurationMatch $null 1226) "duration match, nothing to compare"
Test-Equal $true  (Test-DurationMatch 1226 $null) "duration match, file unreadable"

# --- Get-OcrTrackVerdict --------------------------------------------------
# seconv can report that it found a subtitle image, fail, and still exit 0.
# That is the case the OCR pass used to drop on the floor: no SRT, no message,
# no non-zero exit. Exit code alone is not the verdict.

Test-Equal 'ok'     (Get-OcrTrackVerdict 0 $true)  "OCR verdict, clean run"
Test-Equal 'no-srt' (Get-OcrTrackVerdict 0 $false) "OCR verdict, exit 0 and no SRT"
Test-Equal 'failed' (Get-OcrTrackVerdict 1 $false) "OCR verdict, seconv failed"
Test-Equal 'failed' (Get-OcrTrackVerdict 2 $true)  "OCR verdict, failed despite an SRT"

# --- Get-DvdOpeningMode ---------------------------------------------------
# Which opening mode was in force decides whether a folder's files can be
# trusted, and MakeMKV keeps it in settings.conf. With no file at all the
# default is Auto, which falls back to the CellTrim that caused this bug - so
# the absence of the file is itself the thing worth recording.

$tmp = Join-Path ([System.IO.Path]::GetTempPath()) "dvdrip-test-$([guid]::NewGuid().ToString('N'))"
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    $missing = Join-Path $tmp "absent.conf"
    Test-Equal $true ((Get-DvdOpeningMode $missing) -like "*default*") "opening mode, no settings file"

    $silent = Join-Path $tmp "silent.conf"
    Set-Content -LiteralPath $silent -Encoding utf8 -Value @('app_Key = "value"')
    Test-Equal $true ((Get-DvdOpeningMode $silent) -like "*default*") "opening mode, file says nothing about DVDs"

    # The key's real name is MakeMKV's business and is not documented, so every
    # line mentioning DVDs is reported verbatim rather than one guessed key.
    $set = Join-Path $tmp "set.conf"
    Set-Content -LiteralPath $set -Encoding utf8 -Value @('app_Key = "value"', 'dvd_OpenMode = "CellFull"')
    Test-Equal $true ((Get-DvdOpeningMode $set) -like "*CellFull*") "opening mode, reported verbatim"
    Test-Equal $false ((Get-DvdOpeningMode $set) -like "*app_Key*") "opening mode, unrelated keys left out"
} finally {
    Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue
}

# --- report ---------------------------------------------------------------
Write-Host "ran $checks check(s)"

if ($failures.Count -gt 0) {
    Write-Host ""
    foreach ($failure in $failures) { Write-Host "  FAIL  $failure" }
    Write-Host ""
    Write-Host "$($failures.Count) problem(s)"
    exit 1
}

Write-Host "all good"
exit 0
