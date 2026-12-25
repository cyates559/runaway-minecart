# The libraries (Bevy and all the others, everything but our own crates) are compiled once and
# copied to each worktree's build folder: compiling them takes 15 minutes a worktree.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts/shared-libs.ps1
#       takes the published set into this worktree's build folder now (under a minute): right after
#       a rebase that changed the libraries, before the next build.
#
#   scripts\gate-lock.ps1 (Enter-Build) calls Copy-SharedLibs before every build in a turn: a
#   worktree that has not taken the published set yet copies what it lacks, then notes that in
#   target\libs-taken.txt. After that it costs nothing.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\shared-libs.ps1 -Publish
#       after a change of Bevy, the toolchain or the libraries' profile in Cargo.toml: hands on
#       what the game, its tests and clippy use in THIS folder, building what is missing.
#
# The published set lies in the build folder of the clone's main folder (X:\Games\minecart\target);
# target\libs.txt there names its folders, target\debug\build\<package>\<hash>. A hash stands for
# one version, profile and set of features, so sets lie side by side and cargo takes the one it
# wants. A copy is made under another name and renamed when whole. Times are kept: cargo asks them.
param([switch]$Publish)

function Get-MainTarget {
    $common = "$(git rev-parse --path-format=absolute --git-common-dir)".Trim()
    return (Join-Path (Split-Path -Parent ([System.IO.Path]::GetFullPath($common))) "target")
}

function Copy-LibFolders([string]$FromTarget, [string]$ToTarget, [string[]]$Folders) {
    # Returns how many were copied.
    $n = 0
    foreach ($rel in $Folders) {
        $from = Join-Path $FromTarget $rel
        $to = Join-Path $ToTarget $rel
        if (-not [System.IO.Directory]::Exists($from)) { continue }
        if ([System.IO.Directory]::Exists($to)) {
            # Cargo makes the folders of a whole build before it fills them: one without a file is missing.
            if ([System.IO.Directory]::GetFiles($to, "*", "AllDirectories").Length -gt 0) { continue }
            [System.IO.Directory]::Delete($to, $true)
        }
        $part = "$to.part-$PID"
        foreach ($d in @($from) + @([System.IO.Directory]::GetDirectories($from, "*", "AllDirectories"))) {
            [void][System.IO.Directory]::CreateDirectory($part + $d.Substring($from.Length))
        }
        foreach ($f in [System.IO.Directory]::GetFiles($from, "*", "AllDirectories")) {
            [System.IO.File]::Copy($f, $part + $f.Substring($from.Length))
        }
        [System.IO.Directory]::Move($part, $to)
        $n++
    }
    return $n
}

function Copy-SharedLibs([switch]$Say) {
    $main = Get-MainTarget
    $mine = Join-Path "$(git rev-parse --show-toplevel)".Trim().Replace('/', '\') "target"
    $list = Join-Path $main "libs.txt"
    if ($env:CARGO_TARGET_DIR -or $mine -ieq $main -or -not (Test-Path $list)) { return }
    $text = [System.IO.File]::ReadAllText($list)
    $taken = Join-Path $mine "libs-taken.txt"
    if ((Test-Path $taken) -and [System.IO.File]::ReadAllText($taken) -eq $text) {
        if ($Say) { Write-Host "gate: this folder has the finished libraries already" }
        return
    }
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    try {
        $n = Copy-LibFolders $main $mine @($text -split "`n" | Where-Object { $_ })
        [System.IO.File]::WriteAllText($taken, $text)
        Write-Host ("gate: took {0} finished libraries from {1} ({2:n0} s)" -f $n, $main, $sw.Elapsed.TotalSeconds) -ForegroundColor Green
    } catch {
        # Cargo compiles what is missing.
        Write-Host "gate: could not take the finished libraries: $($_.Exception.GetBaseException().Message)" -ForegroundColor Yellow
    }
}

if ($Publish) {
    Set-Location (Split-Path -Parent $PSScriptRoot)
    $main = Get-MainTarget
    $mine = Join-Path (Get-Location).Path "target"
    # What the three commands of the gate use now, asked of cargo itself. Our own crates are refused
    # (refuse-own-crates.cmd), so this never compiles the game and needs no turn.
    $used = New-Object 'System.Collections.Generic.SortedSet[string]'
    $env:RUSTC_WORKSPACE_WRAPPER = Join-Path $PSScriptRoot "refuse-own-crates.cmd"
    try {
        foreach ($cmd in "build -p minecart", "build --workspace --all-targets", "check --workspace --all-targets") {
            Write-Host "shared-libs: the libraries of: cargo $cmd"
            $said = (@(cmd /c "cargo $cmd --keep-going --message-format=json 2>nul") -join "`n").Replace('\\', '\')
            $bad = @([regex]::Matches($said, '"reason":"compiler-message","package_id":"registry[^"]*[#/]([^"]+)"[^\n]*"level":"error"') | ForEach-Object { $_.Groups[1].Value } | Select-Object -Unique)
            if (-not $said.Contains('"reason":"compiler-artifact"')) { Write-Host "shared-libs: cargo named nothing; nothing published" -ForegroundColor Red; exit 1 }
            if ($bad) { Write-Host "shared-libs: does not compile: $($bad -join ', '); nothing published" -ForegroundColor Red; exit 1 }
            foreach ($m in [regex]::Matches($said, '\\target\\(debug\\build\\([^\\"/]+)[\\/][0-9a-f]{16})[\\"]')) {
                if ($m.Groups[2].Value -notmatch '^minecart') { [void]$used.Add($m.Groups[1].Value.Replace('/', '\')) }
            }
        }
    } finally { $env:RUSTC_WORKSPACE_WRAPPER = $null }
    if ($used.Count -lt 100) { Write-Host "shared-libs: cargo named only $($used.Count) libraries; nothing published" -ForegroundColor Red; exit 1 }
    $n = if ($mine -ieq $main) { 0 } else { Copy-LibFolders $mine $main @($used) }
    $list = Join-Path $main "libs.txt"
    [System.IO.File]::WriteAllText("$list.part", (($used -join "`n") + "`n"))
    Move-Item "$list.part" $list -Force
    Write-Host "shared-libs: $($used.Count) libraries published in $main, $n of them copied" -ForegroundColor Green
}
elseif ($MyInvocation.InvocationName -ne ".") {
    Set-Location (Split-Path -Parent $PSScriptRoot)
    Copy-SharedLibs -Say
}
