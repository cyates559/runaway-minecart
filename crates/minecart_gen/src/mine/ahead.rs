//! No end (round `mine-5`): the places a cart may come to are dug ahead of it on spare threads
//! and let go behind it.
//!
//! A place is dug in two steps, for one costs a twentieth of the other. Its **lines** come
//! first and far ahead: only they say which places come after it. Its **rock** follows, the
//! nearest place first. What a place becomes hangs on the seed and the place alone, never on
//! who asked, when, or on how many threads.
//!
//! [`wants_of`] says what the cart may come to, [`next`] what is to be dug and in what order;
//! [`Digger`] does it, [`Ahead`] keeps the net and the places in step with a ride.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};

use super::lines::{Dug, Settings};
use super::net::{Net, Onward, Rail, Ways};
use super::places::{Id, Places};
use super::rock::{Digging, Look, Rock};
use crate::camera::alone;
use crate::track::{SegmentId, Track};

/// A place a cart may come to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Want {
    pub id: Id,
    /// Metres to its nearest door by the shortest way; 0 for the place the cart is in.
    pub off: f64,
}

/// A metre of a line that can be come to, the nearest first in a heap.
#[derive(PartialEq)]
struct Spot {
    off: f64,
    rail: Rail,
    at: f64,
}
impl Eq for Spot {}
impl Ord for Spot {
    fn cmp(&self, o: &Self) -> Ordering {
        (o.off.total_cmp(&self.off))
            .then(o.rail.cmp(&self.rail))
            .then(o.at.total_cmp(&self.at))
    }
}
impl PartialOrd for Spot {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

/// Every place a cart at metre `at` of a line may come to `within` so many metres, dug or not,
/// the nearest first. Past a place whose lines are not known nothing is.
pub fn wants(net: &Net, rail: Rail, at: f64, within: f64) -> Vec<Want> {
    from(net, [Spot { off: 0.0, rail, at }], within)
}

/// The same for a cart at `s` with its track laid ahead of it: the places it lies in, and those
/// its ends lead to. (Not from where the cart is: at a switch where it has just taken a way to
/// the side it still stands on the end of the line it leaves.)
pub fn wants_of(net: &Net, ways: &Ways, track: &Track, s: f64, within: f64) -> Vec<Want> {
    let segs = || track.live_segments().filter(|x| x.s_end() >= s);
    let followed: BTreeSet<SegmentId> = segs().filter_map(|x| x.parent).collect();
    let mut out: Vec<Want> = Vec::new();
    let mut ends = Vec::new();
    for seg in segs() {
        let from = s.max(seg.s_start()).min(seg.s_end() - 0.01);
        let Some((rail, at)) = ways.place_on(seg, from) else {
            continue;
        };
        let off = from - s;
        out.push(Want { id: rail.0, off });
        if !followed.contains(&seg.id) {
            ends.push(Spot { off, rail, at });
        }
    }
    out.extend(from(net, ends, within));
    out.sort_by(|a, b| a.off.total_cmp(&b.off).then(a.id.cmp(&b.id)));
    let mut found = BTreeSet::new();
    out.retain(|w| found.insert(w.id));
    out
}

fn from(net: &Net, spots: impl IntoIterator<Item = Spot>, within: f64) -> Vec<Want> {
    let mut out: Vec<Want> = Vec::new();
    let mut found: BTreeSet<Id> = BTreeSet::new();
    // (From one switch to the next, so that a link that comes back farther down the line counts
    // where it is the shorter way.)
    let mut been: BTreeSet<(Rail, u64)> = BTreeSet::new();
    let mut open: BinaryHeap<Spot> = spots.into_iter().collect();
    while let Some(Spot { off, rail, at }) = open.pop() {
        if off > within {
            break;
        }
        if found.insert(rail.0) {
            out.push(Want { id: rail.0, off });
        }
        let Some(host) = net.line(rail) else {
            continue;
        };
        if !been.insert((rail, (at * 1000.0).round() as u64)) {
            continue;
        }
        if let Some(x) = host.splits.get(host.first_after(at)) {
            let off = off + x.at - at;
            let aside = x.ways.iter().map(|w| ((rail.0, w.1), 0.0));
            let ways = aside.chain([(rail, x.at)]);
            open.extend(ways.map(|(rail, at)| Spot { off, rail, at }));
            continue;
        }
        let off = off + host.len - at;
        match (net.onward(rail), host.onward) {
            (Some((rail, at)), _) => open.push(Spot { off, rail, at }),
            // (Which of its lines begins there is not known: any will do, for the place only. It
            // is wanted too if it is known and none of its lines begins there: a dead end, which
            // `Ways::held` tells of. Let go, it would be dug again and again.)
            (None, Onward::Door(d)) => {
                let rail = (d.lower, usize::MAX);
                open.push(Spot { off, rail, at: 0.0 });
            }
            _ => {}
        }
    }
    out
}

/// How far ahead places are asked for, and how long they are kept, in metres by the shortest
/// way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    pub lines: f64,
    pub rock: f64,
}

