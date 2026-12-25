# Turns on this PC, shared by every worktree of the clone (2026-12-25: eight panes built and landed
# at once; two full test runs side by side took 621 s, and at 00:54 the memory ran out).
#
#   build   compiling the game's own crate: one at a time, and only once enough memory is free;
#           a second one beside it when there is memory for both.
#           scripts\cargo.ps1 takes it for a pane's cargo command, check.ps1 for its own.
#   tests   a full run of the gate: one at a time. check.ps1 and push.ps1 take it by themselves.
#
# A run with the tests turn takes the build turn only while it compiles, so others can build while
# its tests run. Never the other way round, or two could wait for each other.
# Whoever takes a turn goes below normal priority, with everything it starts (2026-12-25, 08:30: a
# landing's tests at normal priority had all twelve threads, and a small command of another pane
# took 97 s). All of them, or the one that steps down waits for the others: 862 s for 389.
# While the user rides, nobody gets a new turn, and what holds one goes on at the lowest priority
# until the game has ended. While anybody holds a turn, the programs that panes started by hand get
# the lowest priority, so that builds and landings go first (scripts\gate-watch.ps1). By hand:
#
#   powershell -NoProfile -File scripts\gate-lock.ps1 -Show     who has which turn, who waits
#
# Where: <the clone's .git>\gate\, never committed.
#   <turn>.txt, build-2.txt       whoever holds this file open for writing has the turn
#   <turn>-wait-<time>-<pid>.txt  one per waiting run; the oldest goes next (one that
#                                 begins with 0-, a landing about to compile, before the others)
# Both are open file handles, not files that somebody has to clean up: Windows closes a process's
# handles when it ends, however it ends, so a run that was killed frees the turn at once, and its
# ticket is deleted with it. What <turn>.txt says is only for reading; the handle is the lock.
param([switch]$Show)

$script:GateHeld = @{}     # turn -> the open file
$script:Light = $null      # is this folder on the libraries without debug information
$script:GateWhy = ""     # why the lock file did not open the last time

function Get-GateDir {
    $common = "$(git rev-parse --path-format=absolute --git-common-dir)".Trim()
    return (Join-Path ([System.IO.Path]::GetFullPath($common)) "gate")
}

function Read-GateFile([string]$Path) {
    # The text of a file another run holds open; "" when it is gone or empty.
    try {
        $share = [System.IO.FileShare]"ReadWrite, Delete"
        $f = New-Object System.IO.FileStream($Path, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, $share)
        try { return (New-Object System.IO.StreamReader($f)).ReadToEnd().Trim() } finally { $f.Dispose() }
    } catch { return "" }
}

function Write-GateFile($Stream, [string]$Text) {
    $bytes = [System.Text.Encoding]::UTF8.GetBytes($Text)
    $Stream.SetLength(0)
    $Stream.Write($bytes, 0, $bytes.Length)
    $Stream.Flush()
}

function Open-GateLock([string]$Dir, [string]$Turn) {
    # The handle, or $null while another run has it. A second build only on top of plenty of memory:
    # the first may not have taken its own yet.
    $lock = Open-GateFile (Join-Path $Dir "$Turn.txt")
    if (-not $lock -and $Turn -eq "build" -and (Get-FreeCommitGB) -ge (Get-Limit "SecondFreeGB")) {
        $lock = Open-GateFile (Join-Path $Dir "build-2.txt")
    }
    return $lock
}

function Open-GateFile([string]$Path) {
    try {
        return New-Object System.IO.FileStream($Path, [System.IO.FileMode]::OpenOrCreate,
            [System.IO.FileAccess]::ReadWrite, [System.IO.FileShare]::Read)
    } catch {
        # Nearly always the run that has it; for a moment also a virus scanner. The caller asks again.
        $script:GateWhy = "$($_.Exception.GetBaseException().Message)"
        return $null
    }
}

$script:SteppedDown = $false
function Set-StepDown([bool]$Down) {
    # This process below normal, and what it starts from now on; back again only if this did it.
    $me = [System.Diagnostics.Process]::GetCurrentProcess()
    if ($Down -and "$($me.PriorityClass)" -eq "Normal") { $me.PriorityClass = "BelowNormal"; $script:SteppedDown = $true }
    elseif (-not $Down -and $script:SteppedDown) {
        $script:SteppedDown = $false
        if ("$($me.PriorityClass)" -eq "BelowNormal") { $me.PriorityClass = "Normal" }
    }
}

