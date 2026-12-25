# Start another pane of the relay on Gaia: give it a checkout of its own, a place in herdr,
# Claude, and its kickoff. How panes share the machine is in notes\PROCESS-gaia.md.
#
#   .\notes\spawn-on-gaia.ps1 <agent-name> "<kickoff>" -Model <id> -Effort <level>
#                                                                  (or -KickoffFile <path>)
# The user says which model and effort level a pane gets, every time (PROCESS, rule zero), so
# neither has a default: -Model claude-fable-5-2, claude-opus-5-6 or another id; -Effort low,
# medium, high, xhigh or max.
#
# Where the agent works (one of):
#   (default)            a new worktree X:\Games\minecart-<agent-name> on a new branch
#                        <agent-name>, made from main: one checkout per pane (RETRO "impl-r10-5"
#                        item 1). -Worktree <path>, -Branch <name> and -From <ref> change the three.
#                        An existing worktree at that path is used as it is.
#   -Handoff             the caller hands its own job to the new agent: the new agent takes the
#                        caller's checkout and branch, and the caller's pane is closed at the end,
#                        by a detached helper about 8 s after "kickoff delivered" is printed.
#   -Cwd <path>          an existing folder as it is; nothing is created.
# Where the agent sits in herdr (one of):
#   (default)            a pane split off the calling pane (-FromPane <id> for another pane)
#   -InPane <id>         an existing pane that is at its shell prompt
#   -NewTab <label>      a new tab in the caller's workspace
# The kickoff:
#   "<text>"             as the second argument; any quotes are safe (herdr-lib.ps1)
#   -KickoffFile <path>  the text from a file, for a long kickoff
#   Four lines are added to every kickoff: the agent's checkout and branch, its tell file
#   (scripts\tell.ps1), the push command (scripts\push.ps1) and how it closes (close-pane).
# Other switches: -Machine <herdr machine> with -FromPane or -InPane and -Cwd (a pane on another machine; no
#   worktree is made there), -TimeoutMs, -DryRun (prints every command, runs none).
# The caller stays open unless it hands off (-Handoff). Uncommitted files stop nothing: a
# worktree starts from main as committed, and a hand-off passes the folder on as it is (the
# script lists what is uncommitted, so the kickoff can say whose it is).
# It says "kickoff delivered" only once the new agent works; "NOT STARTED" (exit code 1) means that
# it does not, and a hand-off then closes nothing.
# From Git Bash: powershell -NoProfile -ExecutionPolicy Bypass -File notes/spawn-on-gaia.ps1 ...
param(
    [Parameter(Mandatory = $true, Position = 0)][string]$Name,
    [Parameter(Position = 1)][string]$Kickoff = "",
    [string]$KickoffFile = "",
    [switch]$Handoff,
    [string]$Cwd = "",
    [string]$Worktree = "",
    [string]$Branch = "",
    [string]$From = "main",
    [string]$InPane = "",
    [string]$NewTab = "",
    [string]$FromPane = "",
    [string]$Machine = "",
    [string]$Model = "",
    [ValidateSet("", "low", "medium", "high", "xhigh", "max")][string]$Effort = "",
    [int]$TimeoutMs = 120000,
    [switch]$Keep,      # accepted and ignored: keeping the caller is the default now
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
$repo = Split-Path -Parent $PSScriptRoot
. (Join-Path $repo "scripts\herdr-lib.ps1")

if ($env:HERDR_ENV -ne "1" -and -not $DryRun) { throw "not inside herdr" }
if ($Name -notmatch '^[A-Za-z0-9][A-Za-z0-9._-]*$') { throw "agent name '$Name': letters, digits, dot, dash and underscore only (it names a folder and a branch)" }
if ($KickoffFile) {
    if ($Kickoff) { throw "give the kickoff as text or as -KickoffFile, not both" }
    $Kickoff = Get-Content -Raw -Encoding UTF8 $KickoffFile
}
$Kickoff = "$Kickoff".Trim()
if (-not $Kickoff) { throw "no kickoff: give the text or -KickoffFile <path>" }
if ($Kickoff -match '^-[A-Za-z]+$') { throw "the kickoff is '$Kickoff': a switch landed where the text belongs" }
if (-not $Model -or -not $Effort) { throw "give -Model and -Effort: ask the user which model and effort level this pane gets (notes\PROCESS.md, rule zero)" }
if (($InPane -ne "") + ($NewTab -ne "") + ($FromPane -ne "") -gt 1) { throw "-InPane, -NewTab and -FromPane are three different places; give one" }
if ($Handoff -and ($Cwd -or $Worktree -or $Branch)) { throw "-Handoff passes on the caller's checkout; drop -Cwd, -Worktree and -Branch" }
if ($Cwd -and ($Worktree -or $Branch)) { throw "-Cwd uses a folder as it is; drop -Worktree and -Branch" }
if ($Machine) {
    if (-not $Cwd) { throw "-Machine $Machine needs -Cwd <the checkout on that machine>: no worktree is made on another machine" }
    if (-not $FromPane -and -not $InPane) { throw "-Machine $Machine needs -FromPane or -InPane: the calling pane is not on that machine" }
}

function Invoke-Herdr {
    # Runs `herdr <args>`; returns the parsed JSON, or the text when it is not JSON.
    param([string[]]$HerdrArgs, [switch]$AllowFail)
    if ($DryRun) {
        $shown = @($HerdrArgs | ForEach-Object { if ($_.Length -gt 160) { "<$($_.Length) characters>" } else { Format-NativeArg $_ } })
        Write-Host "herdr $(if ($Machine) { "--machine $Machine " })$($shown -join ' ')"
        return $null
    }
    $r = Invoke-HerdrCli $HerdrArgs -Machine $Machine
    if (-not $r.ok -and -not $AllowFail) { throw "herdr $($HerdrArgs[0..1] -join ' ') failed: $($r.text)" }
    if ($r.json) { return $r.json }
    return $r.text
}

function Find-PaneId($node) {
    # The first pane_id anywhere in a herdr answer (split and tab create shape it differently).
    if ($null -eq $node -or $node -is [string] -or $node -is [ValueType]) { return $null }
    if ($node -is [System.Collections.IEnumerable]) {
        foreach ($item in $node) { $found = Find-PaneId $item; if ($found) { return $found } }
        return $null
    }
    foreach ($prop in $node.PSObject.Properties) {
        if ($prop.Name -eq "pane_id" -and $prop.Value) { return [string]$prop.Value }
    }
    foreach ($prop in $node.PSObject.Properties) { $found = Find-PaneId $prop.Value; if ($found) { return $found } }
    return $null
}

function Get-PaneInfo([string]$PaneId) {
    $list = Invoke-Herdr @("pane", "list")
    if ($null -eq $list -or $list -is [string]) { return $null }
    return $list.result.panes | Where-Object { $_.pane_id -eq $PaneId }
}

# --- 1. The checkout -----------------------------------------------------------------------
$branchNote = ""
if ($Handoff) {
    $Cwd = $repo
    $branchNote = (git -C $repo rev-parse --abbrev-ref HEAD).Trim()
    $dirty = @(git -C $repo status --porcelain)
    if ($dirty.Count -gt 0) {
        Write-Host "hand-off: $($dirty.Count) uncommitted file(s) in $repo go to $Name as they are:" -ForegroundColor Yellow
        $dirty | Select-Object -First 12 | ForEach-Object { Write-Host "  $_" }
    }
} elseif (-not $Cwd) {
    if (-not $Worktree) {
        # Beside the clone's main folder, named after the agent: X:\Games\minecart-<name>.
        $common = (git -C $repo rev-parse --git-common-dir).Trim()
        if (-not [System.IO.Path]::IsPathRooted($common)) { $common = Join-Path $repo $common }
        $mainFolder = Split-Path -Parent ([System.IO.Path]::GetFullPath($common))
        $Worktree = "$mainFolder-$Name"
    }
    if (-not $Branch) { $Branch = $Name }
    $known = @(git -C $repo worktree list --porcelain | Where-Object { $_ -like "worktree *" } |
        ForEach-Object { [System.IO.Path]::GetFullPath($_.Substring(9)) })
    $full = [System.IO.Path]::GetFullPath($Worktree)
    if ($known | Where-Object { $_ -ieq $full }) {
        Write-Host "worktree $full exists already; using it as it is"
        $branchNote = (git -C $full rev-parse --abbrev-ref HEAD).Trim()
    } else {
        if (Test-Path $full) { throw "$full exists and is not a worktree of this clone; pass -Worktree <another path> or -Cwd $full" }
        git -C $repo rev-parse --verify --quiet "refs/heads/$Branch" | Out-Null
        $branchArgs = if ($LASTEXITCODE -eq 0) { @($full, $Branch) } else { @("-b", $Branch, $full, $From) }
        Write-Host "git worktree add $($branchArgs -join ' ')"
        if (-not $DryRun) {
            $git = (Get-Command git -CommandType Application | Select-Object -First 1).Source
            $made = Invoke-Native $git (@("-C", $repo, "worktree", "add") + $branchArgs)
            Write-Host "  $($made.text)"
            if ($made.code -ne 0) { throw "git worktree add failed" }
            # The compiled libraries, so that the first build there compiles our three crates only
            # (15 min 47 s without). A failure stops nothing: the first build copies them itself.
            $libs = Join-Path $full "scripts\shared-libs.ps1"
            if (Test-Path $libs) { & powershell.exe -NoProfile -ExecutionPolicy Bypass -File $libs | ForEach-Object { Write-Host "  $_" } }
        }
        $branchNote = $Branch
    }
    $Cwd = $full
} elseif (-not $Machine -and (Test-Path $Cwd)) {
    $b = git -C $Cwd rev-parse --abbrev-ref HEAD 2>$null
    if ($LASTEXITCODE -eq 0) { $branchNote = "$b".Trim() }
}

# Whoever else sits in that folder already (a hand-off's caller leaves, so it does not count).
if (-not $Machine) {
    $others = @(Get-HerdrAgents | Where-Object {
        $_ -and "$($_.cwd)".TrimEnd('\') -ieq $Cwd.TrimEnd('\') -and -not ($Handoff -and $_.pane_id -eq $env:HERDR_PANE_ID)
    })
    if ($others.Count -gt 0) {
        $who = ($others | ForEach-Object { if ($_.name) { $_.name } else { $_.pane_id } }) -join ", "
        Write-Host "note: $who already work(s) in $Cwd; the commit hook there will accept only commits that name their files" -ForegroundColor Yellow
    }
}

# --- 2. The pane ---------------------------------------------------------------------------
if ($InPane) {
    $pane = $InPane
    Write-Host "using pane $pane"
} elseif ($NewTab) {
    $tabArgs = @("tab", "create", "--cwd", $Cwd, "--label", $NewTab, "--no-focus")
    if ($env:HERDR_WORKSPACE_ID -and -not $Machine) { $tabArgs += @("--workspace", $env:HERDR_WORKSPACE_ID) }
    $tab = Invoke-Herdr $tabArgs
    $pane = if ($DryRun) { "<pane>" } else { Find-PaneId $tab }
    if (-not $pane -and -not $DryRun) {
        # The answer named the tab only: its one pane is the newest pane of that tab.
        $tabId = $tab.result.tab.tab_id
        $pane = (Invoke-Herdr @("pane", "list")).result.panes | Where-Object { $_.tab_id -eq $tabId } |
            Select-Object -Last 1 -ExpandProperty pane_id
    }
    if (-not $pane) { throw "tab create returned no pane: $($tab | ConvertTo-Json -Depth 6)" }
    Write-Host "opened tab '$NewTab' with pane $pane"
} else {
    if (-not $FromPane) {
        $FromPane = $env:HERDR_PANE_ID
        if (-not $FromPane) { if ($DryRun) { $FromPane = "<calling pane>" } else { throw "HERDR_PANE_ID is not set; pass -FromPane" } }
    }
    $split = Invoke-Herdr @("pane", "split", $FromPane, "--direction", "right", "--cwd", $Cwd, "--no-focus")
    $pane = if ($DryRun) { "<pane>" } else { Find-PaneId $split }
    if (-not $pane) { throw "pane split returned no pane id: $($split | ConvertTo-Json -Depth 6)" }
    Write-Host "split $pane off $FromPane"
}

# Make sure the shell sits in the checkout (a split once ignored --cwd on Cronus; an existing
# pane sits wherever it was left).
if (-not $DryRun) {
    $deadline = (Get-Date).AddSeconds(15)
    do {
        Start-Sleep -Milliseconds 500
        $info = Get-PaneInfo $pane
    } while ((Get-Date) -lt $deadline -and ($null -eq $info -or -not $info.cwd))
    if ($null -eq $info) { throw "pane $pane does not exist" }
    # A plain shell reports agent_status "unknown" and no agent (herdr, 2026-12-21).
    if (($info.agent -or ($info.agent_status -and $info.agent_status -ne "unknown")) -and $InPane) { throw "pane $pane already runs an agent ($($info.agent_status)); -InPane needs a pane at its shell prompt" }
    if (-not $info.cwd -or ($info.cwd.TrimEnd('\', '/') -ine $Cwd.TrimEnd('\', '/'))) {
        Write-Host "pane is in $($info.cwd); changing to $Cwd"
        Invoke-Herdr @("pane", "run", $pane, "cd `"$Cwd`"") | Out-Null
        Start-Sleep -Seconds 2
    }
} elseif ($InPane) {
    Invoke-Herdr @("pane", "run", $pane, "cd `"$Cwd`"") | Out-Null
}

# --- 3. Claude -----------------------------------------------------------------------------
# The first launch in a folder shows "Is this a project you trust?", which makes `agent start`
# report agent_not_ready: answer it (down, enter) and wait for the agent to be idle.
$started = Invoke-Herdr @("agent", "start", $Name, "--kind", "claude", "--pane", $pane, "--timeout", "$TimeoutMs",
    "--", "--model", $Model, "--effort", $Effort, "--permission-mode", "auto") -AllowFail
if (-not $DryRun) {
    $ready = $false
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ((Get-Date) -lt $deadline) {
        $agent = Invoke-Herdr @("agent", "get", $Name) -AllowFail
        if ($agent -and $agent -isnot [string] -and $agent.result -and $agent.result.agent.interactive_ready -and $agent.result.agent.agent_status -ne "working") {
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
}

# --- 4. The kickoff ------------------------------------------------------------------------
$tellFile = if ($Machine) { "" } else { Get-TellFile $Name $repo }
$tail = "`n`nAdded by the spawn script:`n- Your checkout is $Cwd$(if ($branchNote) { " (branch $branchNote)" }). Work only there; other panes' folders are theirs (notes/PROCESS-gaia.md, 'One checkout per pane')."
if ($tellFile) { $tail += "`n- Other panes leave you messages in $tellFile (scripts\tell.ps1). Read it now if it exists, after every question dialog and before every commit." }
$pushLine = if ($Machine) { "git pull --rebase zeus main && git push zeus main && git push github main" }
    elseif ($branchNote -and $branchNote -ne "main") { ".\scripts\push.ps1 -Land (your branch onto main, then both remotes)" }
    else { ".\scripts\push.ps1" }
$tail += "`n- Push with $pushLine; the remotes are zeus and github, there is no origin."
$tail += "`n- When your job is done and the user says to close: the close-pane skill (scripts\close-pane.ps1 removes your worktree with the pane)."
$full = $Kickoff + $tail
if ($DryRun) { Write-Host "--- the kickoff as $Name would get it ---"; Write-Host $full; Write-Host "---" }
Invoke-Herdr @("agent", "prompt", $Name, $full) | Out-Null
if (-not $DryRun) {
    # herdr's yes means only that it took the text: look whether the agent begins.
    $begun = Confirm-Prompt $Name $full -Machine $Machine
    if (-not $begun.started) {
        Write-Host "NOT STARTED: $Name sits in $pane and does not work on its kickoff: $($begun.why)" -ForegroundColor Red
        Write-Host "  look:  herdr agent read $Name        if the kickoff stands in its input line:  herdr agent send-keys $Name enter"
        if ($Handoff) { Write-Host "  hand-off: this pane stays open" }
        exit 1
    }
    if ($begun.pressed) { Write-Host "the kickoff stood unsent in the input line; pressed Enter once more" }
}
if ($Handoff) { Invoke-Herdr @("agent", "focus", $Name) -AllowFail | Out-Null }   # a side pane does not take the screen
Write-Host "spawned $Name in $pane$(if ($Machine) { " on $Machine" }), checkout $Cwd, $Model at $Effort effort"
Write-Host "kickoff delivered to $Name$(if (-not $DryRun) { ", and it works on it" })"
if ($Handoff) {
    # The caller's pane is closed by a detached helper after a delay (RETRO "impl-w2" item 7):
    # closed from inside this call, the call died with exit 137 and the pane stayed open, nameless.
    # This script ends first, so the lines above are the caller's last word; the helper checks
    # that the pane is really gone and logs it to <the clone's .git>\tell\closed.log.
    $me = if ($env:HERDR_PANE_ID) { $env:HERDR_PANE_ID } else { '<calling pane>' }
    $helper = @("-NoProfile", "-ExecutionPolicy", "Bypass", "-File", (Join-Path $repo "scripts\close-pane.ps1"),
        "-Finish", "-Agent", "hand-off to $Name", "-Pane", $me, "-Main", $repo, "-DelaySec", "8")
    if ($DryRun) { Write-Host "powershell.exe $($helper -join ' ')   (detached)" }
    elseif (-not $env:HERDR_PANE_ID) { Write-Host "HERDR_PANE_ID is not set: close the calling pane by hand" -ForegroundColor Yellow }
    else {
        Start-Process -FilePath "powershell.exe" -ArgumentList ((@($helper | ForEach-Object { Format-NativeArg $_ })) -join ' ') -WorkingDirectory $repo -WindowStyle Hidden
        Write-Host "hand-off: this pane ($me) closes in about 8 s; the result goes to .git\tell\closed.log. Say nothing more."
    }
}