impl Default for Reach {
    fn default() -> Self {
        Self {
            lines: 1800.0,
            rock: 1200.0,
        }
    }
}

/// A step of the work on a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Job {
    Lines(Id),
    Rock(Id),
}

impl Job {
    pub fn place(self) -> Id {
        match self {
            Job::Lines(id) | Job::Rock(id) => id,
        }
    }
}

/// What is to be dug next, in order: the lines of every place in reach, for they cost little
/// and show what comes after; then the rock, the nearest place first.
pub fn next(
    wants: &[Want],
    reach: &Reach,
    has_lines: impl Fn(Id) -> bool,
    has_rock: impl Fn(Id) -> bool,
) -> Vec<Job> {
    let lines = (wants.iter())
        .filter(|w| w.off <= reach.lines && !has_lines(w.id))
        .map(|w| Job::Lines(w.id));
    let rock = (wants.iter())
        .filter(|w| w.off <= reach.rock && has_lines(w.id) && !has_rock(w.id))
        .map(|w| Job::Rock(w.id));
    lines.chain(rock).collect()
}

/// What a digger is asked for: rock is dug round lines that are there.
#[derive(Clone)]
pub enum Task {
    Lines(Id),
    Rock(Arc<Dug>),
}

impl Task {
    pub fn job(&self) -> Job {
        match self {
            Task::Lines(id) => Job::Lines(*id),
            Task::Rock(dug) => Job::Rock(dug.id),
        }
    }
}

/// What came of a task.
pub enum Done {
    Lines(Arc<Dug>),
    Rock(Id, Arc<Rock>),
    /// The digging broke off: a fault in the program.
    Broken(Job),
}

/// More to be done for a place once it is dug, on the same thread, before it counts as there:
/// what a program needs to show it.
pub type Also = fn(&Dug, &Rock);

#[derive(Default)]
struct Desk {
    asked: VecDeque<Task>,
    busy: BTreeSet<Job>,
    done: Vec<Done>,
    also: Option<Also>,
    closed: bool,
}

#[derive(Default)]
struct Shared {
    desk: Mutex<Desk>,
    /// Something was asked for, or the digger is closed.
    asked: Condvar,
    /// Something is done.
    done: Condvar,
}

impl Shared {
    fn desk(&self) -> MutexGuard<'_, Desk> {
        // (Nothing is dug while the desk is held, so nothing breaks off there.)
        self.desk.lock().expect("the digger's desk")
    }
}

/// Spare threads that dig places. Each works alone ([`alone`]), so `threads` is all it takes of
/// the processor.
pub struct Digger {
    shared: Arc<Shared>,
}

impl Digger {
    pub fn new(seed: u64, set: Settings, digging: Digging, threads: usize) -> Self {
        let shared = Arc::new(Shared::default());
        for n in 0..threads.max(1) {
            let shared = shared.clone();
            std::thread::Builder::new()
                .name(format!("digger {n}"))
                .spawn(move || alone(|| work(&shared, seed, &set, &digging)))
                .expect("a thread to dig on");
        }
        Self { shared }
    }

