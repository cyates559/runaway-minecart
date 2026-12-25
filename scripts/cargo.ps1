# cargo for a pane, one build of the game at a time on this PC (2026-12-25, 00:54: several at once
# used up the memory; one rustc of the game's crate took 6.4 GB). Put this where `cargo` stood, in
# Bash and in PowerShell alike:
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts/cargo.ps1 build -p minecart
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts/cargo.ps1 test -p minecart faults -- --nocapture
#
# (Through `powershell -File`, not as .\scripts\cargo.ps1: PowerShell keeps a bare `--` for itself.)
# It waits for the build turn (scripts\gate-lock.ps1) and for enough free memory, says so while it
# waits, limits cargo's jobs, and exits with cargo's own exit code. `run`, `test` and `bench` are
# compiled in the turn and run after it, so a long test or a game keeps nobody waiting.
# Not needed for `-p minecart_gen` and `-p minecart_sim`: those are small, use cargo itself.
# Waiting can take minutes: run it in the background.
. "$PSScriptRoot\gate-lock.ps1"
$all = @($args | ForEach-Object { "$_" })
if ($all.Count -eq 0) { Write-Host "cargo.ps1: give the cargo command, for example: build -p minecart" -ForegroundColor Red; exit 2 }
$sub = $all[0]
try {
    Enter-Build "cargo $($all -join ' ')"
    if (@("run", "r", "test", "t", "bench") -contains $sub) {
        # The same build, nothing run. What stands after `--` is for the program.
        $dash = [array]::IndexOf($all, "--")
        $own = @(if ($dash -ge 0) { $all[0..($dash - 1)] } else { $all })
        if ($sub -eq "run" -or $sub -eq "r") { $own[0] = "build" } elseif ($own -notcontains "--no-run") { $own += "--no-run" }
        & cargo @own
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        Exit-Gate "build"
    }
    & cargo @all
    exit $LASTEXITCODE
} finally { Exit-Gate }
