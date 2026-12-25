# Every test of the workspace, side by side: the same tests, seeds and limits as
# `cargo test --workspace`, which runs the 26 test programs one after another, so that a program
# with one long test keeps the processor waiting. Called by scripts\check.ps1. By hand:
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\run-tests.ps1 [-Slots 10] [-Match <text>]
#
#   -Slots   how many tests at once   -Match   only the tests whose name contains this
#
# How: cargo builds the test programs and says where they are; each program lists its tests; every
# test runs in a process of its own, in its package's folder, as cargo does it. The longest go
# first; how long each took the last time is in <the clone's .git>\gate\test-times.txt, shared by
# every worktree (a test that is not in it goes first). It is only an order: nothing is left out for it.
# A test counts as passed only when its program says "1 passed" and ends with 0; the run fails
# when one test fails, when a program cannot list its tests, or when fewer ran than were listed.
# Tests marked #[ignore] are left out as cargo leaves them out. Doc tests: cargo runs them.
# The tests end with this script, also when it is killed. They run below normal
# priority, as everything in a turn does (gate-lock.ps1), so that small commands come first.
# Each full run adds a line to <the clone's .git>\gate\test-runs.txt (how long, how much processor
# time: more of it is more work; the same in a longer run, less of the processor) and leaves the
# processor time of every test, the dearest first, in test-cpu.txt beside it.
# By hand it takes the build turn while cargo compiles; check.ps1 has compiled already (-Compiled).
param([int]$Slots = 10, [string]$Match = "", [switch]$Compiled)
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
. "$PSScriptRoot\gate-lock.ps1"

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

public class TestJob {
    public string Exe, Dir, Package, Program, Name, Output = "";
    public double Expected = 1e9, Seconds, Cpu;
    public int Code = -1;
    public bool Passed;
}

public static class TestRunner {
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern IntPtr CreateJobObject(IntPtr a, string n);
    [DllImport("kernel32.dll")] static extern bool SetInformationJobObject(IntPtr j, int c, IntPtr i, uint l);
    [DllImport("kernel32.dll")] static extern bool AssignProcessToJobObject(IntPtr j, IntPtr p);
    [DllImport("kernel32.dll")] static extern bool QueryInformationJobObject(IntPtr j, int c, IntPtr i, uint l, IntPtr r);
    static IntPtr job = IntPtr.Zero;

    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);

    // The processor time of everything that ran in a job.
    static double CpuSeconds(IntPtr j) {
        IntPtr info = Marshal.AllocHGlobal(48);
        for (int i = 0; i < 48; i++) Marshal.WriteByte(info, i, 0);
        QueryInformationJobObject(j, 1, info, 48, IntPtr.Zero);
        long ticks = Marshal.ReadInt64(info, 0) + Marshal.ReadInt64(info, 8);
        Marshal.FreeHGlobal(info);
        return ticks / 1e7;
    }

    // A job that Windows ends with this process, with everything the tests themselves started.
    static void MakeJob() {
        if (job != IntPtr.Zero) return;
        job = CreateJobObject(IntPtr.Zero, null);
        int size = IntPtr.Size == 8 ? 144 : 112;
        IntPtr info = Marshal.AllocHGlobal(size);
        for (int i = 0; i < size; i++) Marshal.WriteByte(info, i, 0);
        Marshal.WriteInt32(info, 16, 0x2000); // LimitFlags: kill on job close
        SetInformationJobObject(job, 9, info, (uint)size);
        Marshal.FreeHGlobal(info);
    }

    public static string Capture(string exe, string args, string dir, string package, out int code) { double cpu; return Capture(exe, args, dir, package, out code, out cpu); }

    public static string Capture(string exe, string args, string dir, string package, out int code, out double cpu) {
        var psi = new ProcessStartInfo(exe, args);
        psi.UseShellExecute = false; psi.CreateNoWindow = true;
        psi.RedirectStandardOutput = true; psi.RedirectStandardError = true; psi.RedirectStandardInput = true;
        psi.StandardOutputEncoding = Encoding.UTF8; psi.StandardErrorEncoding = Encoding.UTF8;
        psi.WorkingDirectory = dir;
        psi.EnvironmentVariables["CARGO_MANIFEST_DIR"] = dir;
        psi.EnvironmentVariables["CARGO_PKG_NAME"] = package;
        using (var p = new Process()) {
            p.StartInfo = psi;
            var text = new StringBuilder();
            DataReceivedEventHandler add = (s, e) => { if (e.Data != null) lock (text) text.Append(e.Data).Append('\n'); };
            p.OutputDataReceived += add; p.ErrorDataReceived += add;
            p.Start();
            MakeJob(); AssignProcessToJobObject(job, p.Handle);
            // One of its own inside that, which adds up what the test and its children use.
            IntPtr own = CreateJobObject(IntPtr.Zero, null);
            AssignProcessToJobObject(own, p.Handle);
            p.StandardInput.Close();
            p.BeginOutputReadLine(); p.BeginErrorReadLine();
            p.WaitForExit();
            code = p.ExitCode;
            cpu = CpuSeconds(own);
            CloseHandle(own);
            return text.ToString();
        }
    }

    public static void RunAll(List<TestJob> jobs, int slots) {
        MakeJob();
        int next = -1;
        var threads = new List<Thread>();
        for (int i = 0; i < slots; i++) {
            var t = new Thread(() => {
                while (true) {
                    int k = Interlocked.Increment(ref next);
                    if (k >= jobs.Count) return;
                    var j = jobs[k];
                    var w = Stopwatch.StartNew();
                    try {
                        j.Output = Capture(j.Exe, "--exact \"" + j.Name + "\"", j.Dir, j.Package, out j.Code, out j.Cpu);
                    } catch (Exception e) { j.Output = "could not run: " + e.Message; }
                    j.Seconds = w.Elapsed.TotalSeconds;
                    j.Passed = j.Code == 0 && j.Output.Contains("test result: ok. 1 passed; 0 failed");
                }
            });
            t.IsBackground = true; t.Start(); threads.Add(t);
        }
        foreach (var t in threads) t.Join();
    }
}
'@

