# Stands in for makemkvcon64.exe in tests/rip.rs. It replays a recording of
# real `makemkvcon -r info disc:0` output (no drive attached) and exits 0,
# the code the real tool gave for that recording.
param([string]$Replay)
$ErrorActionPreference = 'Stop'
Get-Content -LiteralPath $Replay -Encoding UTF8
exit 0