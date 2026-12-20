# Shared by notes\spawn-on-gaia.ps1, scripts\tell.ps1 and scripts\check.ps1: calling herdr from
# PowerShell without losing text, and asking which agents are alive and where they sit.
# Dot-source it:   . "$PSScriptRoot\herdr-lib.ps1"

function Format-NativeArg([string]$Text) {
    # One argument, quoted the way the C runtime reads a command line: wrapped in quotes,
    # backslashes before a quote doubled, the quote itself as \", trailing backslashes doubled.
    # PowerShell's own passing loses embedded double quotes on 5.1 (impl-r10, 2026-12-17: a
    # kickoff with a quoted phrase arrived split, `unknown option: before`), so herdr is started
    # through Invoke-Native below with a command line built here.
    if ($Text -ne "" -and $Text -notmatch '[\s"]') { return $Text }
    $t = [regex]::Replace($Text, '(\\*)"', { param($m) ($m.Groups[1].Value * 2) + '\"' })
    $t = [regex]::Replace($t, '(\\+)$', { param($m) $m.Groups[1].Value * 2 })
    return '"' + $t + '"'
}

function Invoke-Native {
    # Starts an exe with exactly these arguments and returns @{ code; text } (stdout + stderr).
    param([string]$Exe, [string[]]$Arguments)
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $Exe
    $psi.Arguments = (@($Arguments | ForEach-Object { Format-NativeArg $_ }) -join ' ')
    $psi.UseShellExecute = $false
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $true
    $psi.CreateNoWindow = $true
    $psi.StandardOutputEncoding = [System.Text.Encoding]::UTF8
    $psi.StandardErrorEncoding = [System.Text.Encoding]::UTF8
    $proc = New-Object System.Diagnostics.Process
    $proc.StartInfo = $psi
    [void]$proc.Start()
    $err = $proc.StandardError.ReadToEndAsync()
    $out = $proc.StandardOutput.ReadToEnd()
    $proc.WaitForExit()
    return @{ code = $proc.ExitCode; text = ($out + $err.Result).Trim() }
}

function Invoke-HerdrCli {
    # Runs `herdr <args>` and returns @{ ok; text; json }. Never throws: the caller decides.
    param([string[]]$HerdrArgs, [string]$Machine = "")
    $all = @()
    if ($Machine) { $all += @("--machine", $Machine) }
    $all += $HerdrArgs
    $cmd = Get-Command herdr -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $cmd) { return @{ ok = $false; text = "herdr is not installed"; json = $null } }
    try { $r = Invoke-Native $cmd.Source $all } catch { return @{ ok = $false; text = "$_"; json = $null } }
    $json = $null
    try { $json = $r.text | ConvertFrom-Json } catch { }
    return @{ ok = ($r.code -eq 0); text = $r.text; json = $json }
}

function Get-HerdrAgents([string]$Machine = "") {
    # Every agent herdr knows, or $null when herdr cannot be asked (not installed, no server).
    if (-not (Get-Command herdr -ErrorAction SilentlyContinue)) { return $null }
    $r = Invoke-HerdrCli @("agent", "list") -Machine $Machine
    if (-not $r.ok -or -not $r.json -or -not $r.json.result) { return $null }
    return @($r.json.result.agents)
}

function Get-TellFile([string]$Agent, [string]$Repo) {
    # Where messages for an agent are kept: in the clone's shared .git folder, so every worktree
    # of the clone reads the same file and nothing is ever committed.
    $common = (git -C $Repo rev-parse --git-common-dir).Trim()
    if (-not [System.IO.Path]::IsPathRooted($common)) { $common = Join-Path $Repo $common }
    $dir = Join-Path ([System.IO.Path]::GetFullPath($common)) "tell"
    return (Join-Path $dir "$Agent.md")
}
