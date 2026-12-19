# Trace a play-test note without a window (RETRO "review-r10" item 1): replay the tester's route
# to the note and print the standard probe (the piece, the halls, the ground under the rails, a
# cross-section of the rock, rock hanging in the air, whose carve opened the air).
#
#   .\scripts\replay.ps1 notes\playtest\2026-12-18_19-18-25 4
#   .\scripts\replay.ps1 <session> 2 --derail                 the automatic "Derail 2" entry
#   .\scripts\replay.ps1 <session> 4 --at 20397               another arc length of that run
#   .\scripts\replay.ps1 <session> 4 --pictures out           + eight PNG views (about 7 minutes)
#   .\scripts\replay.ps1 <session> 4 -Commit 8fb1ca5          a session older than the build line
#
# The tool is `cargo run -p minecart_gen --example replay` (crates\minecart_gen\src\replay.rs).
# A replay is only the track the tester rode if it runs the generation code they played, so
# this script runs it ON THE SESSION'S COMMIT: the one named in the first line of game.log (since
# 2026-12-19), or -Commit for an older session (pick it by the session's time; the tool's route
# check says at once whether it is right: every switch must sit where the log has it). When
# that commit's generation code differs from this checkout's, the commit is checked out into
# target\replay-src\<commit> (a detached worktree, ignored by git), the tool is copied in if the
# commit predates it, and it is built into target\replay-old. Remove them with
# `git worktree remove target\replay-src\<commit>` when done.
param(
    [Parameter(Mandatory = $true, Position = 0)][string]$Session,
    [Parameter(Mandatory = $true, Position = 1)][int]$Note,
    [string]$Commit = "",
    [Parameter(ValueFromRemainingArguments = $true)][string[]]$Rest
)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$Session = (Resolve-Path $Session).Path
if (-not $Rest) { $Rest = @() }
# A relative --pictures folder is the caller's, wherever cargo runs.
for ($i = 0; $i -lt $Rest.Count - 1; $i++) {
    if ($Rest[$i] -eq "--pictures" -and -not [System.IO.Path]::IsPathRooted($Rest[$i + 1])) {
        $Rest[$i + 1] = Join-Path (Get-Location).Path $Rest[$i + 1]
    }
}

if (-not $Commit) {
    $first = Get-Content (Join-Path $Session "game.log") -TotalCount 1
    if ($first -match 'build: .*commit ([0-9a-f]{7,40})(.*)$') {
        $Commit = $Matches[1]
        if ($Matches[2] -match 'uncommitted') {
            Write-Host "replay: the session's build had uncommitted changes on top of $Commit; the route check below says whether they changed the track" -ForegroundColor Yellow
        }
    } else {
        Write-Host "replay: game.log names no build (a session before 2026-12-19); replaying on this checkout. If the route check fails, pass -Commit <the commit played>." -ForegroundColor Yellow
    }
}

$where = $root
if ($Commit) {
    git -C $root diff --quiet $Commit HEAD -- crates/minecart_gen/src crates/minecart_gen/Cargo.toml
    if ($LASTEXITCODE -ne 0) {
        $short = (git -C $root rev-parse --short=9 $Commit)
        if (-not $short) { throw "replay: no commit $Commit in this clone (git fetch?)" }
        $where = Join-Path $root "target\replay-src\$short"
        if (-not (Test-Path (Join-Path $where "Cargo.toml"))) {
            Write-Host "replay: checking out $short into $where"
            git -C $root worktree prune
            git -C $root worktree add --detach $where $short | Out-Null
            if ($LASTEXITCODE -ne 0) { throw "replay: git worktree add failed" }
        }
        $gen = Join-Path $where "crates\minecart_gen"
        if (-not (Test-Path (Join-Path $gen "src\replay.rs"))) {
            # The commit predates the tool: copy today's in. It needs one helper in density.rs.
            Write-Host "replay: $short predates the tool; copying it in"
            Copy-Item (Join-Path $root "crates\minecart_gen\src\replay.rs") (Join-Path $gen "src\replay.rs")
            Copy-Item (Join-Path $root "crates\minecart_gen\examples\replay.rs") (Join-Path $gen "examples\replay.rs")
            $utf8 = New-Object System.Text.UTF8Encoding($false)
            $lib = Join-Path $gen "src\lib.rs"
            [System.IO.File]::WriteAllText($lib, [System.IO.File]::ReadAllText($lib).Replace("pub mod noise;", "pub mod noise;`npub mod replay;"), $utf8)
            $anchor = "    /// The nearest pill's local coordinates at ``p``"
            $new = [System.IO.File]::ReadAllText((Join-Path $root "crates\minecart_gen\src\density.rs"))
            $a = $new.IndexOf("    /// The segments whose carve holds ``p``")
            $b = $new.IndexOf($anchor)
            $density = Join-Path $gen "src\density.rs"
            $old = [System.IO.File]::ReadAllText($density)
            $k = $old.IndexOf($anchor)
            if ($a -lt 0 -or $b -lt $a -or $k -lt 0) { throw "replay: cannot place DensityField::carvers_at in $short's density.rs; add it by hand in $where" }
            [System.IO.File]::WriteAllText($density, $old.Substring(0, $k) + $new.Substring($a, $b - $a) + $old.Substring($k), $utf8)
        }
        $env:CARGO_TARGET_DIR = Join-Path $root "target\replay-old"
    }
}

Push-Location $where
try {
    cargo run -q -p minecart_gen --example replay -- $Session $Note @Rest
    $code = $LASTEXITCODE
} finally {
    Pop-Location
}
exit $code