function Test-GateHeld([string]$Path, [int]$Tries = 3) {
    # Reading only, and refusing to share with a writer's handle: looking never takes the turn.
    foreach ($try in 1..$Tries) {
        if (-not (Test-Path $Path)) { return $false }
        try {
            (New-Object System.IO.FileStream($Path, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read,
                [System.IO.FileShare]::Read)).Dispose()
            return $false
        } catch { if ($try -lt $Tries) { Start-Sleep -Milliseconds 200 } }
    }
    return $true
}

$script:NotRiding = @{}    # process id -> start: the panes' hidden games, already looked at
function Get-Rider {
    # The process ids of the user's own game; nothing when nobody rides. It is minecart.exe, or the
    # copy the shortcuts start (scripts\play.ps1: target\play\minecart-<n>.exe), without --hidden.
    # The app's test programs are called minecart-<16 letters and digits>.exe: not a game.
    foreach ($p in [System.Diagnostics.Process]::GetProcesses()) {
        if ($p.ProcessName -notmatch '^minecart(-\d{1,3})?$') { continue }
        $start = try { $p.StartTime.Ticks } catch { 0 }
        if ($start -and $script:NotRiding[$p.Id] -eq $start) { continue }
        $row = Get-CimInstance Win32_Process -Filter "ProcessId = $($p.Id)" -Property ProcessId, CommandLine -ErrorAction SilentlyContinue
        if (-not $row) { continue }
        # A command line that cannot be read is not a pane's.
        if ("$($row.CommandLine)" -match '(^|\s)--hidden(\s|$)') { $script:NotRiding[$p.Id] = $start } else { $p.Id }
    }
}

$script:WatchAt = [DateTime]::MinValue
function Start-GateWatch([string]$Dir) {
    # One scripts\gate-watch.ps1 for all worktrees, started by whoever is here when none runs. Through
    # Windows' own service, not as a child: it must outlive this run, or what it slowed stays slow.
    # Always the one of the clone's own folder, where main is: not every worktree has the newest.
    if (((Get-Date) - $script:WatchAt).TotalSeconds -lt 20) { return }
    $script:WatchAt = Get-Date
    if (Test-GateHeld (Join-Path $Dir "watch.txt") 1) { return }
    $watch = Join-Path (Split-Path -Parent (Split-Path -Parent $Dir)) "scripts\gate-watch.ps1"
    if (-not (Test-Path $watch)) { $watch = "$PSScriptRoot\gate-watch.ps1" }
    try {
        $hidden = New-CimInstance -ClassName Win32_ProcessStartup -ClientOnly -Property @{ ShowWindow = [uint16]0; PriorityClass = [uint32]128 }
        $line = "powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -WindowStyle Hidden -File `"$watch`" -Dir `"$Dir`""
        $r = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{
            CommandLine = $line; CurrentDirectory = $Dir; ProcessStartupInformation = $hidden }
        if ($r.ReturnValue -ne 0) { throw "error $($r.ReturnValue)" }
    } catch { Write-Host "gate: gate-watch.ps1 did not start ($_): this run would not step back for the user's game" -ForegroundColor Yellow }
}

function Get-GateTickets([string]$Dir, [string]$Turn) {
    # The waiting runs, oldest first (the name starts with the time).
    return @(Get-ChildItem $Dir -Filter "$Turn-wait-*.txt" -ErrorAction SilentlyContinue | Sort-Object Name)
}

