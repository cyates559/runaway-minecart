# Launch the game on Gaia from a COPY of the built binary, so a pane can `cargo build` the next
# version while this one runs (Windows locks a running .exe; cargo could not replace it).
# Usage from X:\Games\minecart:   .\scripts\play.ps1 --seed 4 --gizmos
# Each launch copies target\debug\minecart.exe to target\play\minecart-<n>.exe (a new name
# while an older copy may still be running) and runs it with the arguments given; older copies
# are deleted when they are no longer locked.
param([Parameter(ValueFromRemainingArguments = $true)] $Args)
$root = Split-Path -Parent $PSScriptRoot
$src = Join-Path $root "target\debug\minecart.exe"
$dir = Join-Path $root "target\play"
New-Item -ItemType Directory -Force -Path $dir | Out-Null
Get-ChildItem $dir -Filter "minecart-*.exe" | ForEach-Object {
    try { Remove-Item $_.FullName -ErrorAction Stop } catch { }
}
$n = 0
do { $n++; $dst = Join-Path $dir ("minecart-{0}.exe" -f $n) } while (Test-Path $dst)
Copy-Item $src $dst
Write-Host "running $dst (built $((Get-Item $src).LastWriteTime)) $Args"
& $dst @Args
