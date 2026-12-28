//! Many hands: how the work on a place is shared out over the processor's cores.
//!
//! [`par_rows`] is what the digging and the drawing call for work that falls into rows. By itself
//! it takes every core at once, for the wait before a ride. On a thread of a [`Crew`] it lays the
//! rows open to the others of the crew instead: whoever has nothing nearer to do lends a hand.
//! So all of them work on the nearest place as long as it has work for them, what is over goes to
//! the next, and together they never take more of the processor than there are of them.
//!
//! What comes out never hangs on who did which row.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Instant;

/// How near a job is: the smallest first. [`GIVEN_UP`]: nobody needs it any more.
pub type Rank = u64;
pub const GIVEN_UP: Rank = u64::MAX;

thread_local! {
    static ALONE: Cell<bool> = const { Cell::new(false) };
    /// The crew this thread is of, and the job it is at.
    static AT: RefCell<Option<(Arc<Shared>, Arc<Job>)>> = const { RefCell::new(None) };
    /// Which of its crew this thread is.
    static NUMBER: Cell<usize> = const { Cell::new(0) };
    /// Since when this thread is at what it is at.
    static SINCE: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// Does `f` on this thread and no other: inside it [`par_rows`] shares nothing out.
pub fn alone<T>(f: impl FnOnce() -> T) -> T {
    struct Back(bool);
    impl Drop for Back {
        fn drop(&mut self) {
            ALONE.set(self.0);
        }
    }
    let _back = Back(ALONE.replace(true));
    f()
}

/// `f(i)` for `i` in `0..n`, in order: on every core, or by the crew this thread is of, or on
/// this thread alone ([`alone`]).
pub fn par_rows<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    if ALONE.get() {
        return (0..n).map(f).collect();
    }
    if let Some((crew, job)) = AT.with_borrow(Clone::clone) {
        return crew.rows(&job, n, f);
    }
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let next = AtomicUsize::new(0);
    let mut out: Vec<(usize, T)> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= n {
                            return mine;
                        }
                        mine.push((i, f(i)));
                    }
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    });
    out.sort_by_key(|(i, _)| *i);
    out.into_iter().map(|(_, t)| t).collect()
}

/// The thread was at this until now (at nothing: `None`), and is at something else from now on.
fn until_now(job: Option<&Job>) {
    let now = Instant::now();
    if let (Some(t), Some(job)) = (SINCE.replace(Some(now)), job) {
        let us = (now - t).as_micros() as u64;
        job.spent.fetch_add(us, Ordering::Relaxed);
    }
}

/// `f(k, part)` for every part of so many of `all`, each by one thread, as [`par_rows`] shares
/// them out.
pub fn by_parts<T: Send>(all: &mut [T], of: usize, f: impl Fn(usize, &mut [T]) + Sync) {
    let parts: Vec<Mutex<&mut [T]>> = all.chunks_mut(of).map(Mutex::new).collect();
    par_rows(parts.len(), |k| {
        f(k, &mut parts[k].lock().expect("a part is one thread's"));
    });
}

/// Something for a crew to do.
pub struct Job {
    rank: AtomicU64,
    begun: AtomicBool,
    /// Microseconds threads were at it, all together.
    spent: AtomicU64,
    run: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl Job {
    /// `run` keeps to itself whatever it unwinds with.
    pub fn new(rank: Rank, run: impl FnOnce() + Send + 'static) -> Arc<Self> {
        Arc::new(Self {
            rank: AtomicU64::new(rank),
            begun: AtomicBool::new(false),
            spent: AtomicU64::new(0),
            run: Mutex::new(Some(Box::new(run))),
        })
    }
    pub fn rank(&self) -> Rank {
        self.rank.load(Ordering::Relaxed)
    }
    /// The same as [`Crew::rank`], for the job itself.
    pub fn put(&self, rank: Rank) {
        self.rank.store(rank, Ordering::Relaxed);
    }
    pub fn begun(&self) -> bool {
        self.begun.load(Ordering::Relaxed)
    }
    /// Seconds the crew's threads were at it, all together.
    pub fn spent(&self) -> f64 {
        self.spent.load(Ordering::Relaxed) as f64 / 1e6
    }
}

/// What a job that was given up unwinds with, from between two rows of its work.
struct BrokenOff;

/// Whether what a job unwound with says that it was given up, and not that it failed.
pub fn broken_off(why: &(dyn Any + Send)) -> bool {
    why.is::<BrokenOff>()
}

/// Rows that lie open: on the stack of the thread they belong to.
struct Rows<'a> {
    next: AtomicUsize,
    n: usize,
    row: &'a (dyn Fn(usize) + Sync),
    /// What the first row that failed unwound with.
    broke: Mutex<Option<Box<dyn Any + Send>>>,
}

