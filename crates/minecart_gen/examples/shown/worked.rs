//! Seconds the processor worked: other programs on the PC do not count. (Windows; elsewhere the
//! seconds of the clock.)

/// For this thread, for the whole program, and the program's memory in MB.
#[cfg(windows)]
pub fn worked() -> (f64, f64, f64) {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentThread() -> isize;
        fn GetCurrentProcess() -> isize;
        fn GetThreadTimes(t: isize, a: *mut u64, b: *mut u64, k: *mut u64, u: *mut u64) -> i32;
        fn GetProcessTimes(p: isize, a: *mut u64, b: *mut u64, k: *mut u64, u: *mut u64) -> i32;
        fn K32GetProcessMemoryInfo(p: isize, m: *mut [usize; 9], size: u32) -> i32;
    }
    let (mut own, mut all, mut m) = ([0u64; 4], [0u64; 4], [0usize; 9]);
    let ([a, b, c, d], [e, f, g, h]) = (&mut own, &mut all);
    // SAFETY: each only writes into what it is handed, of the size it is told. (`m` is
    // `PROCESS_MEMORY_COUNTERS`: two numbers of 32 bits, then the most and the present memory.)
    unsafe {
        GetThreadTimes(GetCurrentThread(), a, b, c, d);
        GetProcessTimes(GetCurrentProcess(), e, f, g, h);
        K32GetProcessMemoryInfo(GetCurrentProcess(), &mut m, 72);
    }
    let seconds = |t: [u64; 4]| (t[2] + t[3]) as f64 / 1e7;
    (seconds(own), seconds(all), m[2] as f64 / 1e6)
}
#[cfg(not(windows))]
pub fn worked() -> (f64, f64, f64) {
    use std::sync::OnceLock;
    static SINCE: OnceLock<std::time::Instant> = OnceLock::new();
    let t = SINCE
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_secs_f64();
    (t, t, 0.0)
}
