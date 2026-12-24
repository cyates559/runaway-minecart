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
$shell = New-Object -ComObject WScript.Shell
# The dev build, and the test yard of round W1b (user, 2026-12-19): the same launch with --yard.
foreach ($item in @(@("Runaway Minecart (dev)", "", "Runaway Minecart, dev build, launched as a copy so builds keep working"),
                    @("Runaway Minecart (yard)", " --yard", "Runaway Minecart, the test yard: a fixed lap of track, a station per support"),
                    # The curves to feel of round W2 (user, 2026-12-21): the same launch with --curves.
                    @("Runaway Minecart (curves)", " --curves", "Runaway Minecart, the curves to feel: turns flat or rolled the wrong way at 20 m/s"),
                    # Round yard-1, first ride: another of the yard's laps by name (--lap).
                    @("Runaway Minecart (plunges)", " --lap plunges", "Runaway Minecart, plunges of 32, 45 and 60 degrees on the test yard"),
                    # Second ride: the lanes.
                    @("Runaway Minecart (lanes)", " --lap lanes", "Runaway Minecart, three lanes under one timber set with buffer stops in the way, on the test yard"),
                    @("Runaway Minecart (hard lanes)", " --lap lanes --station 2", "Runaway Minecart, the lanes begun at the hard stretch"),
                    # Third ride: the switches.
                    @("Runaway Minecart (switches)", " --lap switches", "Runaway Minecart, the same switch on growing banks and slopes, on the test yard"),
                    @("Runaway Minecart (crossings)", " --lap crossings", "Runaway Minecart, level crossings with a connecting curve, on the test yard"),
                    # Round yard-2: the supports that hand over; and the lap begun at the long hollow.
                    @("Runaway Minecart (supports)", " --lap transitions", "Runaway Minecart, supports that hand over to one another, on the test yard"),
                    @("Runaway Minecart (long hollow)", " --lap transitions --station 10", "Runaway Minecart, the supports lap begun at the long hollow with all of them"))) {
    $lnk = Join-Path $programs ($item[0] + ".lnk")
    $s = $shell.CreateShortcut($lnk)
    $s.TargetPath = Join-Path $env:SystemRoot "System32\WindowsPowerShell\v1.0\powershell.exe"
    $s.Arguments = "-NoProfile -ExecutionPolicy Bypass -File `"$play`"" + $item[1]
    $s.WorkingDirectory = $root
    $s.WindowStyle = 7   # minimised console; the game window is the one that matters
    $s.Description = $item[2]
    if (Test-Path $exe) { $s.IconLocation = "$exe,0" }
    $s.Save()
    Write-Host "shortcut: $lnk -> $play$($item[1]) (working dir $root)"
}
