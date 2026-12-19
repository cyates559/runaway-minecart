# Start the next pane of the relay on Gaia (RETRO "impl-r9" item 6: the step-by-step workarounds
# in PROCESS "Panes on Gaia" became this script). It splits a pane off the user's minecart
# terminal, starts Claude in it, answers the first-launch trust prompt if it appears, waits for
# the agent to be ready, sends the kickoff, focuses it and closes the calling pane.
#
#   .\notes\spawn-on-gaia.ps1 <agent-name> "<kickoff prompt>" [-Keep] [-DryRun]
#       [-Machine Gaia] [-FromPane <the calling pane>] [-Cwd X:\Games\minecart] [-Model claude-fable-5-2]
#
# Run it from a pane inside herdr (on Gaia it needs no -Machine; from another machine pass the
# herdr machine label). -Keep leaves the calling pane open; -DryRun prints the herdr commands and
# runs none. -FromPane defaults to the pane the script runs in (HERDR_PANE_ID), since a fixed
# pane id goes stale when that pane is closed (RETRO "review-r10" item 6: w4:p2 was gone and the
# first spawn failed); pass it when splitting on another machine. From Git Bash: powershell -NoProfile -ExecutionPolicy Bypass -File notes/spawn-on-gaia.ps1 ...
# The pane must be at a clean, pushed commit: nothing survives a pane but the repo.
param(
    [Parameter(Mandatory = $true, Position = 0)][string]$Name,
    [Parameter(Mandatory = $true, Position = 1)][string]$Kickoff,
    [switch]$Keep,
    [switch]$DryRun,
    [string]$Machine = "",
    [string]$FromPane = "",
    [string]$Cwd = "X:\Games\minecart",
    [string]$Model = "claude-fable-5-2",
    [int]$TimeoutMs = 120000
)
$ErrorActionPreference = "Stop"

if ($env:HERDR_ENV -ne "1" -and -not $DryRun) { throw "not inside herdr" }
$repo = Split-Path -Parent $PSScriptRoot
$dirty = git -C $repo status --porcelain
if ($dirty -and -not $DryRun) { throw "uncommitted changes in $repo; commit and push before handing off" }

if (-not $FromPane) {
    if ($Machine) { throw "-Machine $Machine needs -FromPane: the calling pane is not on that machine" }
    $FromPane = $env:HERDR_PANE_ID
    if (-not $FromPane) {
        if ($DryRun) { $FromPane = "<calling pane>" } else { throw "HERDR_PANE_ID is not set; pass -FromPane" }
    }
}

$prefix = @()
if ($Machine) { $prefix = @("--machine", $Machine) }

function Invoke-Herdr {
    # Runs `herdr <args>` and returns the parsed JSON (herdr prints one JSON object per call).
    param([string[]]$HerdrArgs, [switch]$AllowFail)
    $all = $prefix + $HerdrArgs
    if ($DryRun) { Write-Host "herdr $($all -join ' ')"; return $null }
    $out = & herdr @all 2>&1 | Out-String
    if ($LASTEXITCODE -ne 0 -and -not $AllowFail) { throw "herdr $($HerdrArgs -join ' ') failed: $out" }
    try { return ($out | ConvertFrom-Json) } catch { return $out }
}

function Get-PaneInfo([string]$PaneId) {
    $list = Invoke-Herdr @("pane", "list")
    if ($null -eq $list) { return $null }
    return $list.result.panes | Where-Object { $_.pane_id -eq $PaneId }
}

# 1. Split a pane off the calling pane (or -FromPane).
$split = Invoke-Herdr @("pane", "split", $FromPane, "--direction", "right", "--cwd", $Cwd)
$pane = if ($DryRun) { "<pane>" } else { $split.result.pane.pane_id }
if (-not $pane) { throw "pane split returned no pane id: $($split | ConvertTo-Json -Depth 5)" }
Write-Host "split $pane off $FromPane"

# 2. Make sure the shell sits in the checkout (a split once ignored --cwd on Cronus).
if (-not $DryRun) {
    $deadline = (Get-Date).AddSeconds(15)
    do {
        Start-Sleep -Milliseconds 500
        $info = Get-PaneInfo $pane
    } while ((Get-Date) -lt $deadline -and ($null -eq $info -or -not $info.cwd))
    if ($info -and $info.cwd -and ($info.cwd.TrimEnd('\') -ne $Cwd.TrimEnd('\'))) {
        Write-Host "pane opened in $($info.cwd); changing to $Cwd"
        Invoke-Herdr @("pane", "run", $pane, "cd `"$Cwd`"") | Out-Null
        Start-Sleep -Seconds 2
    }
} else {
    Invoke-Herdr @("pane", "run", "<pane>", "cd `"$Cwd`"") | Out-Null
}

# 3. Start Claude. The first launch in a folder shows "Is this a project you trust?", which makes
#    `agent start` report agent_not_ready: answer it (down, enter) and wait for the agent to be idle.
$started = Invoke-Herdr @("agent", "start", $Name, "--kind", "claude", "--pane", $pane, "--timeout", "$TimeoutMs",
    "--", "--model", $Model, "--permission-mode", "auto") -AllowFail
if (-not $DryRun) {
    $ready = $false
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $agent = Invoke-Herdr @("agent", "get", $Name) -AllowFail
        if ($agent -and $agent.result -and $agent.result.agent.interactive_ready -and $agent.result.agent.agent_status -ne "working") {
            $ready = $true; break
        }
        $screen = Invoke-Herdr @("pane", "read", $pane, "--lines", "40") -AllowFail
        $text = if ($screen -is [string]) { $screen } else { $screen | ConvertTo-Json -Depth 5 }
        if ($text -match "trust") {
            Write-Host "answering the trust prompt"
            Invoke-Herdr @("pane", "send-keys", $pane, "down", "enter") | Out-Null
            Start-Sleep -Seconds 3
        }
        Start-Sleep -Seconds 2
    }
    if (-not $ready) { throw "agent $Name in $pane never became ready; the pane is left open (start output: $($started | ConvertTo-Json -Depth 5))" }
} else {
    Invoke-Herdr @("agent", "get", $Name) | Out-Null
}

# 4. Kickoff, focus, and close this pane.
Invoke-Herdr @("agent", "prompt", $Name, $Kickoff) | Out-Null
Invoke-Herdr @("agent", "focus", $Name) -AllowFail | Out-Null
Write-Host "spawned $Name in $pane$(if ($Machine) { " on $Machine" })"
if (-not $Keep) {
    if ($DryRun) { Write-Host "herdr pane close `$env:HERDR_PANE_ID" }
    else { Invoke-Herdr @("pane", "close", $env:HERDR_PANE_ID) | Out-Null }
}
