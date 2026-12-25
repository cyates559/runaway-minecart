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

function Get-InputText([string]$Screen) {
    # What stands in Claude Code's input line on a screen read with `herdr agent read`: the lines
    # between the last two rules, from the prompt sign on. $null when the screen shows no input line.
    $lines = @($Screen -split "`r?`n")
    $rules = @(0..($lines.Count - 1) | Where-Object { $lines[$_].Trim() -match "^$([char]0x2500){10,}" })
    if ($rules.Count -lt 2) { return $null }
    $first = $rules[-2] + 1
    $last = $rules[-1] - 1
    if ($last -lt $first -or -not $lines[$first].TrimStart().StartsWith([string][char]0x276F)) { return $null }
    return (($lines[$first..$last] -join "`n").TrimStart().Substring(1)).Trim()
}

function Test-OwnText([string]$Shown, [string]$Sent) {
    # Is what stands in the input line the text we sent, and nothing else? Claude Code shows a long
    # text as "[Pasted text #1 +12 lines]": then the number of lines has to be ours. Anything we did
    # not send (a word somebody typed before or after it, a suggestion) makes it not ours.
    $bare = { param($t) [regex]::Replace("$t", '\s+', '') }
    $ours = & $bare $Sent
    $newlines = [regex]::Matches($Sent.Replace("`r`n", "`n"), "`n").Count
    $marks = [regex]::Matches($Shown, '\[Pasted text #\d+(?: \+(\d+) lines?)?\]')
    if ($marks.Count -gt 1) { return $false }
    foreach ($m in $marks) {
        $n = if ($m.Groups[1].Success) { [int]$m.Groups[1].Value } else { 0 }
        if ([Math]::Abs($n - $newlines) -gt 1) { return $false }
        $Shown = $Shown.Remove($m.Index, $m.Length)
    }
    $rest = & $bare $Shown
    if ($marks.Count -eq 1) { return ($rest -eq "") }
    return ($rest.Length -ge 20 -and $ours.Contains($rest))
}

function Confirm-Prompt {
    # After `herdr agent prompt`: does the agent really begin? herdr can accept a text that then
    # stands in the input line, not sent (impl-mine-3 and impl-mine-4, 2026-12-25). Then Enter is
    # pressed, once, and only when nothing but our own text stands there.
    # Returns @{ started; pressed; why }.
    param([string]$Agent, [string]$Sent, [string]$Machine = "", [int]$WaitSec = 12)
    $pressed = $false
    while ($true) {
        $status = ""
        $deadline = (Get-Date).AddSeconds($WaitSec)
        do {
            $r = Invoke-HerdrCli @("agent", "get", $Agent) -Machine $Machine
            if ($r.ok -and $r.json -and $r.json.result) { $status = "$($r.json.result.agent.agent_status)" }
            if ($status -in "working", "blocked", "done") { return @{ started = $true; pressed = $pressed; why = "" } }
            Start-Sleep -Milliseconds 500
        } while ((Get-Date) -lt $deadline)
        $r = Invoke-HerdrCli @("agent", "read", $Agent, "--source", "visible") -Machine $Machine
        $shown = if ($r.ok) { Get-InputText $r.text } else { $null }
        if ($pressed) { $why = "Enter was pressed once more and it still does not work" }
        elseif ($null -eq $shown) { $why = "its input line cannot be read, so Enter was not pressed" }
        elseif ($shown -eq "") { $why = "its input line is empty" }
        elseif (-not (Test-OwnText $shown $Sent)) { $why = "something else than this text stands in its input line, so Enter was not pressed" }
        else { $why = "" }
        if ($why) { return @{ started = $false; pressed = $pressed; why = "$why (status: $status)" } }
        $r = Invoke-HerdrCli @("agent", "send-keys", $Agent, "enter") -Machine $Machine
        if (-not $r.ok) { return @{ started = $false; pressed = $false; why = "herdr did not take the Enter: $($r.text)" } }
        $pressed = $true
    }
}