# --- the test programs, as cargo built them -------------------------------------------------
try {
    if (-not $Compiled) { Enter-Build "run-tests.ps1 $Match" }
    $said = @(& cargo test --workspace --no-run --message-format=json-render-diagnostics)
    if ($LASTEXITCODE -ne 0) { Write-Host "error: the tests did not compile"; exit 101 }
} finally { if (-not $Compiled) { Exit-Gate "build" } }
$programs = @($said | Where-Object { "$_".StartsWith('{"reason":"compiler-artifact"') -and "$_".Contains('"executable":"') } |
    ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.profile.test -and $_.executable })
if ($programs.Count -eq 0) { Write-Host "error: cargo named no test program"; exit 101 }

$timesFile = Join-Path (Get-GateDir) "test-times.txt"
$times = @{}
if (Test-Path $timesFile) {
    foreach ($line in Get-Content $timesFile) {
        $f = "$line" -split ' ', 2
        $v = 0.0
        if ($f.Count -eq 2 -and [double]::TryParse($f[0], [Globalization.NumberStyles]::Float, [Globalization.CultureInfo]::InvariantCulture, [ref]$v)) { $times[$f[1]] = $v }
    }
}

$jobs = New-Object 'System.Collections.Generic.List[TestJob]'
$ignored = 0
foreach ($p in $programs) {
    $dir = Split-Path -Parent $p.manifest_path
    $package = Split-Path -Leaf $dir
    $code = 0
    $all = [TestRunner]::Capture($p.executable, "--list --format terse", $dir, $package, [ref]$code)
    if ($code -ne 0) { Write-Host "error: test failed: $($p.executable) cannot list its tests:"; Write-Host $all; exit 101 }
    $skip = [TestRunner]::Capture($p.executable, "--list --format terse --ignored", $dir, $package, [ref]$code)
    if ($code -ne 0) { Write-Host "error: test failed: $($p.executable) cannot list its ignored tests:"; Write-Host $skip; exit 101 }
    $left = @{}
    foreach ($m in [regex]::Matches($skip, '(?m)^(.+): test\r?$')) { $left[$m.Groups[1].Value] = $true }
    foreach ($m in [regex]::Matches($all, '(?m)^(.+): test\r?$')) {
        $name = $m.Groups[1].Value
        if ($left[$name]) { $ignored++; continue }
        if ($Match -and -not $name.Contains($Match)) { continue }
        $j = New-Object TestJob
        $j.Exe = $p.executable; $j.Dir = $dir; $j.Package = $package; $j.Program = $p.target.name; $j.Name = $name
        $key = "$package/$($j.Program) $name"
        if ($times.ContainsKey($key)) { $j.Expected = $times[$key] }
        $jobs.Add($j)
    }
}
if ($jobs.Count -eq 0) { Write-Host "error: no test found"; exit 101 }
$jobs = [System.Collections.Generic.List[TestJob]]@($jobs | Sort-Object Expected -Descending)

