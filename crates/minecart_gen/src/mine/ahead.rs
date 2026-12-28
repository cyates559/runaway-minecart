//! No end (round `mine-5`): the places a cart may come to are dug ahead of it by a crew of
//! threads and let go behind it.
//!
//! A place is dug in two steps, for one costs a twentieth of the other. Its **lines** come
//! first and far ahead: only they say which places come after it. Its **rock** follows, the
//! nearest place first. What a place becomes hangs on the seed and the place alone, never on
//! who asked, when, or on how many threads.
//!
//! [`wants_of`] says what the cart may come to, [`next`] what is to be dug and in what order;
//! [`Digger`] does it, [`Ahead`] keeps the net and the places in step with a ride.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};

use super::dress::Dress;
use super::lines::{Dug, Settings};
use super::net::{Net, Onward, Rail, Ways};
use super::places::{Id, Places};
use super::rock::{Digging, Drawn, Look, Rock, Sights, Thing};
use super::start;
use crate::hands::{self, broken_off, Crew, Rank, GIVEN_UP};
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
    /// (Reckoned over 20 mines with a very big place now and then, `ahead_reckon --only far`:
    /// from 1200 m the nearest thing was 2 s, from 1500 m it is 17, and from farther no more.)
    fn default() -> Self {
        Self {
            lines: 2100.0,
            rock: 1500.0,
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

/// More to be done for a place once it is dug, before it counts as there: what a program needs
/// to show it. ([`par_rows`](hands::par_rows) in it shares its work out as in the digging.)
/// What it returns is done when the place counts as there already ([`Later`]).
pub type Also = Arc<dyn Fn(&Dug, &Arc<Rock>) -> Option<Later> + Send + Sync>;

/// What a place can be ridden without for a while: done after it is there, and after the rock of
/// places up to [`LATER`] metres farther off. Given up with the place.
pub type Later = Box<dyn FnOnce() + Send>;
/// (Beyond that it comes first, or it would never be done where the digging is hardly in time.)
const LATER: f64 = 500.0;

/// What stands along the lines of a place, and the faces of its rock: the first half of what is
/// needed to show it.
pub fn faces(rock: &Rock) -> (Vec<Dress>, Vec<Drawn>) {
    let dress = hands::par_rows(rock.ways.len(), |n| {
        Dress::of(rock, n, (0.0, rock.ways[n].len()))
    });
    (dress, rock.drawn(|_| {}))
}

/// The second half: what of it is seen from where along its lines, as far as `far` metres. For
/// one place by itself: a look through a door ends there.
pub fn sights(rock: &Rock, (dress, drawn): &(Vec<Dress>, Vec<Drawn>), far: f64) -> Sights {
    let mut things: Vec<Thing> = drawn.iter().map(|d| Thing::Rock(d.mid)).collect();
    for w in &rock.ways {
        let on = (0..(w.len() / 2.0) as usize).map(|i| w.at(2.0 * i as f64).pos);
        let on: Vec<_> = on.collect();
        things.extend(on.chunks(3).map(|c| Thing::Stands(c.to_vec())));
    }
    let lamps = dress.iter().flat_map(|d| &d.lamps);
    things.extend(lamps.map(|l| Thing::Lamp(l.light, if l.open { 18.0 } else { 14.0 })));
    let from: Vec<(usize, f64, f64)> = (0..rock.ways.len())
        .map(|n| (n, 0.0, f64::INFINITY))
        .collect();
    let rocks = std::slice::from_ref(rock);
    Sights::new(rocks, &rock.ways, &from, &things, far)
}

/// How a job went, for the log.
#[derive(Clone, Copy, Debug)]
pub struct Went {
    pub job: Job,
    /// Seconds from its beginning to its end, and those the crew's threads were at it, all
    /// together.
    pub took: f64,
    pub hands: f64,
    /// Whether it is about what is done later ([`Later`]), and not the job itself.
    pub later: bool,
}

/// What is asked for or being dug.
struct Asked {
    task: Task,
    work: Arc<hands::Job>,
    /// It is done but for what is done later ([`Later`]).
    later: bool,
}

#[derive(Default)]
struct Desk {
    jobs: BTreeMap<Job, Asked>,
    done: Vec<Done>,
    went: Vec<Went>,
    also: Option<Also>,
    /// The place a ride begins in: it has the way in ([`start`]).
    start: Option<Id>,
    /// Jobs that were begun and given up.
    given_up: usize,
}

struct Shared {
    seed: u64,
    set: Settings,
    digging: Digging,
    desk: Mutex<Desk>,
    /// Something is done.
    done: Condvar,
}

impl Shared {
    fn desk(&self) -> MutexGuard<'_, Desk> {
        // (Nothing is dug while the desk is held, so nothing breaks off there.)
        self.desk.lock().expect("the digger's desk")
    }
}

/// Lines before rock ([`next`]), and then the nearest.
fn rank(job: Job, off: f64) -> Rank {
    let cm = (100.0 * off.clamp(0.0, 1e6)) as Rank;
    match job {
        Job::Lines(_) => cm,
        Job::Rock(_) => cm + (1 << 40),
    }
}
/// The same for what of it is done later.
fn rank_later(rank: Rank) -> Rank {
    rank.saturating_add((100.0 * LATER) as Rank)
}

/// A crew that digs places. All of it works on the nearest one as far as that has work for them,
/// and together they never take more of the processor than there are of them ([`Crew`]).
pub struct Digger {
    shared: Arc<Shared>,
    crew: Crew,
}

impl Digger {
    pub fn new(seed: u64, set: Settings, digging: Digging, crew: Crew) -> Self {
        let shared = Arc::new(Shared {
            seed,
            set,
            digging,
            desk: Mutex::default(),
            done: Condvar::new(),
        });
        Self { shared, crew }
    }

    pub fn crew(&self) -> &Crew {
        &self.crew
    }

    /// What is to be dug from now on, in place of all that was asked for before: `wants` says how
    /// far off a place is, the nearest is dug first. What is being dug goes on and is not begun
    /// again, but where nobody can come to it any more it is broken off.
    pub fn ask(&self, tasks: impl IntoIterator<Item = Task>, wants: &[Want]) {
        let off: BTreeMap<Id, f64> = wants.iter().rev().map(|w| (w.id, w.off)).collect();
        let rank = |job: Job| {
            let off = off.get(&job.place());
            off.map_or(GIVEN_UP, |off| rank(job, *off))
        };
        let mut desk = self.shared.desk();
        // (Begun meanwhile it stays, by the rank it now has.)
        for (job, a) in &desk.jobs {
            let rank = rank(*job);
            let rank = if a.later { rank_later(rank) } else { rank };
            self.crew.rank(&a.work, rank);
        }
        let ready: BTreeSet<Job> = desk.done.iter().map(Done::job).collect();
        let mut asked = BTreeSet::new();
        for task in tasks {
            let job = task.job();
            asked.insert(job);
            if !ready.contains(&job) && !desk.jobs.contains_key(&job) {
                let work = work(&self.shared, job, rank(job));
                let later = false;
                desk.jobs.insert(job, Asked { task, work, later });
            }
        }
        // (Those not asked for any more first, so that none of them is begun after this.)
        let all = |desk: &Desk| {
            let asked = desk.jobs.iter().filter(|(job, _)| asked.contains(job));
            asked.map(|(_, a)| a.work.clone()).collect()
        };
        self.crew.ask(all(&desk));
        desk.jobs
            .retain(|job, a| asked.contains(job) || a.work.begun());
    }

    /// What is done since the last time.
    pub fn take(&self) -> Vec<Done> {
        std::mem::take(&mut self.shared.desk().done)
    }

    /// How what is done went, since the last time.
    pub fn went(&self) -> Vec<Went> {
        std::mem::take(&mut self.shared.desk().went)
    }

    /// From now on does this too for every place whose rock is dug.
    pub fn also(&self, also: Also) {
        self.shared.desk().also = Some(also);
    }

    /// From now on this place is dug with the way in that a ride begins on ([`start`]).
    pub fn start(&self, id: Id) {
        self.shared.desk().start = Some(id);
    }

    /// What is being dug now.
    pub fn busy(&self) -> Vec<Job> {
        let desk = self.shared.desk();
        let begun = desk.jobs.iter().filter(|(_, a)| a.work.begun());
        begun.map(|(job, _)| *job).collect()
    }

    /// How many were begun and broken off.
    pub fn given_up(&self) -> usize {
        self.shared.desk().given_up
    }

    /// Waits until something is done, if anything is being dug or asked for. (Not for the game.)
    pub fn wait(&self) {
        let desk = self.shared.desk();
        let idle = |d: &mut Desk| d.done.is_empty() && !d.jobs.is_empty();
        drop(self.shared.done.wait_while(desk, idle));
    }

    /// Whether nothing is asked for, being dug or done and not taken yet.
    pub fn is_idle(&self) -> bool {
        let desk = self.shared.desk();
        desk.jobs.is_empty() && desk.done.is_empty()
    }

    /// Jobs being dug now, and asked for and not begun. (What is done and not taken is neither.)
    pub fn load(&self) -> (usize, usize) {
        let begun = self.busy().len();
        (begun, self.shared.desk().jobs.len() - begun)
    }
}

impl Drop for Digger {
    /// What is being dug is broken off; nobody waits for that.
    fn drop(&mut self) {
        for a in self.shared.desk().jobs.values() {
            self.crew.rank(&a.work, GIVEN_UP);
        }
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

/// A job at the desk as one for the crew.
fn work(shared: &Arc<Shared>, job: Job, rank: Rank) -> Arc<hands::Job> {
    let shared = shared.clone();
    hands::Job::new(rank, move || {
        let begun = std::time::Instant::now();
        let (task, also) = {
            let desk = shared.desk();
            let Some(asked) = desk.jobs.get(&job) else {
                return;
            };
            (asked.task.clone(), desk.also.clone())
        };
        let mut later = None;
        let mut desk = loop {
            let done = catch_unwind(AssertUnwindSafe(|| dig(&shared, &task, &also)));
            let mut desk = shared.desk();
            match done {
                Ok((done, more)) => {
                    desk.done.push(done);
                    later = more;
                }
                Err(why) if !broken_off(&*why) => desk.done.push(Done::Broken(job)),
                Err(_) => {
                    desk.given_up += 1;
                    // (Wanted again before it had broken off: once more from the beginning.)
                    let own = desk.jobs.get(&job);
                    if own.is_some_and(|a| a.work.rank() != GIVEN_UP) {
                        continue;
                    }
                }
            }
            break desk;
        };
        let went = |desk: &mut Desk, was: (f64, f64), later: bool| {
            let Some(a) = desk.jobs.get(&job) else {
                return was;
            };
            let now = (begun.elapsed().as_secs_f64(), a.work.spent());
            let (took, hands) = (now.0 - was.0, now.1 - was.1);
            desk.went.push(Went {
                job,
                took,
                hands,
                later,
            });
            now
        };
        let was = went(&mut desk, (0.0, 0.0), false);
        if let Some(later) = later {
            // (Unless nobody can come to it any more already.)
            let own = desk.jobs.get_mut(&job);
            if let Some(own) = own.filter(|a| a.work.rank() != GIVEN_UP) {
                own.later = true;
                own.work.put(rank_later(own.work.rank()));
                drop(desk);
                shared.done.notify_all();
                let done = catch_unwind(AssertUnwindSafe(later));
                desk = shared.desk();
                match done {
                    Ok(()) => drop(went(&mut desk, was, true)),
                    Err(why) if !broken_off(&*why) => desk.done.push(Done::Broken(job)),
                    Err(_) => {}
                }
            }
        }
        desk.jobs.remove(&job);
        drop(desk);
        shared.done.notify_all();
    })
}

fn dig(shared: &Shared, task: &Task, also: &Option<Also>) -> (Done, Option<Later>) {
    // (The places anew each time: they remember all they were ever asked, and a ride has no end.)
    let places = Places::new(shared.seed);
    match task {
        Task::Lines(id) => {
            let dug = places.dig(*id, &shared.set);
            let begins = shared.desk().start == Some(*id);
            let dug = Arc::new(if begins { start::led_in(dug) } else { dug });
            (Done::Lines(dug), None)
        }
        Task::Rock(dug) => {
            let look = Look::of(shared.seed, dug.id);
            let rock = Arc::new(Rock::new(&places, dug, &shared.digging, look));
            let later = also.as_ref().and_then(|also| also(dug, &rock));
            (Done::Rock(dug.id, rock), later)
        }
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
    /// Places that are never let go: those a ride begins in, for when it begins again.
    kept: BTreeSet<Id>,
    /// See [`Ahead::again`].
    again: Vec<Id>,
}

impl Ahead {
    /// The digging is `None` for a mine of lines without rock.
    pub fn new(
        seed: u64,
        set: Settings,
        digging: Option<Digging>,
        reach: Reach,
        crew: Crew,
    ) -> Self {
        Self {
            net: Net::default(),
            places: BTreeMap::new(),
            digger: Digger::new(seed, set, digging.unwrap_or_default(), crew),
            reach,
            rock: digging.is_some(),
            wrong: BTreeMap::new(),
            kept: BTreeSet::new(),
            again: Vec::new(),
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
    /// Never lets these places go from now on.
    pub fn keep(&mut self, ids: impl IntoIterator<Item = Id>) {
        self.kept.extend(ids);
    }
    pub fn keeps(&self, id: Id) -> bool {
        self.kept.contains(&id)
    }
    pub fn digger(&self) -> &Digger {
        &self.digger
    }

    /// Asks for one place: the first of a ride.
    pub fn begin(&mut self, id: Id) {
        self.step(&[Want { id, off: 0.0 }], &[], self.reach);
    }
    /// Before anything is laid: what a cart that is to begin at a metre of a line will need, dug
    /// no farther off than the ride waits for (`within`): a thread that begins a place beyond
    /// that is kept there while nearer ones still have work. What is there already stays, as far
    /// as on a ride.
    pub fn before(&mut self, rail: Rail, at: f64, within: f64) -> Vec<Job> {
        let far = self.reach.lines.max(self.reach.rock);
        let new = self.take();
        let wants = wants(&self.net, rail, at, far);
        let near = Reach {
            lines: self.reach.lines.min(within),
            rock: self.reach.rock.min(within),
        };
        self.step(&wants, &[], near);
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
        let gone = self.step(&wants, &laid, self.reach);
        // (What nobody wanted any more by the time it was done never was there.)
        new.retain(|job| self.places.contains_key(&job.place()));
        (new, gone)
    }

    /// The places whose rock has come since this was asked: see [`Ways::again`].
    pub fn again(&mut self) -> Vec<Id> {
        std::mem::take(&mut self.again)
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
                    self.net.dug(id, &rock);
                    self.again.push(id);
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

    /// Asks for what is wanted, as far as `reach`, and lets go what is not.
    fn step(&mut self, wants: &[Want], laid: &[Id], reach: Reach) -> Vec<Id> {
        let wanted: BTreeSet<Id> = wants.iter().map(|w| w.id).chain(laid.to_vec()).collect();
        let gone: Vec<Id> = (self.places.keys().copied())
            .filter(|id| !wanted.contains(id) && !self.kept.contains(id))
            .collect();
        for id in &gone {
            self.places.remove(id);
            self.net.forget(*id);
        }
        let has = |job: Job| self.wrong.contains_key(&job);
        let jobs = next(
            wants,
            &reach,
            |id| self.places.contains_key(&id) || has(Job::Lines(id)),
            |id| {
                !self.rock
                    || has(Job::Rock(id))
                    || (self.places.get(&id)).is_none_or(|p| p.rock.is_some())
            },
        );
        let tasks = jobs.into_iter().map(|job| match job {
            Job::Lines(id) => Task::Lines(id),
            Job::Rock(id) => Task::Rock(self.places[&id].dug.clone()),
        });
        // (What the laid track lies in is not only wanted, it is ridden.)
        let laid = laid.iter().map(|&id| Want { id, off: 0.0 });
        let wants: Vec<Want> = laid.chain(wants.iter().copied()).collect();
        self.digger.ask(tasks, &wants);
        gone
    }
}
