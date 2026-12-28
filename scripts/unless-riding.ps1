# Runs one command only while the user's game does not run. If the game starts, what was started
# here is stopped at once, with everything under it, and begun again when the game has gone.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\unless-riding.ps1 `
#       -Command "cargo test -p minecart_sim" -Log <file> [-NotBefore 17:14]
#
# -Path is the folder of the game the user rides; the command's whole output goes to -Log, and the
# exit code is the command's own.
param(
    [Parameter(Mandatory)][string]$Command,
    [Parameter(Mandatory)][string]$Log,
    [string]$Path = 'X:\Games\minecart-endless-2\target\ride\*',
    [string]$NotBefore = ''
)
$here = Split-Path -Parent $PSScriptRoot
function Test-Riding {
    # (A game whose path cannot be read counts as the user's.)
    $all = @(Get-Process -Name 'minecart*' -ErrorAction SilentlyContinue)
    @($all | Where-Object { -not $_.Path -or $_.Path -like $Path }).Count -gt 0
}
if ($NotBefore) {
    $wait = ([datetime]$NotBefore - (Get-Date)).TotalSeconds
    if ($wait -gt 0) { Start-Sleep -Seconds ([math]::Ceiling($wait)) }
}
while ($true) {
    if (Test-Riding) {
        Write-Output 'the user is riding; waiting'
        while (Test-Riding) { Start-Sleep -Seconds 5 }
    }
    $p = Start-Process -FilePath 'cmd.exe' -ArgumentList "/d /c `"$Command > `"$Log`" 2>&1`"" -WorkingDirectory $here -PassThru -WindowStyle Hidden
    $null = $p.Handle
    $stopped = $false
    while (-not $p.WaitForExit(1000)) {
        if (Test-Riding) {
            & taskkill.exe /T /F /PID $p.Id | Out-Null
            $stopped = $true
            Write-Output 'the user began to ride; stopped, to be begun again'
            break
        }
    }
    if (-not $stopped) { Write-Output "done, exit code $($p.ExitCode)"; exit $p.ExitCode }
}