impl Rows<'_> {
    /// Takes one row and does it; false if none is left.
    fn one(&self, job: &Job) -> bool {
        let i = self.next.fetch_add(1, Ordering::Relaxed);
        if i >= self.n {
            return false;
        }
        let row = || {
            if job.rank() == GIVEN_UP {
                resume_unwind(Box::new(BrokenOff));
            }
            (self.row)(i);
        };
        if let Err(why) = catch_unwind(AssertUnwindSafe(row)) {
            self.next.store(self.n, Ordering::Relaxed);
            let mut broke = self.broke.lock().unwrap_or_else(|e| e.into_inner());
            broke.get_or_insert(why);
            return false;
        }
        true
    }
    fn left(&self) -> bool {
        self.next.load(Ordering::Relaxed) < self.n
    }
}

/// Open rows as the crew knows them.
struct Open {
    no: u64,
    job: Arc<Job>,
    rows: *const Rows<'static>,
    /// How many are at them besides their owner.
    inside: usize,
}

// SAFETY: `Rows` is shared between threads (its `row` is `Sync`), and the pointer is good for as
// long as the entry stands: see `Shared::rows`.
unsafe impl Send for Open {}

#[derive(Default)]
struct Floor {
    /// Asked for and not begun, the nearest first.
    asked: Vec<Arc<Job>>,
    open: Vec<Open>,
    no: u64,
    /// Threads that were started, and those of them at work now.
    started: usize,
    at_work: usize,
    /// Seconds all of them were at work, up to a moment.
    worked: f64,
    since: Option<Instant>,
    closed: bool,
}

impl Floor {
    fn count(&mut self, more: isize) {
        let now = Instant::now();
        if let Some(t) = self.since.replace(now) {
            self.worked += self.at_work as f64 * (now - t).as_secs_f64();
        }
        self.at_work = self.at_work.saturating_add_signed(more);
    }
    /// The nearest open rows that still have some left; of equals the last opened.
    fn nearest(&mut self) -> Option<&mut Open> {
        // SAFETY: the entry stands, so its owner has not left `Shared::rows`.
        let left = |o: &&mut Open| unsafe { (*o.rows).left() };
        let open = self.open.iter_mut().filter(left);
        open.min_by_key(|o| (o.job.rank(), u64::MAX - o.no))
    }
}

struct Shared {
    floor: Mutex<Floor>,
    /// Something new to do, or somebody has left some rows.
    news: Condvar,
    /// The ranks of the nearest open rows, and of the nearest thing to do at all, so that whoever
    /// is at something farther off can see it between two rows without asking for the floor.
    rows: AtomicU64,
    nearest: AtomicU64,
    /// How many may work at once.
    hands: AtomicUsize,
}

