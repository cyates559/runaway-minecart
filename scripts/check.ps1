# The one local gate (RETRO "impl-r9" item 1): exactly what GitHub CI runs, with real exit codes.
#   .\scripts\check.ps1            fmt --check, clippy -D warnings, every test (scripts\run-tests.ps1)
#   .\scripts\check.ps1 -NoTest    the first two only
#   .\scripts\check.ps1 -Staged    hook mode: fmt checks only the staged .rs files (another pane's
#                                  unformatted file never blocks a commit), and the cargo steps are
#                                  skipped when no staged file is Rust, a manifest, the toolchain or
#                                  a golden file (a notes-only commit). In a pane's worktree, on its
#                                  own branch, the hook leaves the tests out (RETRO "impl-mine-1-b"
#                                  item 3): push.ps1 -Land runs them all before anything reaches main
#   .\scripts\check.ps1 -Since <ref>   push mode (scripts\push.ps1): the cargo steps are skipped when no
#                                  Rust, manifest, toolchain or golden file differs from <ref>
#                                  (what the remote already has), files not yet committed included
#   .\scripts\check.ps1 -Force     run everything even if this tree already passed
#   .\scripts\check.ps1 -Quiet     for a pane (RETRO "impl-w2" item 1): only the `check:` lines, and on
#                                  a failure the first error or failing test; cargo's whole output
#                                  goes to target\check-last.log. The exit code is the real one, so
#                                  never pipe this script through grep or tail to shorten it.
# It remembers the tree it last passed on (RETRO "review-r10" item 5: the tests ran twice per
# commit, once by hand and once in the hook): after a green run it writes a key into
# target\check-passed.txt, a hash of the git tree of the files as they are on disk (tracked,
# modified and untracked, ignored files left out) plus `rustc -vV` and RUSTFLAGS. A later run
# whose tree has the same key skips the cargo steps. In hook mode the tree asked about is the
# staged one (`git write-tree`), so the hook skips only when what is being committed is exactly
# what was tested; any changed, added or removed file gives another tree and runs everything.
# **One full run at a time on this PC** (scripts\gate-lock.ps1): a run with the tests waits for its
# turn, says who has it, and gives it back when it ends, killed or not. Every run, the hook's too,
# compiles in the build turn: one build of the game at a time, once enough memory is free.
#   -Locked and -Ask are for push.ps1: the caller has the turn; only say whether cargo would run
#   (exit code 10) or not (0).
# Every run, the hook's too, first checks that notes\STATUS.md is within its length limit.
# Installed as the pre-commit hook by scripts\install-hooks.ps1; `git commit --no-verify` skips it.
# Run it before every push to GitHub regardless: CI goes red on the same three commands.
param([switch]$NoTest, [switch]$Staged, [switch]$Force, [switch]$Quiet, [string]$Since = "", [switch]$Locked, [switch]$Ask)

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# One agent per checkout (RETRO "impl-r10-5" item 1: two panes shared X:\Games\minecart, one
# committed with `git add -A` six times and the last time found three of the other's Rust files
# in its tree). In hook mode, ask herdr which agents sit in this checkout; with more than one,
# the commit goes through only if its files were named by path (`git commit -m ... -- <paths>`),
# which git shows the hook as a temporary index file (next-index-<pid>.lock; a plain commit has
# .git/index, `commit -a` has index.lock). A merge, rebase or cherry-pick being finished cannot
# name paths and passes. Where herdr cannot be asked (a contributor's clone, CI, a pane over
# plain SSH) there is nothing to count and the commit passes.
function Test-SharedCheckout {
    . "$PSScriptRoot\herdr-lib.ps1"
    $agents = Get-HerdrAgents
    if ($null -eq $agents) { return }
    $here = $root.TrimEnd('\', '/').Replace('/', '\')
    $inHere = @($agents | Where-Object {
        $c = "$($_.cwd)".TrimEnd('\', '/').Replace('/', '\')
        $c -and ($c -ieq $here -or $c.StartsWith("$here\", [System.StringComparison]::OrdinalIgnoreCase))
    })
    if ($inHere.Count -lt 2) { return }
    $names = ($inHere | ForEach-Object { if ($_.name) { $_.name } else { "pane $($_.pane_id)" } }) -join ", "
    $gitDir = (git rev-parse --absolute-git-dir).Trim()
    foreach ($mark in "MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD", "rebase-merge", "rebase-apply") {
        if (Test-Path (Join-Path $gitDir $mark)) { return }
    }
    if ("$($env:GIT_INDEX_FILE)" -match 'next-index-\d+\.lock$') {
        Write-Host "check: $($inHere.Count) agents share this checkout ($names); files named by path, going on"
        return
    }
    Write-Host "check: REFUSED: $($inHere.Count) agents share this checkout ($names), so a commit of 'everything staged' may take another pane's files." -ForegroundColor Red
    Write-Host "check: name your files:   git commit -m `"...`" -- <path> <path>   (a new file: git add <path> first, then the same commit)" -ForegroundColor Yellow
    Write-Host "check: or work in your own worktree: notes\PROCESS-gaia.md, 'One checkout per pane'" -ForegroundColor Yellow
    exit 1
}
if ($Staged) { Test-SharedCheckout }

# notes\STATUS.md stays light (RETRO "review-r10" item 4: it had grown to 32 KB in 38 lines, read
# first by every pane). One short row per pane with a pointer to its round file; when the file
# nears the limit, move the oldest rows to notes\STATUS-archive.md.
$statusMaxBytes = 8000
$statusMaxLine = 500
$status = Join-Path $root "notes\STATUS.md"
if (Test-Path $status) {
    $bytes = (Get-Item $status).Length
    $long = @(Get-Content $status -Encoding UTF8 | Where-Object { $_.Length -gt $statusMaxLine })
    if ($bytes -gt $statusMaxBytes -or $long.Count -gt 0) {
        Write-Host "check: notes\STATUS.md is too long: $bytes bytes (limit $statusMaxBytes), $($long.Count) line(s) over $statusMaxLine characters" -ForegroundColor Red
        $long | ForEach-Object { Write-Host ("  " + $_.Substring(0, 90) + "...") }
        Write-Host "check: keep one short row per pane and put the story in the round file; .\scripts\status-archive.ps1 moves the oldest rows to notes\STATUS-archive.md" -ForegroundColor Yellow
        exit 1
    }
}

$stagedRs = @()
if ($Staged) {
    $files = @(git diff --cached --name-only --diff-filter=ACMR)
    $stagedRs = @($files | Where-Object { $_ -match '\.rs$' })
    $rust = $files | Where-Object {
        $_ -match '\.rs$' -or $_ -match '(^|/)Cargo\.(toml|lock)$' -or $_ -match 'rust-toolchain' -or $_ -match '(^|/)clippy\.toml$' -or $_ -match '/golden/'
    }
    if (-not $rust) {
        Write-Host "check: no Rust, manifest or golden change staged; cargo steps skipped"
        exit 0
    }
}

if ($Since -and -not $Force) {
    $changed = @(git diff --name-only $Since) + @(git ls-files --others --exclude-standard)
    if ($LASTEXITCODE -ne 0) { Write-Host "check: cannot compare with $Since" -ForegroundColor Red; exit 1 }
    $rust = $changed | Where-Object {
        $_ -match '\.rs$' -or $_ -match '(^|/)Cargo\.(toml|lock)$' -or $_ -match 'rust-toolchain' -or $_ -match '(^|/)clippy\.toml$' -or $_ -match '/golden/'
    }
    if (-not $rust) {
        Write-Host "check: no Rust, manifest or golden file differs from $Since; cargo steps skipped"
        exit 0
    }
}

# --- the remembered pass -------------------------------------------------------------------
$targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root "target" }
$stampFile = Join-Path $targetDir "check-passed.txt"
$logFile = Join-Path $targetDir "check-last.log"
if ($Quiet -and (Test-Path $logFile)) { Remove-Item $logFile -Force }
$toolchain = ((rustc -vV 2>$null) -join "|") + "|" + $env:RUSTFLAGS

function Get-Key([string]$tree) {
    if (-not $tree -or $tree -notmatch '^[0-9a-f]{40,64}$') { return $null }
    $sha = [System.Security.Cryptography.SHA256]::Create()
    $bytes = [System.Text.Encoding]::UTF8.GetBytes("$tree|$toolchain")
    return (($sha.ComputeHash($bytes) | ForEach-Object { $_.ToString("x2") }) -join "").Substring(0, 32)
}

function Get-DiskTree {
    # The tree of the files as they are on disk: a throwaway copy of the index with everything
    # added (`git add -A` honours .gitignore, so target\ stays out), then write-tree. The real
    # index is never touched.
    $index = git rev-parse --git-path index
    if (-not (Test-Path $targetDir)) { New-Item -ItemType Directory -Force $targetDir | Out-Null }
    $tmp = Join-Path $targetDir "check-index"
    if (Test-Path $index) { Copy-Item $index $tmp -Force } elseif (Test-Path $tmp) { Remove-Item $tmp -Force }
    $old = $env:GIT_INDEX_FILE
    $env:GIT_INDEX_FILE = $tmp
    try {
        git add -A 2>$null | Out-Null
        $tree = if ($LASTEXITCODE -eq 0) { git write-tree 2>$null } else { $null }
    } finally {
        $env:GIT_INDEX_FILE = $old
        Remove-Item $tmp -Force -ErrorAction SilentlyContinue
    }
    return $tree
}

function Test-OwnBranch {
    # A linked worktree on a branch other than main: its commits reach main only through
    # push.ps1 -Land. In a rebase HEAD is on no branch and git keeps the branch's name in a file.
    # Anything unclear counts as main, so the tests run.
    $dirs = @(git rev-parse --path-format=absolute --git-dir --git-common-dir 2>$null)
    if ($LASTEXITCODE -ne 0 -or $dirs.Count -ne 2 -or $dirs[0] -eq $dirs[1]) { return $false }
    $ref = "$(git symbolic-ref -q HEAD 2>$null)".Trim()
    if (-not $ref) {
        foreach ($d in "rebase-merge", "rebase-apply") {
            $name = Join-Path $dirs[0] "$d\head-name"
            if (Test-Path $name) { $ref = "$(Get-Content $name -TotalCount 1)".Trim() }
        }
    }
    return ($ref -like "refs/heads/*" -and $ref -ne "refs/heads/main")
}

# What a pass covered: "full" (fmt of every file, clippy, tests), "staged" (the hook on main: fmt
# of the staged files, clippy, tests), "notest" (fmt, clippy), "quick" (the hook on a worktree's
# own branch: fmt of the staged files, clippy). A pass answers a later question only if it ran at
# least as much: "quick" and "notest" never stand in for a run with the tests.
$quick = $Staged -and (Test-OwnBranch)
if ($quick) { $NoTest = $true }
$kind = if ($quick) { "quick" } elseif ($Staged) { "staged" } elseif ($NoTest) { "notest" } else { "full" }
$answers = @("full", $kind)
if ($quick) { $answers += "staged", "notest" }
$diskKey = Get-Key (Get-DiskTree)
$askKey = if ($Staged) { Get-Key (git write-tree 2>$null) } else { $diskKey }
if ($askKey -and -not $Force -and (Test-Path $stampFile)) {
    $hit = Get-Content $stampFile | Where-Object {
        $f = $_ -split ' '
        $f[0] -eq $askKey -and $answers -contains $f[1]
    } | Select-Object -Last 1
    if ($hit) {
        $f = $hit -split ' '
        Write-Host "check: this tree already passed ($($f[1]) run, $($f[2]) $($f[3])); cargo steps skipped (-Force runs them)" -ForegroundColor Green
        exit 0
    }
}
# The hook's pass is a full one but for the formatting of the files that were not staged: a full
# run on the same tree has only that left to ask (2 s, where the tests take three minutes).
$fmtOnly = $askKey -and -not $Force -and $kind -eq "full" -and (Test-Path $stampFile) -and
    @(Get-Content $stampFile | Where-Object { $f = $_ -split ' '; $f[0] -eq $askKey -and $f[1] -eq "staged" }).Count -gt 0
if ($Ask) { exit $(if ($fmtOnly) { 0 } else { 10 }) }
if ($Staged -and $askKey -ne $diskKey) {
    Write-Host "check: files on disk differ from the staged tree (unstaged or untracked files); cargo tests what is on disk" -ForegroundColor Yellow
}

function Save-Pass {
    # Only the tree that cargo really read (the files on disk) is recorded, and only if it is
    # still the same tree now: a file edited while the tests ran leaves nothing behind.
    if (-not $diskKey -or (Get-Key (Get-DiskTree)) -ne $diskKey) { return }
    $line = "$diskKey $kind $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')"
    $keep = @()
    if (Test-Path $stampFile) { $keep = @(Get-Content $stampFile | Select-Object -Last 39) }
    Set-Content -Path $stampFile -Value ($keep + $line) -Encoding ascii
}

function Show-FirstFailure([string[]]$lines) {
    # The first error, warning-as-error, fmt diff or failing test, and the test summary.
    $start = -1
    for ($i = 0; $i -lt $lines.Count; $i++) {
        if ($lines[$i] -match '^(error|warning)(\[\w+\])?:|^Diff in |panicked at|^---- .+ stdout ----|^unformatted staged') { $start = $i; break }
    }
    if ($start -lt 0) { $start = [Math]::Max(0, $lines.Count - 30) }
    $end = [Math]::Min($lines.Count, $start + 40) - 1
    $lines[$start..$end] | ForEach-Object { Write-Host "  $_" }
    if ($end + 1 -lt $lines.Count) {
        $lines[($end + 1)..($lines.Count - 1)] | Where-Object { $_ -match '^test result: FAILED|^error: test failed|^    \S+::\S+\s*$' } |
            Select-Object -First 12 | ForEach-Object { Write-Host "  $_" }
    }
}

function Invoke-Step($name, [scriptblock]$cmd) {
    Write-Host "check: $name" -ForegroundColor Cyan
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    if ($Quiet) {
        # Everything (cargo's progress on stderr, Write-Host) goes to the log; the exit code is
        # cargo's own, read before anything else runs.
        if (-not (Test-Path $targetDir)) { New-Item -ItemType Directory -Force $targetDir | Out-Null }
        $out = @(& $cmd *>&1 | ForEach-Object { "$_" })
        $code = $LASTEXITCODE
        Add-Content -Path $logFile -Value (@("=== $name") + $out) -Encoding UTF8
        if ($code -ne 0) { Show-FirstFailure $out; Write-Host "check: the whole output is in $logFile" -ForegroundColor Yellow }
    } else {
        & $cmd
        $code = $LASTEXITCODE
    }
    if ($code -ne 0) {
        Write-Host ("check: {0} FAILED (exit {1}) after {2:n0} s" -f $name, $code, $sw.Elapsed.TotalSeconds) -ForegroundColor Red
        Write-Host "check: fix it, or skip the hook once with: git commit --no-verify" -ForegroundColor Yellow
        exit $code
    }
    Write-Host ("check: {0} ok ({1:n0} s)" -f $name, $sw.Elapsed.TotalSeconds) -ForegroundColor Green
}

$takesTurn = -not $NoTest -and -not $fmtOnly -and -not $Locked
. "$PSScriptRoot\gate-lock.ps1"
try {
if ($takesTurn) {
    if ((Enter-Gate "check.ps1 $kind") -and $Since) {
        # Whoever had the turn has probably landed: what would be tested now could not be pushed.
        git merge-base --is-ancestor main HEAD 2>$null
        if ($LASTEXITCODE -ne 0) {
            Write-Host "check: main moved while this run waited for its turn; nothing was tested. Run the push again (it goes on top of main first)" -ForegroundColor Yellow
            exit 1
        }
    }
}
if ($Staged) {
    # rustfmt follows `mod` declarations, so it cannot be pointed at the staged files alone:
    # list every unformatted file in the workspace and fail only on the staged ones.
    Invoke-Step "cargo fmt --check (staged files)" {
        $unformatted = @(cargo fmt --all -- --check -l 2>$null | ForEach-Object {
            $f = $_ -replace '^\\\\\?\\', ''
            if ($f.StartsWith($root, [System.StringComparison]::OrdinalIgnoreCase)) { $f = $f.Substring($root.Length) }
            $f.TrimStart('\', '/') -replace '\\', '/'
        })
        $bad = @($stagedRs | Where-Object { $unformatted -contains $_ })
        if ($bad) {
            Write-Host "unformatted staged files (run: rustfmt --edition 2021 $($bad -join ' ')):" -ForegroundColor Red
            $bad | ForEach-Object { Write-Host "  $_" }
            $global:LASTEXITCODE = 1
        } else {
            $global:LASTEXITCODE = 0
        }
    }
} else {
    Invoke-Step "cargo fmt --check" { cargo fmt --all -- --check }
}
if ($fmtOnly) {
    Save-Pass
    Write-Host "check: this tree already passed clippy and the tests in the commit hook; cargo steps skipped (-Force runs them)" -ForegroundColor Green
    exit 0
}
Enter-Build "check.ps1 $kind" -Landing:$Locked
Invoke-Step "cargo clippy -D warnings" { cargo clippy --workspace --all-targets -- -D warnings }
if (-not $NoTest) {
    Invoke-Step "cargo test --no-run (compiling)" { cargo test --workspace --no-run }
    Exit-Gate "build"
    # The same tests as `cargo test --workspace`, side by side (scripts\run-tests.ps1 says how).
    Invoke-Step "every test" { & "$PSScriptRoot\run-tests.ps1" -Compiled }
}
Save-Pass
if ($quick) { Write-Host "check: fmt and clippy green; the tests run at the landing (scripts\push.ps1 -Land)" -ForegroundColor Green }
else { Write-Host "check: all green" -ForegroundColor Green }
exit 0
} finally { Exit-Gate }
