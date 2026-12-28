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
    # The game is minecart.exe or minecart-<n>.exe; test programs (minecart_gen-<hash>.exe) are not.
    $all = @(Get-Process -Name 'minecart*' -ErrorAction SilentlyContinue | Where-Object { $_.Name -match '^minecart(-\d+)?$' })
    if (@($all | Where-Object { $_.Path -like $Path }).Count -gt 0) { return $true }
    # A program that has only just started or is ending has no path for a moment: looked at again.
    # One whose path still cannot be read counts as the user's.
    $dark = @($all | Where-Object { -not $_.Path } | ForEach-Object { $_.Id })
    if ($dark.Count -eq 0) { return $false }
    Start-Sleep -Milliseconds 500
    $still = @(Get-Process -Id $dark -ErrorAction SilentlyContinue)
    @($still | Where-Object { -not $_.HasExited -and (-not $_.Path -or $_.Path -like $Path) }).Count -gt 0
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