    /// What is to be dug from now on, in order, in place of all that was asked for before. What
    /// is being dug goes on, and is not begun again.
    pub fn ask(&self, tasks: impl IntoIterator<Item = Task>) {
        let mut desk = self.shared.desk();
        let ready: BTreeSet<Job> = desk.done.iter().map(Done::job).collect();
        let new = |t: &Task| !desk.busy.contains(&t.job()) && !ready.contains(&t.job());
        desk.asked = tasks.into_iter().filter(new).collect();
        drop(desk);
        self.shared.asked.notify_all();
    }

    /// What is done since the last time.
    pub fn take(&self) -> Vec<Done> {
        std::mem::take(&mut self.shared.desk().done)
    }

    /// From now on does this too for every place whose rock is dug.
    pub fn also(&self, also: Also) {
        self.shared.desk().also = Some(also);
    }

    /// What is being dug now.
    pub fn busy(&self) -> Vec<Job> {
        self.shared.desk().busy.iter().copied().collect()
    }

    /// Waits until something is done, if anything is being dug or asked for. (Not for the game.)
    pub fn wait(&self) {
        let desk = self.shared.desk();
        let idle = |d: &mut Desk| d.done.is_empty() && !(d.busy.is_empty() && d.asked.is_empty());
        drop(self.shared.done.wait_while(desk, idle));
    }

    /// Whether nothing is asked for, being dug or done and not taken yet.
    pub fn is_idle(&self) -> bool {
        let desk = self.shared.desk();
        desk.busy.is_empty() && desk.asked.is_empty() && desk.done.is_empty()
    }

    /// Jobs being dug now, and asked for and not begun. (What is done and not taken is neither.)
    pub fn load(&self) -> (usize, usize) {
        let desk = self.shared.desk();
        (desk.busy.len(), desk.asked.len())
    }
}

impl Drop for Digger {
    /// The threads end with what they are digging; nobody waits for that.
    fn drop(&mut self) {
        let mut desk = self.shared.desk();
        desk.closed = true;
        desk.asked.clear();
        drop(desk);
        self.shared.asked.notify_all();
    }
}

impl Done {
    fn job(&self) -> Job {
        match self {
            Done::Lines(dug) => Job::Lines(dug.id),
            Done::Rock(id, _) => Job::Rock(*id),
            Done::Broken(job) => *job,
        }
    }
}

fn work(shared: &Shared, seed: u64, set: &Settings, digging: &Digging) {
    loop {
        let (task, also) = {
            let desk = shared.desk();
            let idle = |d: &mut Desk| d.asked.is_empty() && !d.closed;
            let mut desk = (shared.asked.wait_while(desk, idle)).expect("the digger's desk");
            let Some(task) = desk.asked.pop_front() else {
                return;
            };
            desk.busy.insert(task.job());
            (task, desk.also)
        };
        let job = task.job();
        // (The places anew each time: they remember all they were ever asked, and a ride has no
        // end.)
        let dig = || {
            let places = Places::new(seed);
            match &task {
                Task::Lines(id) => Done::Lines(Arc::new(places.dig(*id, set))),
                Task::Rock(dug) => {
                    let rock = Rock::new(&places, dug, digging, Look::of(seed, dug.id));
                    if let Some(also) = also {
                        also(dug, &rock);
                    }
                    Done::Rock(dug.id, Arc::new(rock))
                }
            }
        };
        let done = catch_unwind(AssertUnwindSafe(dig)).unwrap_or(Done::Broken(job));
        let mut desk = shared.desk();
        desk.busy.remove(&job);
        desk.done.push(done);
        drop(desk);
        shared.done.notify_all();
    }
}

/// A place that is there.
pub struct Place {
    pub dug: Arc<Dug>,
    pub rock: Option<Arc<Rock>>,
}

/// The mine round a cart, for as long as it rides.
pub struct Ahead {
    net: Net,
    places: BTreeMap<Id, Place>,
    digger: Digger,
    pub reach: Reach,
    /// Whether rock is dug, or lines alone.
    rock: bool,
    /// What went wrong: places no cart can ride, or whose digging broke off. They are not asked
    /// for again.
    pub wrong: BTreeMap<Job, String>,
}

