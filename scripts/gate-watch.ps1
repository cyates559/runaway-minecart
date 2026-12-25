# While the user rides, the panes' programs step back (2026-12-25: fourteen panes at work, and the
# user may sit down any time). Nobody starts this by hand: whoever takes a turn or waits for one
# (scripts\gate-lock.ps1) starts it, hidden, and one runs at a time for all worktrees. It ends by
# itself ten minutes after the last run was at the gate, when nobody rides and nothing is slowed.
#
# While the user's game runs (Get-Rider in gate-lock.ps1 says which program that is), these get the
# lowest priority, each with everything it started:
#   - the runs that hold a turn;
#   - every program under <the clone>*\target: the counting and picture programs of the panes.
# Never the game itself. When it has ended, each gets back the priority it had. Nothing is stopped.
#
# What is slowed stands in <the clone's .git>\gate\slowed.txt before it is slowed (process, its
# start, its priority before). So when this script is killed, the next one puts everything back.
# It runs at high priority and asks Windows itself for the processes: with the PC full, a first
# version at normal priority noticed the game after three seconds and took ten to put things back.
param([Parameter(Mandatory = $true)][string]$Dir)
$ErrorActionPreference = "Stop"
. "$PSScriptRoot\gate-lock.ps1"

$slowedFile = Join-Path $Dir "slowed.txt"
$programs = (Split-Path -Parent (Split-Path -Parent $Dir)) + "*\target\*"
$slowed = @{}      # process id -> its start and the priority it had

$me = $null
foreach ($try in 1..5) {
    $me = Open-GateFile (Join-Path $Dir "watch.txt")
    if ($me) { break }
    Start-Sleep -Milliseconds 200
}
if (-not $me) { exit 0 }     # another one runs
Write-GateFile $me "process $PID"

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

public class Proc { public int Id, Parent; public long Start; public uint Class; public string Path = ""; }

public static class Procs {
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    struct Entry { public uint Size, Usage, Id; public IntPtr Heap; public uint Module, Threads, Parent; public int Base; public uint Flags;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 260)] public string Name; }
    [DllImport("kernel32.dll")] static extern IntPtr CreateToolhelp32Snapshot(uint flags, uint id);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern bool Process32FirstW(IntPtr s, ref Entry e);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern bool Process32NextW(IntPtr s, ref Entry e);
    [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(uint access, bool inherit, uint id);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    [DllImport("kernel32.dll")] static extern bool GetProcessTimes(IntPtr h, out long start, out long end, out long kernel, out long user);
    [DllImport("kernel32.dll")] static extern uint GetPriorityClass(IntPtr h);
    [DllImport("kernel32.dll")] static extern bool SetPriorityClass(IntPtr h, uint c);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern bool QueryFullProcessImageNameW(IntPtr h, uint f, StringBuilder s, ref uint n);

    // Every process that may be looked at, oldest first.
    public static Proc[] All() {
        var all = new List<Proc>();
        IntPtr snap = CreateToolhelp32Snapshot(2, 0);
        var e = new Entry(); e.Size = (uint)Marshal.SizeOf(typeof(Entry));
        for (bool more = Process32FirstW(snap, ref e); more; more = Process32NextW(snap, ref e)) {
            IntPtr h = OpenProcess(0x1000, false, e.Id);
            if (h == IntPtr.Zero) continue;
            long start, a, b, c;
            if (GetProcessTimes(h, out start, out a, out b, out c)) {
                var path = new StringBuilder(1024); uint n = 1024;
                QueryFullProcessImageNameW(h, 0, path, ref n);
                all.Add(new Proc { Id = (int)e.Id, Parent = (int)e.Parent, Start = start, Class = GetPriorityClass(h), Path = path.ToString() });
            }
            CloseHandle(h);
        }
        CloseHandle(snap);
        all.Sort((x, y) => x.Start.CompareTo(y.Start));
        return all.ToArray();
    }

    // Only when it is still the same process and still has the priority "from" (0: whatever it has).
    public static void Set(int id, long start, uint from, uint to) {
        IntPtr h = OpenProcess(0x1200, false, (uint)id);
        if (h == IntPtr.Zero) return;
        long s, a, b, c;
        if (GetProcessTimes(h, out s, out a, out b, out c) && s == start && (from == 0 || GetPriorityClass(h) == from)) SetPriorityClass(h, to);
        CloseHandle(h);
    }
}
'@
$idle = 0x40

