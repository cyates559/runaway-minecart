# Move the oldest pane rows of notes\STATUS.md to notes\STATUS-archive.md (RETRO "impl-w2" item 8b:
# the gate fails STATUS over 8,000 bytes, and the rows were moved by a throwaway script).
#
#   .\scripts\status-archive.ps1                 move the oldest rows until STATUS is under -Target bytes
#   .\scripts\status-archive.ps1 -Rows 4         move exactly the 4 oldest rows
#       [-Target 6500]    the size to get under (the gate's limit is 8,000; the margin is a few rows)
#       [-KeepNewest 8]   never move the newest rows, whatever the size
#       [-By <agent>]     who moved them, for the archive's heading (default: the herdr agent, if known)
#       [-DryRun]         say which rows would move, change nothing
#
# Row 0 (the planning pane) always stays. The rows go to the end of the archive word for word,
# under "Moved from STATUS on <date> (<agent>), as they stood:" and the table's header, the way
# impl-w2 did it by hand. Both files keep LF line endings and UTF-8 without a BOM. Commit both.
param([int]$Rows = 0, [int]$Target = 6500, [int]$KeepNewest = 8, [string]$By = "", [switch]$DryRun)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$status = Join-Path $root "notes\STATUS.md"
$archive = Join-Path $root "notes\STATUS-archive.md"
$utf8 = New-Object System.Text.UTF8Encoding($false)

$text = [System.IO.File]::ReadAllText($status, $utf8)
$lines = $text.Replace("`r`n", "`n").Split("`n")
$log = [Array]::FindIndex($lines, [Predicate[string]] { param($l) $l -match '^## Pane log' })
if ($log -lt 0) { throw "no '## Pane log' heading in notes\STATUS.md" }
$header = [Array]::FindIndex($lines, $log, [Predicate[string]] { param($l) $l.StartsWith("| #") })
if ($header -lt 0 -or -not $lines[$header + 1].StartsWith("|---")) { throw "no pane table under '## Pane log'" }
$tableHead = $lines[$header..($header + 1)]
$rowIdx = @()
for ($i = $header + 2; $i -lt $lines.Count -and $lines[$i].StartsWith("|"); $i++) { $rowIdx += $i }
# Candidates: every row but row 0 and the newest -KeepNewest, oldest first.
$cands = @($rowIdx | Where-Object { $lines[$_] -notmatch '^\|\s*0\s*\|' })
$cands = if ($cands.Count -gt $KeepNewest) { @($cands[0..($cands.Count - $KeepNewest - 1)]) } else { @() }

$bytes = $utf8.GetByteCount($text)
$move = @()
if ($Rows -gt 0) {
    if ($Rows -gt $cands.Count) { throw "only $($cands.Count) row(s) may move (row 0 and the newest $KeepNewest stay)" }
    $move = @($cands[0..($Rows - 1)])
} else {
    foreach ($i in $cands) {
        if ($bytes -lt $Target) { break }
        $move += $i
        $bytes -= $utf8.GetByteCount($lines[$i] + "`n")
    }
    if ($bytes -ge $Target) { Write-Host "status-archive: even with every movable row gone STATUS would be $bytes bytes; shorten Phase/Next step or the rows" -ForegroundColor Yellow }
}
if (-not $move) { Write-Host "status-archive: STATUS is $($utf8.GetByteCount($text)) bytes; nothing to move (target $Target)"; exit 0 }

if (-not $By) {
    $By = "status-archive.ps1"
    if ($env:HERDR_PANE_ID) {
        try {
            . "$PSScriptRoot\herdr-lib.ps1"
            $me = Get-HerdrAgents | Where-Object { $_.pane_id -eq $env:HERDR_PANE_ID } | Select-Object -First 1
            if ($me -and $me.name) { $By = $me.name }
        } catch { }
    }
}

$moved = @($move | ForEach-Object { $lines[$_] })
$keep = for ($i = 0; $i -lt $lines.Count; $i++) { if ($move -notcontains $i) { $lines[$i] } }
$newStatus = ($keep -join "`n")
Write-Host ("status-archive: moving {0} row(s), STATUS {1} -> {2} bytes:" -f $moved.Count, $utf8.GetByteCount($text), $utf8.GetByteCount($newStatus))
$moved | ForEach-Object { Write-Host ("  " + $_.Substring(0, [Math]::Min(100, $_.Length))) }
if ($DryRun) { exit 0 }

$old = [System.IO.File]::ReadAllText($archive, $utf8).Replace("`r`n", "`n").TrimEnd("`n")
$block = @("", "Moved from STATUS on $(Get-Date -Format 'yyyy-MM-dd') ($By), as they stood:", "") + $tableHead + $moved
[System.IO.File]::WriteAllText($archive, $old + "`n" + ($block -join "`n") + "`n", $utf8)
[System.IO.File]::WriteAllText($status, $newStatus, $utf8)
Write-Host "status-archive: done; commit notes\STATUS.md and notes\STATUS-archive.md together"