function Enter-Gate([string]$What, [string]$Turn = "tests", [switch]$First) {
    # Waits for the turn and takes it. $true if it had to wait (main may have moved meanwhile).
    if ($script:GateHeld[$Turn]) { return $false }
    $dir = Get-GateDir
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $who = Split-Path -Leaf "$(git rev-parse --show-toplevel)".Trim()
    # Whoever has the tests turn compiles next: every landing waits for that run. ("0-" sorts first.)
    $front = if ($First) { "0-" } else { "" }
    $name = "$Turn-wait-$front{0:yyyyMMdd-HHmmss-fffffff}-{1}.txt" -f [DateTime]::UtcNow, $PID
    $ticket = New-Object System.IO.FileStream((Join-Path $dir $name), [System.IO.FileMode]::CreateNew,
        [System.IO.FileAccess]::ReadWrite, [System.IO.FileShare]"Read, Delete", 4096, [System.IO.FileOptions]::DeleteOnClose)
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $said = ""
    $saidAt = 0
    $waited = $false
    try {
        Write-GateFile $ticket "$who, $What, waiting since $(Get-Date -Format 'HH:mm:ss') (process $PID)"
        while ($true) {
            Start-GateWatch $dir
            $riding = @(Get-Rider).Count -gt 0
            $before = @(Get-GateTickets $dir $Turn | Where-Object { [string]::CompareOrdinal($_.Name, $name) -lt 0 })
            if ($before.Count -eq 0 -and -not $riding) {
                $lock = Open-GateLock $dir $Turn
                if ($lock) { $script:GateHeld[$Turn] = $lock; break }
            }
            if (-not $waited) { $waited = $true; Start-Sleep -Milliseconds 300; continue }
            $holder = @($Turn, "$Turn-2" | ForEach-Object { Read-GateFile (Join-Path $dir "$_.txt") } | Where-Object { $_ }) -join "; "
            $now = "$holder|$($before.Count)|$riding"
            if ($now -ne $said -or $sw.Elapsed.TotalMinutes - $saidAt -ge 10) {
                $said = $now
                $saidAt = $sw.Elapsed.TotalMinutes
                $line = "gate: waiting for the $Turn turn, $($before.Count) before this one; $(if ($riding) { 'THE USER IS RIDING, no new turns until the game has ended; ' })running: $(if ($holder) { $holder } elseif ($riding) { 'nobody' } elseif ($before.Count -gt 0) { 'the next one, starting' } else { "nobody known; $Turn.txt does not open: $($script:GateWhy)" })"
                Write-Host $line -ForegroundColor Yellow
            }
            Start-Sleep -Milliseconds 2000
        }
        Write-GateFile $script:GateHeld[$Turn] "$who, $What, since $(Get-Date -Format 'HH:mm:ss') (process $PID)"
    } finally { $ticket.Dispose() }
    Set-StepDown $true
    if ($waited) { Write-Host ("gate: the $Turn turn is here after {0:n0} s" -f $sw.Elapsed.TotalSeconds) -ForegroundColor Green }
    return $waited
}

function Exit-Gate([string]$Turn = "") {
    # Gives one turn back, or all of them, and with all of them the priority.
    foreach ($t in @($script:GateHeld.Keys)) {
        if ($Turn -and $t -ne $Turn) { continue }
        $lock = $script:GateHeld[$t]
        $script:GateHeld.Remove($t)
        try { $lock.SetLength(0) } catch { }
        $lock.Dispose()
    }
    if (-not $Turn) { Set-StepDown $false }
}

# What a build of the game's crate needs (measured: notes\rounds\env-gate.md). A line in
# <the clone's .git>\gate\limits.txt, for example "BuildFreeGB 8", wins over these and reaches the
# runs that already wait: on 2026-12-25 a limit set too high held the queue for half an hour,
# because every waiting run kept the number it had started with.
# A build claims 2.9 GB at most, compiling every test 3.3. A folder still on the libraries with debug
# information (before 2026-12-25) claims 6.5 and more: it gets the old limits, and no second place.
$script:Limits = @{ BuildJobs = 4; BuildFreeGB = 5; SecondFreeGB = 7 }
$script:OldLimits = @{ BuildJobs = 4; BuildFreeGB = 10; SecondFreeGB = 99 }

function Test-LightLibs {
    $toml = Join-Path "$(git rev-parse --show-toplevel)".Trim() "Cargo.toml"
    return ((Test-Path $toml) -and (Get-Content $toml -Raw) -match '(?ms)^\[profile\.dev\.package\."\*"\][^\[]*^debug = false')
}

