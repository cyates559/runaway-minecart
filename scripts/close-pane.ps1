# Close a pane and remove its worktree (user, 2026-12-19: "before the owning pane is closed it
# must remove its worktree"). The skill .claude\skills\close-pane says when to run it.
#
#   .\scripts\close-pane.ps1                 close THIS pane (its agent is done and said so)
#   .\scripts\close-pane.ps1 -Agent <name>   close another agent's pane (one you spawned)
#       [-DryRun]                            say what would happen, change nothing
#       [-Abandon]                           the branch is NOT on main and that is meant (a test
#                                            agent, a rejected pull request): remove it anyway
#
# It refuses, and says why, unless all of this holds for the pane's folder:
#   - nothing is uncommitted (git status is empty; ignored files such as target\ do not count);
#   - every commit of its branch is on main (or -Abandon);
#   - main as this machine has it is on zeus (nothing would be left only on this disk).
# Then it closes the pane and, if the folder is a worktree that no other agent sits in, removes
# the worktree (build folder included) and deletes the branch. The round's folder, the one that
# holds main, is never removed: only the pane closes.
# A pane cannot delete the folder it sits in (Windows locks it), so when a pane closes itself
# the work is handed to a detached helper that closes the pane first and removes the folder
# after; what it did is appended to <the clone's .git>\tell\closed.log.
param(
    [string]$Agent = "",
    [switch]$DryRun,
    [switch]$Abandon,
    # internal: the detached helper's arguments
    [switch]$Finish, [string]$Pane = "", [string]$Folder = "", [string]$Branch = "", [string]$Main = "",
    [int]$DelaySec = 0
)
. "$PSScriptRoot\herdr-lib.ps1"

function Write-Log([string]$text) {
    $log = Join-Path (Split-Path -Parent (Get-TellFile "x" $Main)) "closed.log"
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $log) | Out-Null
    Add-Content -Path $log -Value "$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss') $text" -Encoding UTF8
    Write-Host "close-pane: $text"
}

if ($Finish) {
    # The helper: runs from the main folder, outlives the pane it closes.
    # notes\spawn-on-gaia.ps1 -Handoff uses it too, with -DelaySec, so the caller's tool call ends
    # before its pane goes (RETRO "impl-w2" item 7: closing the pane from inside that call killed the
    # call with exit 137, left the pane open and herdr forgot its agent's name).
    Set-Location $Main
    if ($DelaySec -gt 0) { Start-Sleep -Seconds $DelaySec }
    if ($Pane) {
        $r = Invoke-HerdrCli @("pane", "close", $Pane)
        $gone = $false
        foreach ($try in 1..10) {
            Start-Sleep -Seconds 1
            $list = Invoke-HerdrCli @("pane", "list")
            if ($list.ok -and $list.json -and -not ($list.json.result.panes | Where-Object { $_.pane_id -eq $Pane })) { $gone = $true; break }
        }
        Write-Log "pane $Pane ($Agent) closed: $(if ($gone) { 'yes' } elseif ($r.ok) { 'NO, herdr said ok but the pane is still listed; close it by hand' } else { "NO: $($r.text)" })"
    }
    if ($Folder) {
        $git = (Get-Command git -CommandType Application | Select-Object -First 1).Source
        $done = $false
        foreach ($try in 1..20) {
            Start-Sleep -Seconds 3   # the closed pane's processes let go of the folder
            $r = Invoke-Native $git @("-C", $Main, "worktree", "remove", $Folder)
            if ($r.code -eq 0) { $done = $true; break }
        }
        Write-Log "worktree $Folder removed: $(if ($done) { 'yes' } else { "NO, remove it by hand (git worktree remove): $($r.text)" })"
        if ($done -and $Branch) {
            $flag = if ($Abandon) { "-D" } else { "-d" }
            $r = Invoke-Native $git @("-C", $Main, "branch", $flag, $Branch)
            Write-Log "branch $Branch deleted: $(if ($r.code -eq 0) { 'yes' } else { $r.text })"
        }
    }
    exit 0
}

# --- which pane, which folder --------------------------------------------------------------
$agents = Get-HerdrAgents
if ($null -eq $agents) { Write-Host "close-pane: herdr cannot be asked; nothing done" -ForegroundColor Red; exit 1 }
$target = @(if ($Agent) { $agents | Where-Object { $_.name -eq $Agent } } else { $agents | Where-Object { $_.pane_id -eq $env:HERDR_PANE_ID } })
if ($target.Count -ne 1) { Write-Host "close-pane: no agent $(if ($Agent) { "named $Agent" } else { "in this pane ($($env:HERDR_PANE_ID))" })" -ForegroundColor Red; exit 1 }
$target = $target[0]
$Agent = if ($target.name) { $target.name } else { $target.pane_id }
$own = ($target.pane_id -eq $env:HERDR_PANE_ID)