impl Shared {
    fn floor(&self) -> MutexGuard<'_, Floor> {
        // (No work is done while the floor is held, so nothing fails there.)
        self.floor.lock().expect("the crew's floor")
    }

    fn look(&self, floor: &mut Floor) {
        let rows = floor.nearest().map(|o| o.job.rank());
        let asked = floor.asked.first().map(|j| j.rank());
        let rows = rows.unwrap_or(GIVEN_UP);
        let near = rows.min(asked.unwrap_or(GIVEN_UP));
        self.rows.store(rows, Ordering::Relaxed);
        self.nearest.store(near, Ordering::Relaxed);
    }

    /// Lends a hand at open rows, no farther off than `most`, until none is left or something
    /// nearer is to be done; false if there are none. Who has a job of its own (`own`) only
    /// leaves them for nearer rows: another job it cannot begin.
    fn lend<'a>(&'a self, mut floor: MutexGuard<'a, Floor>, most: Rank, own: bool) -> bool {
        self.look(&mut floor);
        if self.off_duty() {
            return false;
        }
        let Some(open) = floor.nearest().filter(|o| o.job.rank() <= most) else {
            return false;
        };
        let nearer = if own { &self.rows } else { &self.nearest };
        open.inside += 1;
        let (no, rows, job) = (open.no, open.rows, open.job.clone());
        drop(floor);
        // SAFETY: counted as inside, and the owner does not leave before nobody is.
        let rows = unsafe { &*rows };
        let was = AT.with_borrow_mut(|at| {
            let (crew, own) = at.take().expect("one of the crew");
            *at = Some((crew, job.clone()));
            own
        });
        until_now(Some(&was));
        while !self.off_duty() && nearer.load(Ordering::Relaxed) >= job.rank() {
            if !rows.one(&job) {
                break;
            }
        }
        until_now(Some(&job));
        AT.with_borrow_mut(|at| at.as_mut().expect("one of the crew").1 = was);
        let mut floor = self.floor();
        let open = floor.open.iter_mut().find(|o| o.no == no);
        open.expect("open until all have left").inside -= 1;
        self.look(&mut floor);
        drop(floor);
        self.news.notify_all();
        true
    }

    /// Whether this thread is one more than may work now.
    fn off_duty(&self) -> bool {
        NUMBER.get() >= self.hands.load(Ordering::Relaxed)
    }

    fn rows<T: Send>(&self, job: &Arc<Job>, n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
        let slots: Vec<Mutex<Option<T>>> = (0..n).map(|_| Mutex::new(None)).collect();
        let row = |i: usize| {
            let t = f(i);
            *slots[i].lock().expect("a row's own slot") = Some(t);
        };
        let rows = Rows {
            next: AtomicUsize::new(0),
            n,
            row: &row,
            broke: Mutex::new(None),
        };
        /// Ends the program should anything unwind past open rows after all.
        struct Never;
        impl Drop for Never {
            fn drop(&mut self) {
                std::process::abort();
            }
        }
        let never = Never;
        // (One row is nobody else's.)
        let no = (n > 1).then(|| {
            let mut floor = self.floor();
            floor.no += 1;
            let no = floor.no;
            let rows: *const Rows = &rows;
            floor.open.push(Open {
                no,
                job: job.clone(),
                // SAFETY: only the lifetime changes. This function does not return, nor unwind,
                // before the entry is gone and nobody is inside: `Rows::one` catches whatever a
                // row does, and `never` sees to the rest.
                rows: unsafe { std::mem::transmute::<*const Rows<'_>, *const Rows<'static>>(rows) },
                inside: 0,
            });
            self.look(&mut floor);
            let idle = floor.at_work < floor.started;
            drop(floor);
            if idle {
                self.news.notify_all();
            }
            no
        });
        loop {
            // (What is nearer comes first; a row at a time of one's own, all that is open there.)
            let own = job.rank();
            if own != GIVEN_UP && self.rows.load(Ordering::Relaxed) < own {
                self.lend(self.floor(), own - 1, true);
            }
            if !rows.one(job) {
                break;
            }
        }
        if let Some(no) = no {
            let mut floor = self.floor();
            self.look(&mut floor);
            loop {
                let i = floor.open.iter().position(|o| o.no == no);
                let i = i.expect("open until here");
                if floor.open[i].inside == 0 {
                    floor.open.swap_remove(i);
                    break;
                }
                // While the others finish theirs: something as near or nearer.
                if self.lend(floor, job.rank(), true) {
                    floor = self.floor();
                    continue;
                }
                floor = self.floor();
                if floor.open.iter().any(|o| o.no == no && o.inside > 0) {
                    floor.count(-1);
                    until_now(Some(job));
                    floor = self.news.wait(floor).expect("the crew's floor");
                    until_now(None);
                    floor.count(1);
                }
            }
        }
        std::mem::forget(never);
        let broke = rows.broke.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(why) = broke {
            resume_unwind(why);
        }
        let out = slots.into_iter();
        out.map(|s| s.into_inner().expect("a row's own slot").expect("done"))
            .collect()
    }

    fn work(self: Arc<Self>, number: usize, begin: fn()) {
        NUMBER.set(number);
        begin();
        let idle = Job::new(GIVEN_UP, || {});
        AT.set(Some((self.clone(), idle)));
        let mut floor = self.floor();
        floor.count(1);
        loop {
            if floor.closed {
                floor.count(-1);
                return;
            }
            if !self.off_duty() {
                let asked = floor.asked.first().map(|j| j.rank());
                let rows = floor.nearest().map(|o| o.job.rank());
                if rows.is_some_and(|r| asked.is_none_or(|a| r <= a)) {
                    self.lend(floor, GIVEN_UP, false);
                    floor = self.floor();
                    continue;
                }
                if asked.is_some() {
                    let job = floor.asked.remove(0);
                    job.begun.store(true, Ordering::Relaxed);
                    self.look(&mut floor);
                    drop(floor);
                    let run = job.run.lock().expect("a job").take().expect("begun once");
                    let was = AT.replace(Some((self.clone(), job.clone())));
                    until_now(None);
                    run();
                    until_now(Some(&job));
                    AT.set(was);
                    floor = self.floor();
                    continue;
                }
            }
            floor.count(-1);
            floor = self.news.wait(floor).expect("the crew's floor");
            floor.count(1);
        }
    }
}