function Get-Limit([string]$Name) {
    if ($null -eq $script:Light) { $script:Light = Test-LightLibs }
    if (-not $script:Light) { return $script:OldLimits[$Name] }
    $m = [regex]::Match((Read-GateFile (Join-Path (Get-GateDir) "limits.txt")), "(?m)^$Name (\d+)")
    if ($m.Success) { return [int]$m.Groups[1].Value }
    return $script:Limits[$Name]
}

function Get-FreeCommitGB {
    # What Windows can still promise to programs: memory and page file together. When it is gone,
    # rustc dies with "out of memory" however much of the memory itself is unused.
    return [math]::Round((Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory / 1MB, 1)
}

function Enter-Build([string]$What, [switch]$Landing) {
    # The build turn, then the memory, then the limit on cargo's jobs (for this process's cargo).
    # Who waits two minutes for memory gives the turn back and queues again, so that one run never
    # holds up all the others. A ride that begins meanwhile takes the turn back at once.
    $jobs = Get-Limit "BuildJobs"
    if (-not $env:CARGO_BUILD_JOBS -or [int]$env:CARGO_BUILD_JOBS -gt $jobs) { $env:CARGO_BUILD_JOBS = "$jobs" }
    $first = $Landing -or $script:GateHeld.ContainsKey("tests")
    $who = Split-Path -Leaf "$(git rev-parse --show-toplevel)".Trim()
    $saidAt = [DateTime]::MinValue
    while ($true) {
        [void](Enter-Gate $What "build" -First:$first)
        $since = Get-Date
        $said = $false
        while (($free = Get-FreeCommitGB) -lt ($need = Get-Limit "BuildFreeGB") -and ((Get-Date) - $since).TotalSeconds -lt 120) {
            if (@(Get-Rider).Count -gt 0) { break }
            if (-not $said) {
                $said = $true
                Write-GateFile $script:GateHeld["build"] "$who, $What, WAITING FOR MEMORY ($free GB free, $need needed) since $(Get-Date -Format 'HH:mm:ss') (process $PID)"
            }
            if (((Get-Date) - $saidAt).TotalMinutes -ge 5) {
                $saidAt = Get-Date
                $big = Get-Process | Sort-Object PagedMemorySize64 -Descending | Select-Object -First 4 |
                    ForEach-Object { "{0} {1:n1}" -f $_.Name, ($_.PagedMemorySize64 / 1GB) }
                Write-Host "gate: waiting for memory: $free GB free, $need needed; the largest: $($big -join ', ')" -ForegroundColor Yellow
            }
            Start-Sleep -Seconds 3
        }
        if ($free -ge $need -and @(Get-Rider).Count -eq 0) { break }
        Exit-Gate "build"
        if (@(Get-Rider).Count -eq 0) { $first = $false }
        Start-Sleep -Seconds 5
    }
    if ($said) { Write-GateFile $script:GateHeld["build"] "$who, $What, since $(Get-Date -Format 'HH:mm:ss') (process $PID)" }
    if ($script:Light) {
        . "$PSScriptRoot\shared-libs.ps1"
        Copy-SharedLibs
    }
}

if ($Show) {
    Set-Location (Split-Path -Parent $PSScriptRoot)
    $dir = Get-GateDir
    $riding = @(Get-Rider).Count -gt 0
    if ($riding) { Write-Host "gate: THE USER IS RIDING: no new turns until the game has ended" }
    $slow = @((Read-GateFile (Join-Path $dir "slowed.txt")) -split "\n" | Where-Object { $_ }).Count
    if ($slow) { Write-Host "gate: $slow programs are at the lowest priority until $(if ($riding) { 'then' } else { 'nobody holds a turn: those started by hand' })" }
    foreach ($turn in "build", "build-2", "tests") {
        $file = Join-Path $dir "$turn.txt"
        $free = -not (Test-GateHeld $file)
        Write-Host "gate: ${turn}: $(if ($free) { 'free' } else { Read-GateFile $file })"
        Get-GateTickets $dir $turn | ForEach-Object { Write-Host "gate:   next: $(Read-GateFile $_.FullName)" }
    }
    Write-Host "gate: memory: $(Get-FreeCommitGB) GB free"
}
