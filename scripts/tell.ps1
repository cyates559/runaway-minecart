# Tell another pane's agent something, and make sure it arrives (RETRO "impl-r10-5" item 3:
# herdr answers agent_blocked while the agent has a question dialog open; two corrections never
# arrived and the user relayed both).
#
#   .\scripts\tell.ps1 <agent> "<text>"
#   .\scripts\tell.ps1 <agent> -File <path>         the text from a file (any quotes, any length)
#       [-TimeoutMin 60] [-EverySec 20] [-Machine <herdr machine>] [-DryRun]
#       [-Resend]                                  try the prompt again without a second entry in the file
#
# It does two things:
#   1. appends the message to the agent's tell file (<the clone's .git>\tell\<agent>.md, shared
#      by every worktree, never committed), which each pane's kickoff tells it to read: the
#      message is on record even if the prompt never lands;
#   2. sends it with `herdr agent prompt`, and while herdr answers agent_blocked tries again
#      every -EverySec seconds for up to -TimeoutMin minutes.
# A dialog can stay open for an hour, so run it in the background (the Bash or PowerShell tool's
# run_in_background) and carry on; it prints one line when the message lands or when it gives up.
# To the agent "orchestrator" it does the first only: that pane talks with the user, and every
# prompt typed into it pushed the answers to them off the screen (2026-12-25). It looks into its
# file by itself.
# Exit code 0: delivered. 2: still blocked at the timeout (the message is in the file).
# 1: herdr refused for another reason (unknown agent, no herdr); the message is in the file.
param(
    [Parameter(Mandatory = $true, Position = 0)][string]$Agent,
    [Parameter(Position = 1)][string]$Text = "",
    [string]$File = "",
    [int]$TimeoutMin = 60,
    [int]$EverySec = 20,
    [string]$Machine = "",
    [switch]$Resend,
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
. "$PSScriptRoot\herdr-lib.ps1"
$repo = Split-Path -Parent $PSScriptRoot

if ($File) { $Text = (Get-Content -Raw -Encoding UTF8 $File) }
$Text = "$Text".Trim()
if (-not $Text) { throw "nothing to tell: give the text or -File <path>" }

# Who is speaking: the agent in this pane, if herdr knows it.
$from = "a pane"
if ($env:HERDR_PANE_ID) {
    $me = @(Get-HerdrAgents | Where-Object { $_.pane_id -eq $env:HERDR_PANE_ID -and $_.name })
    $from = if ($me.Count -gt 0) { $me[0].name } else { "pane $($env:HERDR_PANE_ID)" }
}

$tellFile = Get-TellFile $Agent $repo
$entry = "## $(Get-Date -Format 'yyyy-MM-dd HH:mm') from $from`n`n$Text`n`n"
if ($DryRun) {
    Write-Host "would append to $tellFile and run: herdr $(if ($Machine) { "--machine $Machine " })agent prompt $Agent <$($Text.Length) characters>"
    exit 0
}
New-Item -ItemType Directory -Force -Path (Split-Path -Parent $tellFile) | Out-Null
if (-not $Resend) { [System.IO.File]::AppendAllText($tellFile, $entry, (New-Object System.Text.UTF8Encoding($false))) }

if ($Agent -eq "orchestrator") {
    Write-Host "tell: written to $tellFile; the orchestrator looks there by itself, nothing is typed into its pane"
    exit 0
}

$message = "From ${from}: $Text"
$deadline = (Get-Date).AddMinutes($TimeoutMin)
$tries = 0
while ($true) {
    $tries++
    $r = Invoke-HerdrCli @("agent", "prompt", $Agent, $message) -Machine $Machine
    if ($r.ok) {
        Write-Host "tell: delivered to $Agent (try $tries); also in $tellFile"
        exit 0
    }
    if ($r.text -notmatch 'agent_blocked') {
        Write-Host "tell: herdr refused, not delivered to ${Agent}: $($r.text)" -ForegroundColor Red
        Write-Host "tell: the message is in $tellFile"
        exit 1
    }
    if ((Get-Date) -ge $deadline) {
        Write-Host "tell: $Agent was still in a dialog after $TimeoutMin min ($tries tries); the message waits in $tellFile" -ForegroundColor Yellow
        exit 2
    }
    Start-Sleep -Seconds $EverySec
}