function Get-Tree($All, [int[]]$Roots) {
    # The roots and everything below them, by process id. $All is oldest first, so parents come
    # before their children; a process older than its "parent" only has a used number.
    $born = @{}
    foreach ($p in $All) {
        if ($Roots -contains $p.Id -or ($born.ContainsKey($p.Parent) -and $born[$p.Parent] -le $p.Start)) { $born[$p.Id] = $p.Start }
    }
    return $born
}

function Add-Slowed($P, [uint32]$Was) {
    [System.IO.File]::AppendAllText($slowedFile, "$($P.Id) $($P.Start) $Was`r`n")
    $slowed[$P.Id] = @{ Start = $P.Start; Was = $Was }
}

function Find-Inherited($All, [hashtable]$Except) {
    # What a slowed process started is slow from its birth: it gets back what its parent had.
    $found = 0
    foreach ($p in $All) {
        $parent = $slowed[$p.Parent]
        if (-not $parent -or $p.Class -ne $idle -or $p.Start -lt $parent.Start -or $Except.ContainsKey($p.Id)) { continue }
        if ($slowed[$p.Id] -and $slowed[$p.Id].Start -eq $p.Start) { continue }
        Add-Slowed $p $parent.Was
        $found++
    }
    return $found
}

function Invoke-Slow([int[]]$Riders) {
    $all = [Procs]::All()
    $game = Get-Tree $all $Riders
    [void](Find-Inherited $all $game)
    $roots = @(foreach ($turn in "build", "build-2", "tests") {
        $file = Join-Path $Dir "$turn.txt"
        if ((Test-GateHeld $file 1) -and (Read-GateFile $file) -match '\(process (\d+)\)') { [int]$Matches[1] }
    })
    $roots += @(foreach ($p in $all) { if ($p.Path -like $programs) { $p.Id } })
    $tree = Get-Tree $all $roots
    $new = @(foreach ($p in $all) {
        if (-not $tree.ContainsKey($p.Id) -or $game.ContainsKey($p.Id) -or $p.Id -eq $PID -or $p.Class -eq $idle -or $p.Class -eq 0) { continue }
        if (-not ($slowed[$p.Id] -and $slowed[$p.Id].Start -eq $p.Start)) { Add-Slowed $p $p.Class }
        $p
    })
    foreach ($p in $new) { [Procs]::Set($p.Id, $p.Start, 0, $idle) }
}

function Invoke-Restore {
    # Again until nothing new turns up: a process may start another one while this goes on.
    foreach ($pass in 1..10) {
        $new = Find-Inherited ([Procs]::All()) @{}
        foreach ($id in $slowed.Keys) { [Procs]::Set($id, $slowed[$id].Start, $idle, $slowed[$id].Was) }
        if ($pass -gt 1 -and $new -eq 0) { break }
    }
    $slowed.Clear()
    Remove-Item $slowedFile -ErrorAction SilentlyContinue
}

if (Test-Path $slowedFile) {
    # Left by one that was killed.
    foreach ($line in [System.IO.File]::ReadAllLines($slowedFile)) {
        if ($line -match '^(\d+) (\d+) (\d+)$') { $slowed[[int]$Matches[1]] = @{ Start = [long]$Matches[2]; Was = [uint32]$Matches[3] } }
    }
}

$passes = 0
$slowAt = [DateTime]::MinValue
$quietSince = Get-Date
while ($true) {
    try {
        $riders = @(Get-Rider)
        if ($riders.Count -gt 0) {
            $quietSince = Get-Date
            # Three looks in a row, for what was being started just then; after that a slowed run's
            # new processes are slow from birth, and only what is started elsewhere is still to find.
            if ($passes -lt 3 -or ((Get-Date) - $slowAt).TotalSeconds -ge 10) {
                Invoke-Slow $riders
                $passes++
                $slowAt = Get-Date
            }
        } else {
            $passes = 0
            if ($slowed.Count -gt 0 -or (Test-Path $slowedFile)) { Invoke-Restore }
            $busy = @("build", "build-2", "tests" | Where-Object {
                (Test-GateHeld (Join-Path $Dir "$_.txt") 1) -or @(Get-GateTickets $Dir $_).Count -gt 0 })
            if ($busy.Count -gt 0) { $quietSince = Get-Date }
            if (((Get-Date) - $quietSince).TotalSeconds -ge 600) { break }
        }
    } catch {
        [System.IO.File]::WriteAllText((Join-Path $Dir "watch-error.txt"), "$(Get-Date -Format 's') $_ $($_.ScriptStackTrace)")
    }
    Start-Sleep -Milliseconds 1000
}
$me.Dispose()