impl Ahead {
    /// The digging is `None` for a mine of lines without rock.
    pub fn new(
        seed: u64,
        set: Settings,
        digging: Option<Digging>,
        reach: Reach,
        threads: usize,
    ) -> Self {
        Self {
            net: Net::default(),
            places: BTreeMap::new(),
            digger: Digger::new(seed, set, digging.unwrap_or_default(), threads),
            reach,
            rock: digging.is_some(),
            wrong: BTreeMap::new(),
        }
    }

    pub fn net(&self) -> &Net {
        &self.net
    }
    pub fn place(&self, id: Id) -> Option<&Place> {
        self.places.get(&id)
    }
    pub fn places(&self) -> impl Iterator<Item = (Id, &Place)> {
        self.places.iter().map(|(id, p)| (*id, p))
    }
    pub fn digger(&self) -> &Digger {
        &self.digger
    }

    /// Asks for one place: the first of a ride.
    pub fn begin(&mut self, id: Id) {
        self.step(&[Want { id, off: 0.0 }], &[]);
    }
    /// Before anything is laid: what a cart that is to begin at a metre of a line will need.
    pub fn before(&mut self, rail: Rail, at: f64) -> Vec<Job> {
        let far = self.reach.lines.max(self.reach.rock);
        let new = self.take();
        let wants = wants(&self.net, rail, at, far);
        self.step(&wants, &[]);
        new
    }

    /// The cart is at `s` of its track. What that lies in stays, before it and behind it.
    /// Returns what is new and the places that were let go.
    pub fn ride(&mut self, ways: &Ways, track: &Track, s: f64) -> (Vec<Job>, Vec<Id>) {
        let far = self.reach.lines.max(self.reach.rock);
        let mut new = self.take();
        // (Nothing is laid yet: nobody knows what is wanted, and all stays.)
        if track.is_empty() {
            return (new, Vec::new());
        }
        let wants = wants_of(&self.net, ways, track, s, far);
        let laid: Vec<Id> = ways.reach(track).keys().map(|rail| rail.0).collect();
        let gone = self.step(&wants, &laid);
        // (What nobody wanted any more by the time it was done never was there.)
        new.retain(|job| self.places.contains_key(&job.place()));
        (new, gone)
    }

    /// Takes in what is dug.
    pub fn take(&mut self) -> Vec<Job> {
        let mut new = Vec::new();
        for done in self.digger.take() {
            let job = done.job();
            let wrong = match done {
                Done::Lines(dug) => match self.net.add(&dug) {
                    Ok(()) => {
                        self.places.insert(dug.id, Place { dug, rock: None });
                        None
                    }
                    Err(e) => Some(e),
                },
                Done::Rock(id, rock) => {
                    // (Rock of a place that was let go meanwhile is let go too.)
                    let Some(place) = self.places.get_mut(&id) else {
                        continue;
                    };
                    place.rock = Some(rock);
                    None
                }
                Done::Broken(_) => Some("the digging broke off".into()),
            };
            match wrong {
                Some(e) => drop(self.wrong.insert(job, e)),
                None => new.push(job),
            }
        }
        new
    }

    /// Asks for what is wanted and lets go what is not.
    fn step(&mut self, wants: &[Want], laid: &[Id]) -> Vec<Id> {
        let wanted: BTreeSet<Id> = wants.iter().map(|w| w.id).chain(laid.to_vec()).collect();
        let gone: Vec<Id> = (self.places.keys().copied())
            .filter(|id| !wanted.contains(id))
            .collect();
        for id in &gone {
            self.places.remove(id);
            self.net.forget(*id);
        }
        let has = |job: Job| self.wrong.contains_key(&job);
        let jobs = next(
            wants,
            &self.reach,
            |id| self.places.contains_key(&id) || has(Job::Lines(id)),
            |id| {
                !self.rock
                    || has(Job::Rock(id))
                    || (self.places.get(&id)).is_none_or(|p| p.rock.is_some())
            },
        );
        self.digger.ask(jobs.into_iter().map(|job| match job {
            Job::Lines(id) => Task::Lines(id),
            Job::Rock(id) => Task::Rock(self.places[&id].dug.clone()),
        }));
        gone
    }
}
