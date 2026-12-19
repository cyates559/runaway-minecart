# Put a "Runaway Minecart (dev)" shortcut in the Start Menu (user, 2026-12-18; it was on the
# desktop until then) that launches the game through
# scripts\play.ps1 (RETRO "impl-r9" item 3; the user, 2026-12-17: a desktop shortcut, no
# arguments). The shortcut runs a COPY of target\debug\minecart.exe, so a pane's `cargo build`
# never finds the exe locked by the running game; `cargo run` and a direct launch of the
# build exe do lock it. Run once per machine:   .\scripts\install-shortcut.ps1
# The game remembers fullscreen and the roll mode, so the shortcut passes no flags; for a seed
# or dev flags use the terminal: .\scripts\play.ps1 --seed 18
# -Root names the checkout the shortcut launches (default: the one this script is in; a pane
# in a worktree passes the user's checkout, -Root X:\Games\minecart).
param([string]$Root = (Split-Path -Parent $PSScriptRoot))
$root = (Resolve-Path $Root).Path
$play = Join-Path $root "scripts\play.ps1"
$exe = Join-Path $root "target\debug\minecart.exe"
$programs = [Environment]::GetFolderPath('Programs')
$lnk = Join-Path $programs "Runaway Minecart (dev).lnk"
$shell = New-Object -ComObject WScript.Shell
$s = $shell.CreateShortcut($lnk)
$s.TargetPath = Join-Path $env:SystemRoot "System32\WindowsPowerShell\v1.0\powershell.exe"
$s.Arguments = "-NoProfile -ExecutionPolicy Bypass -File `"$play`""
$s.WorkingDirectory = $root
$s.WindowStyle = 7   # minimised console; the game window is the one that matters
$s.Description = "Runaway Minecart, dev build, launched as a copy so builds keep working"
if (Test-Path $exe) { $s.IconLocation = "$exe,0" }
$s.Save()
Write-Host "shortcut: $lnk -> $play (working dir $root)"