/// Threads that work together, the nearest job first.
pub struct Crew {
    shared: Arc<Shared>,
    begin: fn(),
}

impl Crew {
    /// So many threads; each does `begin` first (a program may want them to stand back behind
    /// its own).
    pub fn new(hands: usize, begin: fn()) -> Self {
        let shared = Arc::new(Shared {
            floor: Mutex::default(),
            news: Condvar::new(),
            rows: AtomicU64::new(GIVEN_UP),
            nearest: AtomicU64::new(GIVEN_UP),
            hands: AtomicUsize::new(0),
        });
        let crew = Self { shared, begin };
        crew.set_hands(hands);
        crew
    }

    pub fn hands(&self) -> usize {
        self.shared.hands.load(Ordering::Relaxed)
    }

    /// From now on so many at once, one at least. Whoever is too many ends the row it is at, or
    /// the job that is its own.
    pub fn set_hands(&self, hands: usize) {
        let hands = hands.max(1);
        self.shared.hands.store(hands, Ordering::Relaxed);
        let mut floor = self.shared.floor();
        for number in floor.started..hands {
            let (shared, begin) = (self.shared.clone(), self.begin);
            std::thread::Builder::new()
                .name(format!("digger {number}"))
                .spawn(move || shared.work(number, begin))
                .expect("a thread to dig on");
        }
        floor.started = floor.started.max(hands);
        drop(floor);
        self.shared.news.notify_all();
    }

    /// What is to be done from now on in place of what was asked for and is not begun: each job
    /// by the rank it has. To be told too when ranks have changed.
    pub fn ask(&self, mut jobs: Vec<Arc<Job>>) {
        jobs.sort_by_key(|j| j.rank());
        let mut floor = self.shared.floor();
        jobs.retain(|j| !j.begun());
        let some = !jobs.is_empty();
        floor.asked = jobs;
        self.shared.look(&mut floor);
        drop(floor);
        if some {
            self.shared.news.notify_all();
        }
    }

    /// Another rank for a job; one that is given up breaks off between two rows of its work.
    /// ([`Crew::ask`] afterwards.)
    pub fn rank(&self, job: &Job, rank: Rank) {
        job.put(rank);
    }

    /// Seconds the crew's threads were at work, all together, by the clock on the wall.
    pub fn worked(&self) -> f64 {
        let mut floor = self.shared.floor();
        floor.count(0);
        floor.worked
    }
}

