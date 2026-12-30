# Regenerates the small test media in this folder. Low quality on purpose:
# the files must stay under the size limits checked by tests/media.rs.
#
# Needs ffmpeg, mkvmerge (MKVToolNix) and seconv (Subtitle Edit). Each is found
# on PATH first, then at the default install path. Run from any folder:
#   powershell -ExecutionPolicy Bypass -File tests\media\make-media.ps1

$ErrorActionPreference = 'Stop'
$out = $PSScriptRoot
$work = Join-Path $env:TEMP 'dvdrip-media'
$utf8 = New-Object System.Text.UTF8Encoding($false)

function Find-Tool([string]$Name, [string]$DefaultPath) {
    $cmd = Get-Command $Name -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    if ($DefaultPath -and (Test-Path $DefaultPath)) { return $DefaultPath }
    throw "$Name not found on PATH or at the default path"
}

function Invoke-Checked([string]$Tool, [string[]]$Arguments) {
    & $Tool @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Tool failed with exit $LASTEXITCODE" }
}

$ffmpeg = Find-Tool 'ffmpeg.exe' $null
$mkvmerge = Find-Tool 'mkvmerge.exe' 'C:\Program Files\MKVToolNix\mkvmerge.exe'
$seconv = Find-Tool 'seconv.exe' 'C:\Program Files\Subtitle Edit\seconv.exe'

# Start from an empty folder, so a failed earlier run cannot leave old files in use.
Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $work | Out-Null

# 1. Video only: 60 s test pattern, 160x120, 5 fps, lowest mpeg4 quality.
Invoke-Checked $ffmpeg @('-hide_banner', '-loglevel', 'error', '-y',
    '-f', 'lavfi', '-i', 'testsrc=size=160x120:rate=5',
    '-t', '60', '-an', '-c:v', 'mpeg4', '-q:v', '31', "$work\video.mkv")

# 2. Two audio tracks, mono Opus at 8 kbit/s: fin and eng, different tones.
Invoke-Checked $ffmpeg @('-hide_banner', '-loglevel', 'error', '-y',
    '-f', 'lavfi', '-i', 'sine=frequency=440:sample_rate=22050',
    '-t', '60', '-c:a', 'libopus', '-b:a', '8k', '-ac', '1', "$work\fin.opus")
Invoke-Checked $ffmpeg @('-hide_banner', '-loglevel', 'error', '-y',
    '-f', 'lavfi', '-i', 'sine=frequency=660:sample_rate=22050',
    '-t', '60', '-c:a', 'libopus', '-b:a', '8k', '-ac', '1', "$work\eng.opus")

# 3. Subtitles: a short SRT, converted to a VobSub pair (.idx + .sub).
$srt = @'
1
00:00:02,000 --> 00:00:06,000
Hello from the test.

2
00:00:10,000 --> 00:00:14,000
Second line of subtitles.
'@
[IO.File]::WriteAllText("$work\subs.srt", $srt, $utf8)
Invoke-Checked $seconv @("$work\subs.srt", 'VobSub', '--output-folder', $work)

# 4. Four chapters, one every 15 s.
$chapters = "CHAPTER01=00:00:00.000`nCHAPTER01NAME=Opening`n" +
    "CHAPTER02=00:00:15.000`nCHAPTER02NAME=Middle`n" +
    "CHAPTER03=00:00:30.000`nCHAPTER03NAME=Later`n" +
    "CHAPTER04=00:00:45.000`nCHAPTER04NAME=End`n"
[IO.File]::WriteAllText("$work\chapters.txt", $chapters, $utf8)

# 5. Mux the episode: video, two audio, SRT and VobSub tracks, chapters.
Invoke-Checked $mkvmerge @('-o', "$out\test-show-s01e01.mkv",
    '--chapters', "$work\chapters.txt",
    "$work\video.mkv",
    '--language', '0:fin', "$work\fin.opus",
    '--language', '0:eng', "$work\eng.opus",
    '--language', '0:fin', "$work\subs.srt",
    '--language', '0:fin', "$work\subs.idx")

# 6. The VobSub pair on its own, for the OCR test. Same base name for both files.
Copy-Item "$work\subs.idx" "$out\test-subs.idx" -Force
Copy-Item "$work\subs.sub" "$out\test-subs.sub" -Force
# Forced-only variant: same cues, index flag ON. seconv ignores the flag, so this pins the forced-only case to a success.
$idx = Get-Content "$work\subs.idx" -Raw
if ($idx -notmatch 'forced subs: OFF') { throw 'subs.idx has no "forced subs: OFF" line to flip' }
$idx -replace 'forced subs: OFF', 'forced subs: ON' | Set-Content "$out\test-forced.idx" -Encoding ascii -NoNewline
Copy-Item "$work\subs.sub" "$out\test-forced.sub" -Force

# 7. A season folder for `name-episodes`: two 64x48 episodes with chapter marks, a
# Play All that joins them, and a byte copy of episode one. Seconds long, so the
# whole folder stays a few tens of kilobytes. Chapter starts are written out in full.
function Write-Chapters([string]$Path, [double[]]$Starts) {
    $lines = for ($i = 0; $i -lt $Starts.Count; $i++) {
        $n = '{0:d2}' -f ($i + 1)
        $time = [TimeSpan]::FromSeconds($Starts[$i]).ToString('hh\:mm\:ss\.fff')
        "CHAPTER$n=$time`nCHAPTER${n}NAME=Chapter $n"
    }
    [IO.File]::WriteAllText($Path, ($lines -join "`n") + "`n", $utf8)
}

$season = Join-Path $out 'Test_Show_S01'
Remove-Item -Recurse -Force $season -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $season | Out-Null

Invoke-Checked $ffmpeg @('-hide_banner', '-loglevel', 'error', '-y',
    '-f', 'lavfi', '-i', 'testsrc=size=64x48:rate=2', '-t', '40',
    '-c:v', 'mpeg4', '-q:v', '31', '-f', 'matroska', "$work\ep1.mkv")
Invoke-Checked $ffmpeg @('-hide_banner', '-loglevel', 'error', '-y',
    '-f', 'lavfi', '-i', 'testsrc2=size=64x48:rate=2', '-t', '44',
    '-c:v', 'mpeg4', '-q:v', '31', '-f', 'matroska', "$work\ep2.mkv")

Write-Chapters "$work\ch1.txt" @(0, 10, 20, 30)
Write-Chapters "$work\ch2.txt" @(0, 11, 22, 33)
Write-Chapters "$work\chall.txt" @(0, 10, 20, 30, 40, 51, 62, 73)

Invoke-Checked $mkvmerge @('-o', "$season\Test_Show_S01_t01.mkv", '--chapters', "$work\ch1.txt", "$work\ep1.mkv")
Invoke-Checked $mkvmerge @('-o', "$season\Test_Show_S01_t02.mkv", '--chapters', "$work\ch2.txt", "$work\ep2.mkv")
# Play All: episode one, then episode two, appended by mkvmerge.
Invoke-Checked $mkvmerge @('-o', "$season\Test_Show_S01_t03.mkv", '--chapters', "$work\chall.txt",
    "$work\ep1.mkv", '+', "$work\ep2.mkv")
Copy-Item "$season\Test_Show_S01_t01.mkv" "$season\Test_Show_S01_t04.mkv" -Force

Remove-Item -Recurse -Force $work
Get-ChildItem $out -File | Where-Object { $_.Extension -ne '.ps1' } |
    ForEach-Object { '{0,8} {1}' -f $_.Length, $_.Name }
