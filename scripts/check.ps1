# The one local gate (RETRO "impl-r9" item 1): exactly what GitHub CI runs, with real exit codes.
#   .\scripts\check.ps1            fmt --check, clippy -D warnings, cargo test (the whole workspace)
#   .\scripts\check.ps1 -NoTest    the first two only
#   .\scripts\check.ps1 -Staged    hook mode: fmt checks only the staged .rs files (another pane's
#                                  unformatted file never blocks a commit), and the cargo steps are
#                                  skipped when no staged file is Rust, a manifest, the toolchain or
#                                  a golden file (a notes-only commit)
# Installed as the pre-commit hook by scripts\install-hooks.ps1; `git commit --no-verify` skips it.
# Run it before every push to GitHub regardless: CI goes red on the same three commands.
param([switch]$NoTest, [switch]$Staged)

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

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
Write-Host "check: all green" -ForegroundColor Green
exit 0
