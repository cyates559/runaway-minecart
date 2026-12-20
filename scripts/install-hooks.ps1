# Install the pre-commit hook that runs scripts\check.ps1 (RETRO "impl-r9" item 1). Git ships
# only *.sample hooks, so a fresh clone (or a new worktree's shared .git) needs this once:
#   .\scripts\install-hooks.ps1
# The hook is a sh script (Git runs hooks through its own sh on Windows too); it prefers
# pwsh, then powershell.exe, and on a machine with neither (Cronus) runs the three cargo
# commands itself. Hooks live in the common .git, so every worktree of the clone gets it.
# The hook runs the gate with -Quiet (RETRO "impl-w2" item 1): cargo's output goes to
# target\check-last.log, a failure shows its first error. Re-run this script after changing the body.
$root = Split-Path -Parent $PSScriptRoot
$hooksDir = (git -C $root rev-parse --git-path hooks).Trim()
if (-not [System.IO.Path]::IsPathRooted($hooksDir)) { $hooksDir = Join-Path $root $hooksDir }
New-Item -ItemType Directory -Force -Path $hooksDir | Out-Null
$hook = Join-Path $hooksDir "pre-commit"
$body = @'
#!/bin/sh
# Installed by scripts/install-hooks.ps1: the local CI gate before every commit.
# Skip once with `git commit --no-verify`.
root=$(git rev-parse --show-toplevel)
# -Quiet only where this checkout's check.ps1 knows it (a worktree on an older branch does not).
q=; grep -q 'switch\]\$Quiet' "$root/scripts/check.ps1" 2>/dev/null && q=-Quiet
if command -v pwsh >/dev/null 2>&1; then
  exec pwsh -NoProfile -File "$root/scripts/check.ps1" -Staged $q
elif command -v powershell.exe >/dev/null 2>&1; then
  exec powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$root/scripts/check.ps1" -Staged $q
else
  cd "$root" || exit 1
  if ! git diff --cached --name-only --diff-filter=ACMR | grep -Eq '\.rs$|(^|/)Cargo\.(toml|lock)$|rust-toolchain|/golden/'; then
    echo "check: no Rust, manifest or golden change staged; cargo steps skipped"; exit 0
  fi
  # rustfmt follows `mod` declarations, so list the unformatted files and fail on the staged ones.
  bad=$(cargo fmt --all -- --check -l 2>/dev/null | sed "s#^$root/##")
  staged=$(git diff --cached --name-only --diff-filter=ACMR | grep -E '\.rs$')
  for f in $staged; do
    if echo "$bad" | grep -qxF "$f"; then echo "unformatted staged file: $f (run rustfmt --edition 2021 $f)"; exit 1; fi
  done
  cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
fi
'@
# LF line endings: sh on Windows chokes on CRLF.
[System.IO.File]::WriteAllText($hook, $body.Replace("`r`n", "`n"), (New-Object System.Text.UTF8Encoding($false)))
Write-Host "installed $hook"