impl Drop for Crew {
    /// The threads end with what they are at; nobody waits for that.
    fn drop(&mut self) {
        let mut floor = self.shared.floor();
        floor.closed = true;
        floor.asked.clear();
        drop(floor);
        self.shared.news.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    use super::*;

    /// Something that takes a while and has a result.
    fn chew(i: usize) -> u64 {
        (0..2_000).fold(i as u64, |h, k| crate::rng::mix64(h ^ k))
    }
    /// Rows within rows, as the digging has them.
    fn nested(n: usize) -> Vec<Vec<u64>> {
        par_rows(n, |i| par_rows(1 + i % 7, |k| chew(100 * i + k)))
    }
    fn soon<T>(r: &std::sync::mpsc::Receiver<T>) -> T {
        r.recv_timeout(Duration::from_secs(60)).expect("it hangs")
    }

    #[test]
    fn every_part_is_done_once_and_knows_which_it_is() {
        for (n, of) in [(0, 3), (1, 3), (10, 3), (12, 4)] {
            let mut all = vec![0; n];
            by_parts(&mut all, of, |k, part| {
                for (i, v) in part.iter_mut().enumerate() {
                    *v += 1 + k * of + i;
                }
            });
            assert_eq!(all, (1..=n).collect::<Vec<_>>());
        }
    }

    /// Many jobs of rows within rows, on few threads and on many, their ranks changing all the
    /// while: each comes out as on one thread, and none hangs.
    #[test]
    fn many_jobs_come_out_as_on_one_thread() {
        let want: Vec<_> = (0..40).map(|n| alone(|| nested(n))).collect();
        for hands in [1, 2, 5, 12] {
            let crew = Crew::new(hands, || {});
            let (tell, told) = channel();
            let job = |n: usize| {
                let tell = tell.clone();
                Job::new(1000 - n as u64, move || {
                    tell.send((n, nested(n))).unwrap();
                })
            };
            let jobs: Vec<_> = (0..40).map(job).collect();
            crew.ask(jobs.clone());
            for k in 0..40 {
                let (n, got) = soon(&told);
                assert!(got == want[n], "job {n} on {hands}");
                for (n, j) in jobs.iter().enumerate() {
                    crew.rank(j, crate::rng::mix64((n * 41 + k) as u64) % 1000);
                }
                crew.ask(jobs.clone());
            }
        }
    }

    /// The nearest job has all hands as far as it has work for them, though a farther one was
    /// begun first; and there are never more than there may be.
    #[test]
    fn all_hands_go_to_the_nearest() {
        let crew = Crew::new(4, || {});
        let (tell, told) = channel();
        static AT_ONCE: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];
        let rows = |n: usize, who: Arc<Mutex<HashSet<usize>>>| {
            par_rows(n, |_| {
                let now = 1 + AT_ONCE[0].fetch_add(1, Ordering::SeqCst);
                AT_ONCE[1].fetch_max(now, Ordering::SeqCst);
                who.lock().unwrap().insert(NUMBER.get());
                std::thread::sleep(Duration::from_millis(5));
                AT_ONCE[0].fetch_sub(1, Ordering::SeqCst);
            });
        };
        let job = |rank: Rank, n: usize| {
            let (tell, who) = (tell.clone(), Arc::new(Mutex::default()));
            Job::new(rank, move || {
                rows(n, who.clone());
                tell.send((rank, who.lock().unwrap().len())).unwrap();
            })
        };
        let far = job(9, 400);
        crew.ask(vec![far.clone()]);
        while !far.begun() {
            std::thread::yield_now();
        }
        std::thread::sleep(Duration::from_millis(50));
        crew.ask(vec![far, job(1, 80)]);
        assert_eq!(soon(&told), (1, 4), "the nearest first, by all four");
        assert_eq!(soon(&told).0, 9);
        assert_eq!(AT_ONCE[1].load(Ordering::SeqCst), 4);
    }

    /// Who is given up unwinds from between two rows; a row that fails, on whichever thread,
    /// fails the job; and the crew goes on after both.
    #[test]
    fn what_is_given_up_breaks_off() {
        let crew = Crew::new(3, || {});
        let (tell, told) = channel();
        let job = |fails: bool| {
            let tell = tell.clone();
            Job::new(1, move || {
                let all = catch_unwind(AssertUnwindSafe(|| {
                    par_rows(100_000, |i| {
                        std::thread::sleep(Duration::from_millis(1));
                        if fails && i == 20 {
                            resume_unwind(Box::new("a fault"));
                        }
                    })
                }));
                tell.send(all.map_err(|e| broken_off(&*e)).map(|_| ()))
                    .unwrap();
            })
        };
        let given = job(false);
        crew.ask(vec![given.clone()]);
        std::thread::sleep(Duration::from_millis(30));
        crew.rank(&given, GIVEN_UP);
        assert_eq!(soon(&told), Err(true));
        crew.ask(vec![job(true)]);
        assert_eq!(soon(&told), Err(false));
        crew.set_hands(1);
        crew.ask(vec![Job::new(1, move || tell.send(Ok(())).unwrap())]);
        assert_eq!(soon(&told), Ok(()));
    }
}
