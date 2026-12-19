# The one local gate (RETRO "impl-r9" item 1): exactly what GitHub CI runs, with real exit codes.
#   .\scripts\check.ps1            fmt --check, clippy -D warnings, cargo test (the whole workspace)
#   .\scripts\check.ps1 -NoTest    the first two only
#   .\scripts\check.ps1 -Staged    hook mode: fmt checks only the staged .rs files (another pane's
#                                  unformatted file never blocks a commit), and the cargo steps are
#                                  skipped when no staged file is Rust, a manifest, the toolchain or
#                                  a golden file (a notes-only commit)
#   .\scripts\check.ps1 -Force     run everything even if this tree already passed
# It remembers the tree it last passed on (RETRO "review-r10" item 5: the tests ran twice per
# commit, once by hand and once in the hook): after a green run it writes a key into
# target\check-passed.txt, a hash of the git tree of the files as they are on disk (tracked,
# modified and untracked, ignored files left out) plus `rustc -vV` and RUSTFLAGS. A later run
# whose tree has the same key skips the cargo steps. In hook mode the tree asked about is the
# staged one (`git write-tree`), so the hook skips only when what is being committed is exactly
# what was tested; any changed, added or removed file gives another tree and runs everything.
# Every run, the hook's too, first checks that notes\STATUS.md is within its length limit.
# Installed as the pre-commit hook by scripts\install-hooks.ps1; `git commit --no-verify` skips it.
# Run it before every push to GitHub regardless: CI goes red on the same three commands.
param([switch]$NoTest, [switch]$Staged, [switch]$Force)

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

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
        Write-Host "check: keep one short row per pane and put the story in the round file; move old rows to notes\STATUS-archive.md" -ForegroundColor Yellow
        exit 1
    }
}

$stagedRs = @()
if ($Staged) {
    $files = @(git diff --cached --name-only --diff-filter=ACMR)
    $stagedRs = @($files | Where-Object { $_ -match '\.rs$' })
    $rust = $files | Where-Object {
        $_ -match '\.rs$' -or $_ -match '(^|/)Cargo\.(toml|lock)$' -or $_ -match 'rust-toolchain' -or $_ -match '/golden/'
    }
    if (-not $rust) {
        Write-Host "check: no Rust, manifest or golden change staged; cargo steps skipped"
        exit 0
    }
}

# --- the remembered pass -------------------------------------------------------------------
$targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root "target" }
$stampFile = Join-Path $targetDir "check-passed.txt"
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

# What a pass covered: "full" (fmt of every file, clippy, tests), "staged" (the hook: fmt of the
# staged files, clippy, tests), "notest" (fmt, clippy). A full pass answers every later question.
$kind = if ($Staged) { "staged" } elseif ($NoTest) { "notest" } else { "full" }
$diskKey = Get-Key (Get-DiskTree)
$askKey = if ($Staged) { Get-Key (git write-tree 2>$null) } else { $diskKey }
if ($askKey -and -not $Force -and (Test-Path $stampFile)) {
    $hit = Get-Content $stampFile | Where-Object {
        $f = $_ -split ' '
        $f[0] -eq $askKey -and ($f[1] -eq "full" -or $f[1] -eq $kind)
    } | Select-Object -Last 1
    if ($hit) {
        $f = $hit -split ' '
        Write-Host "check: this tree already passed ($($f[1]) run, $($f[2]) $($f[3])); cargo steps skipped (-Force runs them)" -ForegroundColor Green
        exit 0
    }
}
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

function Invoke-Step($name, [scriptblock]$cmd) {
    Write-Host "check: $name" -ForegroundColor Cyan
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    & $cmd
    $code = $LASTEXITCODE
    if ($code -ne 0) {
        Write-Host ("check: {0} FAILED (exit {1}) after {2:n0} s" -f $name, $code, $sw.Elapsed.TotalSeconds) -ForegroundColor Red
        Write-Host "check: fix it, or skip the hook once with: git commit --no-verify" -ForegroundColor Yellow
        exit $code
    }
    Write-Host ("check: {0} ok ({1:n0} s)" -f $name, $sw.Elapsed.TotalSeconds) -ForegroundColor Green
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
Invoke-Step "cargo clippy -D warnings" { cargo clippy --workspace --all-targets -- -D warnings }
if (-not $NoTest) {
    Invoke-Step "cargo test" { cargo test --workspace }
}
Save-Pass
Write-Host "check: all green" -ForegroundColor Green
exit 0
