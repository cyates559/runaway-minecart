# The one push command (RETRO "impl-r10-5" item 9a: kickoffs restated the push line by hand, and
# the stale remote name `origin` reached two fresh panes that way).
#
#   .\scripts\push.ps1            on main: pull --rebase from zeus, the gate, push zeus and github
#   .\scripts\push.ps1 -Land      on a pane's own branch (a worktree): put the branch on top of
#                                 main, the gate, move main to it, push zeus and github
#       [-Merge]                  with -Land: merge main into the branch instead of rebasing onto
#                                 it (a long-lived branch such as the site's)
#       [-DryRun]                 print the git commands, run none
#       [-Quiet]                  for a pane (RETRO "impl-w2" item 1): the gate runs as check.ps1 -Quiet,
#                                 and git's own output is shown only for a command that fails; the
#                                 push: lines and the report stay. Never pipe this script to shorten it.
#
# The remotes: `zeus` is the private one (SSH), `github` the public one, whose push runs CI and,
# when site/** changed, deploys the website. There is no remote named origin.
# The gate is scripts\check.ps1 -Since <what the remote already has>: the cargo steps run when a
# Rust, manifest or golden file differs from it, and are remembered per tree as always.
# On a pane's own branch the commit hook runs no tests (RETRO "impl-mine-1-b" item 3): the gate
# here is what keeps an untested commit off main. The tests read the files on disk, so -Land
# refuses while a Rust, manifest or golden file is uncommitted: a fix not committed yet would
# hide a commit that fails.
# -Land moves main in the checkout that has main checked out (X:\Games\minecart) with a
# fast-forward, so that pane's files gain the new commits; its uncommitted work is untouched,
# and if one of its edited files is in the way the fast-forward is skipped: the remotes still get
# the commits and that checkout picks them up at its own next push.ps1.
# Never a force push. Exit code 0 only when both remotes have the commits.
param([switch]$Land, [switch]$Merge, [switch]$DryRun, [switch]$Quiet)

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$report = @()

function Invoke-Git {
    # Runs git, echoes the command, returns $true on exit 0. Output goes to the host.
    param([string[]]$GitArgs, [string]$In = "")
    $shown = "git " + $(if ($In) { "-C $In " }) + ($GitArgs -join ' ')
    Write-Host "push: $shown" -ForegroundColor Cyan
    if ($DryRun) { return $true }
    if ($In) { $out = @(& git -C $In @GitArgs 2>&1 | ForEach-Object { "$_" }) }
    else { $out = @(& git @GitArgs 2>&1 | ForEach-Object { "$_" }) }
    $ok = ($LASTEXITCODE -eq 0)
    if (-not $Quiet -or -not $ok) { $out | ForEach-Object { Write-Host "  $_" } }
    return $ok
}

function Stop-Push([string]$why) {
    Write-Host "push: STOPPED: $why" -ForegroundColor Red
    $report | ForEach-Object { Write-Host "push:   $_" }
    exit 1
}

$branch = (git rev-parse --abbrev-ref HEAD).Trim()
if ($branch -eq "HEAD") { Stop-Push "this checkout is on no branch (a rebase or merge in progress?)" }
foreach ($r in "zeus", "github") {
    if (-not (git remote | Where-Object { $_ -eq $r })) { Stop-Push "no remote named $r here (git remote -v)" }
}
if ($branch -ne "main" -and -not $Land) {
    Stop-Push "this checkout is on '$branch', not main. To put this branch on main and push it: .\scripts\push.ps1 -Land (pushing github main is public: CI runs, and site/** changes deploy the website)"
}
if ($branch -eq "main" -and $Land) { Stop-Push "-Land is for a pane's own branch; on main run .\scripts\push.ps1" }

if (-not (Invoke-Git @("fetch", "zeus", "main"))) { Stop-Push "could not fetch zeus (is the server reachable over SSH?)" }

# Where main is checked out, if anywhere (the round's checkout).
$mainCheckout = ""
$wt = ""
foreach ($line in @(git worktree list --porcelain)) {
    if ($line -like "worktree *") { $wt = $line.Substring(9) }
    elseif ($line -eq "branch refs/heads/main") { $mainCheckout = $wt }
}

if ($branch -eq "main") {
    if (-not (Invoke-Git @("rebase", "--autostash", "FETCH_HEAD"))) {
        Stop-Push "the rebase onto zeus main stopped (conflict?): resolve it, git rebase --continue, then run this again"
    }
} else {
    # The branch goes on top of main as this machine has it, and of zeus main if that is ahead.
    $verb = if ($Merge) { @("merge", "--no-edit") } else { @("rebase", "--autostash") }
    foreach ($onto in "main", "FETCH_HEAD") {
        if (-not $DryRun) {
            git merge-base --is-ancestor $onto HEAD 2>$null
            if ($LASTEXITCODE -eq 0) { continue }
        }
        if (-not (Invoke-Git ($verb + $onto))) {
            Stop-Push "putting '$branch' on top of $onto stopped (conflict?): resolve it, finish the $($verb[0]), then run this again"
        }
    }
}

# What is tested must be what is pushed (see the header).
if ($Land -and -not $DryRun) {
    $cargoFile = '\.rs$|(^|/)Cargo\.(toml|lock)$|(^|/)clippy\.toml$|rust-toolchain|/golden/'
    $sent = @(git diff --name-only FETCH_HEAD HEAD | Where-Object { $_ -match $cargoFile })
    $loose = @(@(git diff --name-only HEAD) + @(git ls-files --others --exclude-standard) | Where-Object { $_ -match $cargoFile })
    if ($sent -and $loose) {
        Stop-Push "uncommitted: $($loose -join ', '). The tests read the files on disk, not the commits; commit these or set them aside, then run this again"
    }
}

# The gate, against what zeus already has.
Write-Host "push: the gate (scripts\check.ps1 -Since FETCH_HEAD)" -ForegroundColor Cyan
if (-not $DryRun) {
    & "$PSScriptRoot\check.ps1" -Since FETCH_HEAD -Quiet:$Quiet
    if ($LASTEXITCODE -ne 0) { Stop-Push "the gate failed; nothing was pushed" }
}

$head = if ($DryRun) { "<head>" } else { (git rev-parse --short=9 HEAD).Trim() }
$ahead = if ($DryRun) { "?" } else { (git rev-list --count FETCH_HEAD..HEAD).Trim() }

if ($branch -ne "main") {
    if ($mainCheckout) {
        if (Invoke-Git @("merge", "--ff-only", $branch) -In $mainCheckout) {
            $report += "main in $mainCheckout fast-forwarded to $head"
        } else {
            $report += "main in $mainCheckout NOT moved (an edited file there is in the way, or its main has commits this branch lacks); it catches up at its next push.ps1"
        }
    } elseif (Invoke-Git @("branch", "-f", "main", $branch)) {
        $report += "main moved to $head (checked out nowhere)"
    }
}

$failed = $false
foreach ($r in "zeus", "github") {
    if (Invoke-Git @("push", $r, "HEAD:main")) { $report += "${r}: main is at $head ($ahead commit(s) sent)" }
    else { $report += "${r}: PUSH FAILED"; $failed = $true }
}

Write-Host ("push: " + $(if ($failed) { "NOT all pushed" } else { "done" })) -ForegroundColor $(if ($failed) { "Red" } else { "Green" })
$report | ForEach-Object { Write-Host "push:   $_" }
if ($failed) { exit 1 }
exit 0