$folder = (git -C $target.cwd rev-parse --show-toplevel 2>$null)
if ($LASTEXITCODE -ne 0) { Write-Host "close-pane: $($target.cwd) is not in a git checkout; close the pane by hand" -ForegroundColor Red; exit 1 }
$folder = [System.IO.Path]::GetFullPath("$folder".Trim())
$common = (git -C $folder rev-parse --git-common-dir).Trim()
if (-not [System.IO.Path]::IsPathRooted($common)) { $common = Join-Path $folder $common }
$mainFolder = Split-Path -Parent ([System.IO.Path]::GetFullPath($common))
$isWorktree = ($folder -ine $mainFolder)
$branch = (git -C $folder rev-parse --abbrev-ref HEAD).Trim()
$others = @($agents | Where-Object { $_.pane_id -ne $target.pane_id -and "$($_.cwd)".TrimEnd('\') -ieq $folder.TrimEnd('\') })

# --- the checks ----------------------------------------------------------------------------
$why = @()
$dirty = @(git -C $folder status --porcelain)
if ($dirty.Count -gt 0 -and $others.Count -eq 0) {
    $why += "$($dirty.Count) uncommitted file(s) in ${folder}: commit them or delete them (" + (($dirty | Select-Object -First 4) -join "; ") + ")"
}
git -C $folder merge-base --is-ancestor HEAD main 2>$null
if ($LASTEXITCODE -ne 0 -and -not $Abandon) {
    $n = (git -C $folder rev-list --count main..HEAD).Trim()
    $why += "$n commit(s) of '$branch' are not on main: land them (.\scripts\push.ps1 -Land), or pass -Abandon if they are meant to be thrown away"
}
git -C $folder fetch -q zeus main 2>$null
if ($LASTEXITCODE -ne 0) { $why += "zeus cannot be reached, so it is not known that main is pushed" }
else {
    git -C $folder merge-base --is-ancestor main FETCH_HEAD 2>$null
    if ($LASTEXITCODE -ne 0) { $why += "main has commits that are not on zeus: run .\scripts\push.ps1 where main is checked out ($mainFolder)" }
}
if ($why.Count -gt 0) {
    Write-Host "close-pane: REFUSED for $Agent ($folder):" -ForegroundColor Red
    $why | ForEach-Object { Write-Host "close-pane:   - $_" }
    exit 1
}

$remove = $isWorktree -and $others.Count -eq 0
$plan = "close pane $($target.pane_id) ($Agent)"
if ($remove) { $plan += ", remove worktree $folder and branch $branch" }
elseif ($isWorktree) { $plan += "; $folder stays, $(($others | ForEach-Object { $_.name }) -join ', ') still work(s) there" }
else { $plan += "; $folder holds main and stays" }
if ($DryRun) { Write-Host "close-pane: would $plan"; exit 0 }
Write-Host "close-pane: $plan"

$helper = @("-NoProfile", "-ExecutionPolicy", "Bypass", "-File", (Join-Path $mainFolder "scripts\close-pane.ps1"),
    "-Finish", "-Agent", $Agent, "-Pane", $target.pane_id, "-Main", $mainFolder)
# The helper runs the main folder's copy of this script, so it must exist there.
if (-not (Test-Path (Join-Path $mainFolder "scripts\close-pane.ps1"))) { $helper[4] = $PSCommandPath; if ($remove -and $own) { $helper[4] = Join-Path $env:TEMP "close-pane-$PID.ps1"; Copy-Item $PSCommandPath $helper[4]; Copy-Item "$PSScriptRoot\herdr-lib.ps1" (Join-Path $env:TEMP "herdr-lib.ps1") -Force } }
if ($remove) { $helper += @("-Folder", $folder, "-Branch", $branch) }
if ($Abandon) { $helper += "-Abandon" }
$line = (@($helper | ForEach-Object { Format-NativeArg $_ }) -join ' ')
if ($own) {
    Start-Process -FilePath "powershell.exe" -ArgumentList $line -WorkingDirectory $mainFolder -WindowStyle Hidden
    Write-Host "close-pane: handed to a helper; this pane closes in a moment (log: $common\tell\closed.log)"
} else {
    $ps = (Get-Command powershell.exe | Select-Object -First 1).Source
    $r = Invoke-Native $ps $helper
    Write-Host $r.text
}
exit 0