# --- run them -------------------------------------------------------------------------------
Write-Host "running $($jobs.Count) tests of $($programs.Count) programs, $Slots at once"
$sw = [System.Diagnostics.Stopwatch]::StartNew()
[TestRunner]::RunAll($jobs, $Slots)
$failed = @($jobs | Where-Object { -not $_.Passed })
foreach ($j in ($jobs | Where-Object { $_.Passed } | Sort-Object Seconds -Descending)) {
    Write-Host ("test {0}/{1} {2} ... ok ({3:n1} s, {4:n1} of processor time)" -f $j.Package, $j.Program, $j.Name, $j.Seconds, $j.Cpu)
}
foreach ($j in $failed) {
    Write-Host "---- $($j.Package)/$($j.Program) $($j.Name) stdout ----"
    Write-Host $j.Output
}
$ok = $jobs.Count - $failed.Count
Write-Host ("test result: {0}. {1} passed; {2} failed; {3} ignored; finished in {4:n0} s" -f $(if ($failed) { "FAILED" } else { "ok" }), $ok, $failed.Count, $ignored, $sw.Elapsed.TotalSeconds)
if (-not $Match) {
    # How long and how much, for whoever wants to know why landings take what they take.
    $mine = "$([System.Diagnostics.Process]::GetCurrentProcess().PriorityClass)"
    $cpu = ($jobs | Measure-Object Cpu -Sum).Sum
    $line = "{0:yyyy-MM-dd HH:mm} {1:n0} s, {2:n0} s of processor time, {3} tests, {4} failed, {5} at once, {6}, {7}" -f (Get-Date), $sw.Elapsed.TotalSeconds, $cpu, $jobs.Count, $failed.Count, $Slots, $mine, (Split-Path -Leaf $root)
    $each = @($line) + @($jobs | Sort-Object Cpu -Descending | ForEach-Object { "{0,7:n1} {1}/{2} {3}" -f $_.Cpu, $_.Package, $_.Program, $_.Name })
    try {
        [System.IO.File]::AppendAllText((Join-Path (Get-GateDir) "test-runs.txt"), "$line`r`n")
        [System.IO.File]::WriteAllLines((Join-Path (Get-GateDir) "test-cpu.txt"), [string[]]$each)
    } catch { }
}
if ($failed) {
    $failed | ForEach-Object { Write-Host "error: test failed: $($_.Package)/$($_.Program) $($_.Name)" }
    exit 101
}

# What each took, for the order of the next run. A lost write costs nothing.
foreach ($j in $jobs) { $times["$($j.Package)/$($j.Program) $($j.Name)"] = $j.Seconds }
try {
    $lines = $times.GetEnumerator() | Sort-Object Value -Descending |
        ForEach-Object { $_.Value.ToString("0.0", [Globalization.CultureInfo]::InvariantCulture) + " " + $_.Key }
    [System.IO.File]::WriteAllLines($timesFile, [string[]]$lines)
} catch { }

if (-not $Match) {
    & cargo test --workspace --doc
    exit $LASTEXITCODE
}
exit 0
