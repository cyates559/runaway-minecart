//! The new mine without an end in the game (round `mine-5`, `--endless`). `mine::endless` digs
//! it ahead of the cart and lays the cart's ways; here its places are made ready to be drawn,
//! by the threads that dig them ([`Piece`]), come to the graphics card a little each frame
//! ([`UPLOAD`]) and go when the cart has left them.
//!
//! Every place is drawn alone, as if there were nothing but rock round it. Where two of them
//! meet, at a door, the chunks of rock that both have a say in are drawn of both together
//! ([`Joint`]) in place of what each drew there.
//!
//! What is seen: of the places whose rails the eye is at, what is seen from there
//! (`rock::Sights`); the door is one of the things a place may show, and where it is seen, what
//! is seen from that door in the next place is drawn too.
//!
//! The menu: a retry begins the same mine again, whose first places are kept; another seed digs
//! another mine. Until a ride can begin, time stands still ([`Wait`]). So it does if a place
//! should ever be late, and the log says so.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use bevy::camera::visibility::VisibilityRange;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::{mesh::allocator::MeshAllocatorSettings, RenderApp};
use glam::DVec3;
use minecart_gen::camera::par_rows;
use minecart_gen::hands::Crew;
use minecart_gen::mine::ahead::{Job, Later};
use minecart_gen::mine::dress::Dress;
use minecart_gen::mine::endless::{Endless, BEFORE};
use minecart_gen::mine::joined::Joined;
use minecart_gen::mine::rock::{
    chunk_of, small_blocks, Blocks as Small, Digging, Key, Rock, Seen, Sights, Thing, Way,
};
use minecart_gen::mine::{Dug, End, Id, Settings};
use minecart_gen::track::Track;

use super::blend::{blended, Blended};
use super::cart::CartSim;
use super::derail::Crash;
use super::meshes::flat_material;
use super::packed::Packed;
use super::place::{
    draw_track_by, lamp, lamp_glass, passages, put_rock, range, sights, things, Blocks, Choices,
    Light, Passages, Place, PlaceLamp, Stretch, Triangles, FAR, FULL,
};
use super::terrain::TerrainSettings;
use super::tnt_cart::{FullCart, FullCartAt};
use super::track::{lantern_glass, TrackState};
use super::world::{Paused, WorldOffset};
use crate::RunSeed;

/// Megabytes of meshes that go to the graphics card in one picture, while riding and while the
/// ride has not begun.
const UPLOAD: (f64, f64) = (1.5, 24.0);
/// Places this near ahead are on the graphics card, metres.
const AHEAD: f64 = 500.0;
/// A ride begins when those this near are.
const FIRST: f64 = 300.0;
/// Seconds between two looks at what is to be dug.
const EVERY: f32 = 0.1;
/// Bytes of a buffer for meshes on the graphics card. Bevy's own begin at 1 MB, and one that is
/// full is made anew half as big again and copied over, in the middle of a ride: a long picture.
/// These are made once. (32 MB: less memory there, but more long pictures again.)
const BUFFER: u64 = 64 << 20;
/// Things let go in one picture.
const DROP: usize = 60;
/// How far apart the spots along the rails of a place are ([`Piece::rails`]), metres.
const RAILS: f64 = 4.0;

pub struct EndlessPlugin;

impl Plugin for EndlessPlugin {
    fn build(&self, app: &mut App) {
        if !app.world().resource::<crate::CliOptions>().endless {
            return;
        }
        // (Read when the graphics card is set up, which comes after all plugins are built.)
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            let slabs = &mut *render
                .world_mut()
                .get_resource_or_init::<MeshAllocatorSettings>();
            slabs.min_slab_size = BUFFER;
            slabs.max_slab_size = BUFFER;
            slabs.large_threshold = BUFFER / 2;
        }
        app.init_resource::<Wait>()
            .init_resource::<Bin>()
            .init_resource::<Shown>()
            .add_systems(Startup, (begin, spawn_words))
            .add_systems(
                Update,
                (keep_up, bring, stand)
                    .chain()
                    .before(super::camera::CameraSet),
            )
            .add_systems(Update, (show_seen.after(super::camera::CameraSet), say))
            // (After everything that lets time run again.)
            .add_systems(Last, hold);
    }
}

// ---- What the digging threads make of a place ----

/// Everything of a place that the game shows, stands on or asks.
pub struct Piece {
    pub id: Id,
    pub rock: Arc<Rock>,
    pub blocks: Arc<Blocks>,
    pub passages: Arc<Passages>,
    middle: DVec3,
    /// Its meshes, put away until they go to the graphics card.
    put: Mutex<Put>,
    /// The chunk of each piece of its rock, in their order.
    chunks: Vec<Key>,
    small: Small,
    touched: BTreeSet<Key>,
    /// What is seen of it from where: made last, when the place is there already ([`Later`]).
    /// Until then all of it counts as seen.
    sights: OnceLock<Sights>,
    /// Spots along its rails, for as long as nobody has looked round from there.
    rails: Vec<DVec3>,
    /// The doors a line goes through, as things to be seen after all others: the place behind,
    /// and the rails in the door.
    doors: Vec<(Id, DVec3)>,
    first_door: usize,
}

impl Piece {
    /// What it holds in memory, by its parts, in bytes.
    #[cfg(test)]
    pub fn weighs(&self) -> Vec<(&'static str, usize)> {
        let mut all = self.rock.weighs();
        let put = self.put();
        let track = put.track.iter().flat_map(|t| {
            let more = t.lamps.iter().chain(&t.lantern);
            [&t.rails, &t.wood, &t.far].into_iter().chain(more)
        });
        let things = put.rock.iter().map(|c| &c.1).chain(track);
        all.push(("meshes", things.map(Packed::weighs).sum()));
        let blocks = self.blocks.values().map(|b| b.weighs() + 80).sum();
        all.push(("wreck's blocks", blocks));
        all.push(("sights", self.sights.get().map_or(0, Sights::weighs)));
        let small = 32 * self.small.capacity() + 40 * self.touched.len();
        all.push(("small, touched", small));
        all
    }

    /// With all that belongs to it.
    pub fn of(dug: &Dug, rock: &Arc<Rock>) -> Self {
        let (piece, things) = Self::not_looked_at(dug, rock);
        piece.look(&things);
        piece
    }

    /// All of it but what is seen from where, and what there is to see: for [`Piece::look`].
    fn not_looked_at(dug: &Dug, rock: &Arc<Rock>) -> (Self, Vec<Thing>) {
        let own = Joined::of(vec![rock.clone()]);
        let len = |n: usize| (0.0, own.ways[n].len());
        let dress: Vec<Dress> = par_rows(own.ways.len(), |n| own.dress(n, len(n)));
        let small = small_blocks(&own.ways, |n| dress[n].clone());
        let touched = rock.touched(&small);
        let (chunks, blocks) = put_rock(&*own.parts[0], &touched, &small);
        let shown: Vec<(f64, f64)> = (0..own.ways.len()).map(len).collect();
        let put = Put {
            rock: chunks,
            track: draw_track_by(&own, &dress, &shown, PutStretch::of),
        };
        let track = put.track.iter().map(|t| (t.mid, &t.spots, &t.lights));
        let mut things = things(put.rock.iter().map(|c| c.0), track);
        let first_door = things.len();
        let mut doors = Vec::new();
        for (l, w) in dug.lines.iter().zip(&own.ways) {
            for (end, s) in [(l.from, 0.0), (l.to, w.len())] {
                let End::Door(d) = end else { continue };
                let d = &dug.doors[d];
                let next = if d.upper == dug.id { d.lower } else { d.upper };
                let f = w.at(s);
                let up = [0.0, 1.0, 2.0];
                let spots = up
                    .iter()
                    .flat_map(|y| [-1.2, 0.0, 1.2].map(|x| f.pos + f.right * x + DVec3::Y * *y));
                things.push(Thing::Stands(spots.collect()));
                doors.push((next, f.pos));
            }
        }
        let along = |w: &Way| {
            let n = (w.len() / RAILS).ceil().max(1.0) as usize;
            let at = |i: usize| w.at(w.len() * i as f64 / n as f64).pos;
            (0..=n).map(at).collect::<Vec<_>>()
        };
        let piece = Self {
            id: dug.id,
            blocks: Arc::new(blocks),
            passages: Arc::new(passages(&own)),
            middle: dug.heart.c,
            chunks: put.rock.iter().map(|c| chunk_of(c.0)).collect(),
            sights: OnceLock::new(),
            rails: own.ways.iter().flat_map(along).collect(),
            put: Mutex::new(put),
            small,
            touched,
            doors,
            first_door,
            rock: rock.clone(),
        };
        (piece, things)
    }

    /// Finds out what of it is seen from where.
    fn look(&self, things: &[Thing]) {
        let own = Joined::of(vec![self.rock.clone()]);
        let from: Vec<_> = (own.ways.iter().enumerate())
            .map(|(n, w)| (n, 0.0, w.len()))
            .collect();
        // (Nobody else looks for it.)
        let _ = self.sights.set(sights(&own, &from, things));
    }

    /// Whether it is known what is seen from where.
    fn looked_at(&self) -> bool {
        self.sights.get().is_some()
    }

    /// All there is to see.
    fn all(&self) -> Seen {
        Seen::all(self.first_door + self.doors.len())
    }

    /// What is seen from `eye`, if it is near its rails ([`Sights::from`]).
    fn seen(&self, eye: DVec3) -> Option<Seen> {
        if let Some(sights) = self.sights.get() {
            return sights.from(eye);
        }
        let near = |p: &DVec3| p.distance(eye) <= Sights::REACHES;
        self.rails.iter().any(near).then(|| self.all())
    }

    fn put(&self) -> MutexGuard<'_, Put> {
        self.put.lock().expect("its meshes")
    }
}

/// All meshes of a place, put away.
#[derive(Default)]
struct Put {
    /// Each about its spot.
    rock: Vec<(DVec3, Packed)>,
    track: Vec<PutStretch>,
}

/// See [`Stretch`].
struct PutStretch {
    mid: DVec3,
    rails: Packed,
    wood: Packed,
    far: Packed,
    lamps: Option<Packed>,
    lantern: Option<Packed>,
    lights: Vec<Light>,
    spots: Vec<DVec3>,
    tnt: Vec<FullCart>,
}

impl PutStretch {
    fn of(t: Stretch) -> Self {
        Self {
            mid: t.mid,
            rails: Packed::of(&t.rails),
            wood: Packed::of(&t.wood),
            far: Packed::of(&t.far),
            lamps: t.lamps.as_ref().map(Packed::of),
            lantern: t.lantern.as_ref().map(Packed::of),
            lights: t.lights,
            spots: t.spots,
            tnt: t.tnt,
        }
    }
}

/// The chunks of rock that some places have a say in together.
pub struct Joint {
    /// The places, in order.
    pub of: Vec<Id>,
    /// Each with its spot.
    chunks: Vec<(Key, DVec3, Packed)>,
    blocks: Arc<Blocks>,
}

impl Joint {
    fn of(pieces: &[Arc<Piece>], keys: &BTreeSet<Key>) -> Self {
        let rock = Joined::of(pieces.iter().map(|p| p.rock.clone()).collect());
        let small = pieces.iter().flat_map(|p| &p.small).copied().collect();
        let (chunks, blocks) = put_rock(&rock, keys, &small);
        Self {
            of: pieces.iter().map(|p| p.id).collect(),
            chunks: (chunks.into_iter())
                .map(|(mid, put)| (chunk_of(mid), mid, put))
                .collect(),
            blocks: Arc::new(blocks),
        }
    }
}

/// Some places, and the chunks they have a say in together.
type Together = (Vec<Arc<Piece>>, BTreeSet<Key>);

/// Which chunks a place shares with which of the others: for every set of places that have a say
/// in one together, those chunks.
fn shared(own: &Arc<Piece>, others: &[Arc<Piece>]) -> Vec<Together> {
    let mut out: BTreeMap<Vec<Id>, Together> = BTreeMap::new();
    for key in &own.touched {
        let with = others.iter().filter(|o| o.touched.contains(key));
        let mut all: Vec<Arc<Piece>> = with.chain([own]).cloned().collect();
        if all.len() > 1 {
            all.sort_by_key(|p| p.id);
            let ids = all.iter().map(|p| p.id).collect();
            let of = out.entry(ids).or_insert((all, BTreeSet::new()));
            of.1.insert(*key);
        }
    }
    out.into_values().collect()
}

/// Where the digging threads put what they made, and the game finds it.
#[derive(Default)]
struct Shelf {
    pieces: BTreeMap<Id, Arc<Piece>>,
    joints: Vec<Arc<Joint>>,
}

fn open(shelf: &Mutex<Shelf>) -> MutexGuard<'_, Shelf> {
    // (Nothing is dug while it is held, so nothing breaks off there.)
    shelf.lock().expect("the shelf")
}

/// Makes a place and its doors to those that are there; what is seen from where is for later.
fn make(shelf: &Mutex<Shelf>, dug: &Dug, rock: &Arc<Rock>) -> Later {
    let (own, things) = Piece::not_looked_at(dug, rock);
    let own = Arc::new(own);
    let others: Vec<Arc<Piece>> = {
        let mut on = open(shelf);
        let others = on.pieces.values().filter(|p| p.id != own.id).cloned();
        let others = others.collect();
        on.joints.retain(|j| !j.of.contains(&own.id));
        on.pieces.insert(own.id, own.clone());
        others
    };
    for (pieces, keys) in shared(&own, &others) {
        let joint = Arc::new(Joint::of(&pieces, &keys));
        let mut on = open(shelf);
        // (Two places that are done at the same time both make their door.)
        if on.joints.iter().all(|j| j.of != joint.of) {
            on.joints.push(joint);
        }
    }
    Box::new(move || own.look(&things))
}

/// Frees what is no longer needed on a thread of its own: a place is some hundreds of megabytes,
/// and to free them takes longer than a picture may.
#[derive(Resource)]
struct Bin(std::sync::mpsc::Sender<Box<dyn std::any::Any + Send>>);

impl Default for Bin {
    fn default() -> Self {
        let (put, take) = std::sync::mpsc::channel::<Box<dyn std::any::Any + Send>>();
        let thread = std::thread::Builder::new().name("bin".into());
        let empty = move || {
            super::digging::stand_back();
            for what in take {
                let t = std::time::Instant::now();
                drop(what);
                slow("freeing", t);
            }
        };
        thread.spawn(empty).expect("a thread");
        Self(put)
    }
}

impl Bin {
    fn put(&self, what: impl Send + 'static) {
        // (Its thread ends with the game.)
        let _ = self.0.send(Box::new(what));
    }
}

/// Says in the log what took longer than a picture has room for.
fn slow(what: &str, since: std::time::Instant) {
    let ms = since.elapsed().as_secs_f64() * 1e3;
    if ms > 3.0 {
        info!("{what} took {ms:.1} ms");
    }
}

// ---- The ride ----

/// Whether the ride waits, and for what.
#[derive(Resource, Default)]
pub struct Wait {
    /// A ride cannot begin yet: since when, seconds of the clock on the wall.
    digging: Option<f32>,
    /// The ride has been laid since it last could begin.
    begun: bool,
    /// The place that is late, and since when.
    late: Option<(Id, f32)>,
    /// The wait has stopped the time.
    held: bool,
}

impl Wait {
    fn waits(&self) -> bool {
        self.digging.is_some() || self.late.is_some()
    }
}

/// A place on the graphics card.
struct Up {
    piece: Arc<Piece>,
    root: Entity,
    /// The entities of each of its things; those of a joint of its chunks.
    things: Vec<Vec<Entity>>,
    seen: Seen,
    done: bool,
    /// Its meshes have been given away, not copied: it cannot be brought up again.
    given: bool,
}

/// Something of [`Joint`] on the graphics card.
struct UpJoint {
    joint: Arc<Joint>,
    root: Entity,
    middle: DVec3,
    chunks: Vec<Entity>,
    seen: Vec<bool>,
}

impl UpJoint {
    fn done(&self) -> bool {
        self.chunks.len() == self.joint.chunks.len()
    }
}

#[derive(Resource)]
struct Shown {
    shelf: Arc<Mutex<Shelf>>,
    up: BTreeMap<Id, Up>,
    joints: Vec<UpJoint>,
    /// Which joint draws a chunk.
    by: HashMap<Key, usize>,
    /// Entities to be let go.
    gone: Vec<Entity>,
    /// Places let go, for the bin.
    spent: Vec<Arc<Piece>>,
    looked: f32,
    /// What has changed since the rock was last put together.
    stale: bool,
}

impl Default for Shown {
    fn default() -> Self {
        Self {
            shelf: Default::default(),
            up: BTreeMap::new(),
            joints: Vec::new(),
            by: HashMap::new(),
            gone: Vec::new(),
            spent: Vec::new(),
            looked: f32::NEG_INFINITY,
            stale: true,
        }
    }
}

impl Shown {
    fn there(&self, id: Id) -> bool {
        self.up.get(&id).is_some_and(|u| u.done)
    }
    /// That, and it is known what is seen of it from where.
    fn looked_at(&self, id: Id) -> bool {
        (self.up.get(&id)).is_some_and(|u| u.done && u.piece.looked_at())
    }

    /// Lets a place go from the graphics card.
    fn let_go(&mut self, id: Id) {
        if let Some(up) = self.up.remove(&id) {
            self.gone.push(up.root);
            self.gone.extend(up.things.into_iter().flatten());
            self.spent.push(up.piece);
            self.stale = true;
        }
    }

    /// Settles which joint draws which chunk: the one with the most places that are there.
    fn settle(&mut self) {
        let there = |j: &UpJoint| j.joint.of.iter().filter(|id| self.there(**id)).count();
        let there = |j: &UpJoint| if j.done() { there(j) } else { 0 };
        let most: Vec<usize> = self.joints.iter().map(there).collect();
        let mut by: HashMap<Key, usize> = HashMap::new();
        for (n, j) in self.joints.iter().enumerate().filter(|(n, _)| most[*n] > 1) {
            for (key, ..) in &j.joint.chunks {
                let old = by.entry(*key).or_insert(n);
                if most[n] > most[*old] {
                    *old = n;
                }
            }
        }
        self.by = by;
    }
}

fn mine(seed: u64, cli: &crate::CliOptions, shelf: &Arc<Mutex<Shelf>>) -> Endless {
    let hands = super::digging::hands(cli);
    info!("mine {seed}: dug on {hands} threads");
    let shelf = shelf.clone();
    let also = Arc::new(move |dug: &Dug, rock: &Arc<Rock>| Some(make(&shelf, dug, rock)));
    let crew = Crew::new(hands, super::digging::stand_back);
    let set = Settings {
        vary: cli.vary,
        ..Settings::default()
    };
    if cli.vary != Default::default() {
        info!("more kinds of curve: {:?}", cli.vary);
    }
    Endless::with(seed, set, Some(Digging::default()), crew, Some(also))
}

fn begin(
    seed: Res<RunSeed>,
    cli: Res<crate::CliOptions>,
    shown: Res<Shown>,
    mut wait: ResMut<Wait>,
    mut virt: ResMut<Time<Virtual>>,
    mut commands: Commands,
) {
    let mine = mine(seed.0, &cli, &shown.shelf);
    commands.insert_resource(Choices::Endless(Box::new(mine)));
    wait.digging = Some(0.0);
    wait.held = true;
    virt.pause();
}

/// Holds the time while the ride waits, and lets it go on when nothing else holds it. A run that
/// was begun again waits until it can.
fn hold(
    mut wait: ResMut<Wait>,
    seed: Res<RunSeed>,
    choices: Res<Choices>,
    track: Res<TrackState>,
    paused: Res<Paused>,
    real: Res<Time<Real>>,
    mut virt: ResMut<Time<Virtual>>,
) {
    let Choices::Endless(mine) = &*choices else {
        return;
    };
    let empty = track.track.is_empty();
    wait.begun |= !empty && wait.digging.is_none();
    if wait.digging.is_none() && (mine.seed != seed.0 || (wait.begun && empty)) {
        *wait = Wait {
            digging: Some(real.elapsed_secs()),
            held: wait.held,
            ..default()
        };
    }
    if wait.waits() {
        wait.held = true;
        if !virt.is_paused() {
            virt.pause();
        }
    } else if std::mem::take(&mut wait.held) && !paused.0 {
        virt.unpause();
    }
}

/// Keeps the mine in step with the cart: what is dug, what is kept, whether the ride can go on.
#[allow(clippy::too_many_arguments)]
fn keep_up(
    mut choices: ResMut<Choices>,
    mut shown: ResMut<Shown>,
    mut wait: ResMut<Wait>,
    track: Res<TrackState>,
    cart: Res<CartSim>,
    crash: Res<Crash>,
    seed: Res<RunSeed>,
    cli: Res<crate::CliOptions>,
    real: Res<Time<Real>>,
    bin: Res<Bin>,
) {
    let Choices::Endless(own) = &mut *choices else {
        return;
    };
    let t = std::time::Instant::now();
    let now = real.elapsed_secs();
    if own.seed != seed.0 {
        let ids: Vec<Id> = shown.up.keys().copied().collect();
        ids.into_iter().for_each(|id| shown.let_go(id));
        let joints = std::mem::take(&mut shown.joints);
        for j in joints {
            shown.gone.push(j.root);
            shown.gone.extend(j.chunks);
        }
        // (The old mine's threads may still put something on the old shelf.)
        bin.put(std::mem::take(&mut shown.shelf));
        shown.stale = true;
        let new = mine(seed.0, &cli, &shown.shelf);
        bin.put(std::mem::replace(&mut **own, new));
    } else if now - shown.looked < EVERY {
        return;
    }
    shown.looked = now;
    let (track, s) = (&track.track, cart.cur.s);
    let wrong = own.ahead().wrong.len();
    let (new, gone) = own.dig(track, s);
    slow("what is to be dug", t);
    if !new.is_empty() {
        let near = own.near(track, s, 2000.0);
        for job in &new {
            let off = near.iter().find(|w| w.id == job.place());
            let off = off.map_or("not needed".into(), |w| format!("{:.0} m off", w.off));
            info!("{job:?} is there at {s:.0} m, {off}");
        }
    }
    for w in own.ahead().digger().went() {
        if let Job::Rock(id) = w.job {
            let (took, on) = (w.took, w.hands / w.took.max(0.01));
            let what = if w.later { "looks" } else { "rock" };
            info!("{what} of {id:?} took {took:.1} s, {on:.1} threads at it");
        }
    }
    for (job, why) in own.ahead().wrong.iter().skip(wrong) {
        error!("mine {}: {job:?}: {why}", own.seed);
    }
    if !gone.is_empty() || !new.is_empty() {
        let mut on = open(&shown.shelf);
        // (Lines are there before the rock is dug, and as long as it is wanted.)
        let known = |id: &Id| own.ahead().place(*id).is_some();
        let gone = on.pieces.extract_if(.., |id, _| !known(id));
        bin.put(gone.collect::<Vec<_>>());
        let gone = on.joints.extract_if(.., |j| !j.of.iter().any(&known));
        bin.put(gone.collect::<Vec<_>>());
    }
    if wait.digging.is_some() {
        let dug = |id: Id| open(&shown.shelf).pieces.contains_key(&id);
        let ready = own.ready(|w| match w.off <= FIRST {
            true => shown.looked_at(w.id),
            false => dug(w.id),
        });
        if ready && shown.joints.iter().all(UpJoint::done) {
            let since = wait.digging.take().unwrap_or(now);
            wait.begun = false;
            info!("mine {}: ready after {:.1} s", own.seed, now - since);
        }
    } else if !crash.active() {
        let late = own.late(track, s, |id| shown.there(id));
        match (late, wait.late) {
            (Some(id), None) => {
                warn!("LATE: {id:?} is not there at {s:.0} m; the ride stands still");
                wait.late = Some((id, now));
            }
            (None, Some((id, since))) => {
                warn!("{id:?} came {:.1} s late", now - since);
                wait.late = None;
            }
            _ => {}
        }
    }
}

/// What the places are painted with.
struct Paints {
    rock: Handle<StandardMaterial>,
    steel: Handle<Blended>,
    wood: Handle<Blended>,
    glass: Handle<Blended>,
    red: Handle<Blended>,
}

fn weighs(faces: u32) -> f64 {
    f64::from(faces) * 120.0 / 1e6
}

/// Brings places to the graphics card, a little each picture, the nearest first, and lets go
/// those that are behind.
#[allow(clippy::too_many_arguments)]
fn bring(
    mut shown: ResMut<Shown>,
    mut place: ResMut<Place>,
    choices: Res<Choices>,
    wait: Res<Wait>,
    track: Res<TrackState>,
    cart: Res<CartSim>,
    settings: Res<TerrainSettings>,
    cli: Res<crate::CliOptions>,
    mut paints: Local<Option<Paints>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut plain: ResMut<Assets<StandardMaterial>>,
    mut materials: ResMut<Assets<Blended>>,
    (bin, mut commands): (Res<Bin>, Commands),
) {
    let Choices::Endless(own) = &*choices else {
        return;
    };
    let shown = &mut *shown;
    if !shown.spent.is_empty() {
        bin.put(std::mem::take(&mut shown.spent));
    }
    let t = std::time::Instant::now();
    let paints = paints.get_or_insert_with(|| Paints {
        rock: plain.add(flat_material(0.0, 1.0)),
        steel: materials.add(blended(flat_material(0.75, 0.45))),
        wood: materials.add(blended(flat_material(0.0, 0.95))),
        glass: materials.add(blended(lamp_glass())),
        red: materials.add(blended(lantern_glass())),
    });
    for _ in 0..DROP {
        let Some(e) = shown.gone.pop() else { break };
        commands.entity(e).despawn();
    }
    let (track, s) = (&track.track, cart.cur.s);
    let far = if wait.digging.is_some() {
        BEFORE
    } else {
        AHEAD
    };
    let mut wanted: Vec<Id> = own.near(track, s, far).iter().map(|w| w.id).collect();
    let laid = own.ways().map(|w| w.reach(track));
    wanted.extend(laid.into_iter().flatten().map(|(rail, _)| rail.0));

    // Behind the cart, and out of sight.
    let on = open(&shown.shelf);
    let pieces: Vec<(Id, Arc<Piece>)> = on.pieces.iter().map(|(id, p)| (*id, p.clone())).collect();
    let joints: Vec<Arc<Joint>> = on.joints.clone();
    drop(on);
    let dark = |u: &Up| (0..u.things.len()).all(|n| !u.seen.has(n));
    let known = |id: &Id| pieces.iter().any(|p| p.0 == *id);
    let old: Vec<Id> = (shown.up.iter())
        .filter(|(id, u)| {
            // (One whose meshes are given away stays until nobody can come to it.)
            let spare = !u.given || !known(id);
            !wanted.contains(id) && dark(u) && spare
        })
        .map(|(id, _)| *id)
        .collect();
    old.into_iter().for_each(|id| shown.let_go(id));

    slow("what is wanted", t);
    let t = std::time::Instant::now();
    let mut left = if wait.waits() { UPLOAD.1 } else { UPLOAD.0 };
    for id in &wanted {
        if left <= 0.0 {
            break;
        }
        let up = match shown.up.get_mut(id) {
            Some(up) if up.done => continue,
            Some(up) => up,
            None => {
                // (Not before the digger has handed it over: its doors are made last.)
                let has = own.ahead().place(*id).is_some_and(|p| p.rock.is_some());
                let piece = pieces.iter().find(|p| p.0 == *id && has);
                let Some((_, piece)) = piece else { continue };
                let root = commands.spawn(root(piece.middle, format!("Place {id:?}")));
                shown.up.entry(*id).or_insert(Up {
                    piece: piece.clone(),
                    root: root.id(),
                    things: Vec::new(),
                    seen: Seen::default(),
                    done: false,
                    given: false,
                })
            }
        };
        let drawn = &mut *up.piece.put();
        // (Those a ride begins in are needed again when it does: copied. Any other is given.)
        let keep = own.ahead().keeps(*id) || wait.digging.is_some();
        up.given |= !keep;
        let (rock, track) = (drawn.rock.len(), drawn.track.len());
        while left > 0.0 && up.things.len() < rock + track {
            let n = up.things.len();
            let mut hung = Vec::new();
            let mut p = Hang {
                commands: &mut commands,
                meshes: &mut meshes,
                keep,
                root: up.root,
                middle: up.piece.middle,
                left: &mut left,
                hung: &mut hung,
            };
            if let Some(c) = drawn.rock.get_mut(n) {
                p.rock(c.0, &mut c.1, paints, settings.cast_shadows);
            } else {
                let t = &mut drawn.track[n - rock];
                p.thing(
                    "Rails",
                    &mut t.rails,
                    &paints.steel,
                    t.mid,
                    (0.0, FULL),
                    true,
                );
                p.thing(
                    "Ties and timber",
                    &mut t.wood,
                    &paints.wood,
                    t.mid,
                    (0.0, FULL),
                    true,
                );
                p.thing(
                    "Track from afar",
                    &mut t.far,
                    &paints.wood,
                    t.mid,
                    (FULL, FAR),
                    false,
                );
                if let Some(m) = &mut t.lamps {
                    p.thing("Lamps", m, &paints.glass, t.mid, (0.0, FAR), false);
                }
                if let Some(m) = &mut t.lantern {
                    p.thing("Lamps", m, &paints.red, t.mid, (0.0, FAR), false);
                }
                for cart in &t.tnt {
                    p.tnt(cart.clone());
                }
            }
            up.things.push(hung);
        }
        if up.things.len() < rock + track {
            continue;
        }
        for t in &drawn.track {
            let at = (t.mid - up.piece.middle).as_vec3();
            for l in &t.lights {
                let mut hung = Vec::new();
                if !cli.no_lamps {
                    let e = commands.spawn((lamp(at + l.at, l.kind, false), ChildOf(up.root)));
                    hung.push(e.id());
                }
                up.things.push(hung);
            }
        }
        up.done = true;
        shown.stale = true;
        if !keep {
            bin.put(std::mem::take(drawn));
        }
    }
    slow("bringing places up", t);
    let t = std::time::Instant::now();

    // The doors between places that are there.
    let there = |id: &Id| shown.up.get(id).is_some_and(|u| u.done);
    let of = |j: &Joint| j.of.iter().filter(|id| there(id)).count() > 1;
    let (stay, go): (Vec<UpJoint>, Vec<UpJoint>) =
        shown.joints.drain(..).partition(|j| of(&j.joint));
    shown.stale |= !go.is_empty();
    for j in go {
        shown.gone.push(j.root);
        shown.gone.extend(j.chunks);
    }
    shown.joints = stay;
    for joint in joints.iter().filter(|j| of(j)) {
        if left <= 0.0 {
            break;
        }
        let up = (shown.joints.iter()).position(|j| Arc::ptr_eq(&j.joint, joint));
        let up = up.unwrap_or_else(|| {
            let id = joint.of.iter().find(|id| there(id)).expect("one of them");
            let middle = shown.up[id].piece.middle;
            let root = commands.spawn(root(middle, format!("Door {:?}", joint.of)));
            shown.joints.push(UpJoint {
                joint: joint.clone(),
                root: root.id(),
                middle,
                seen: vec![false; joint.chunks.len()],
                chunks: Vec::new(),
            });
            shown.joints.len() - 1
        });
        let up = &mut shown.joints[up];
        if up.done() {
            continue;
        }
        while left > 0.0 && !up.done() {
            let (_, mid, mesh) = &joint.chunks[up.chunks.len()];
            let mut p = Hang {
                keep: true,
                commands: &mut commands,
                meshes: &mut meshes,
                root: up.root,
                middle: up.middle,
                left: &mut left,
                hung: &mut up.chunks,
            };
            p.rock(*mid, &mut mesh.clone(), paints, settings.cast_shadows);
        }
        // (Until then the places draw their own rock there, as before the door was known.)
        shown.stale |= up.done();
    }

    if std::mem::take(&mut shown.stale) {
        shown.settle();
        let there: Vec<Arc<Piece>> = (shown.up.values())
            .filter(|u| u.done)
            .map(|u| u.piece.clone())
            .collect();
        let joints = shown.by.iter();
        let joints = joints.map(|(k, n)| (*k, shown.joints[*n].joint.blocks.clone()));
        bin.put(place.round(&there, joints.collect()));
        let ids: Vec<Id> = there.iter().map(|p| p.id).collect();
        info!(
            "places round the cart at {s:.0} m: {ids:?}; {} doors, {} pieces made",
            shown.joints.len(),
            pieces.len()
        );
    }
    slow("doors and the rock round the cart", t);
    if !pieces.is_empty() {
        bin.put((pieces, joints));
    }
}

/// Where in the endless mine a cart is, to find it again: the place, the line of it, and the spot
/// in the mine's own metres.
pub fn whereabouts(choices: &Choices, track: &Track, s: f64) -> Option<String> {
    let Choices::Endless(own) = choices else {
        return None;
    };
    let ((id, line), at) = own.place(track, s)?;
    let p = own.standing().back(track.eval(s)?.pos);
    let (i, j, k) = id;
    Some(format!(
        "place {i},{j},{k}, line {line} at its {at:.0} m, spot {:.1}:{:.1}:{:.1}; the place by itself: `--place {i},{j},{k} --over {line}`",
        p.x, p.y, p.z
    ))
}

/// Where things of a place hang, about the middle of it.
#[derive(Component)]
struct Hangs(DVec3);

fn root(middle: DVec3, name: String) -> impl Bundle {
    (
        Name::new(name),
        Hangs(middle),
        Transform::default(),
        Visibility::Inherited,
    )
}

/// Hangs meshes under a root, hidden until they are seen.
struct Hang<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    meshes: &'a mut Assets<Mesh>,
    root: Entity,
    middle: DVec3,
    /// The meshes are needed again: copied.
    keep: bool,
    left: &'a mut f64,
    hung: &'a mut Vec<Entity>,
}

impl Hang<'_, '_, '_> {
    fn hang(
        &mut self,
        name: &'static str,
        put: &mut Packed,
        at: DVec3,
        casts: bool,
        more: impl Bundle,
    ) {
        let count = put.faces();
        *self.left -= weighs(count);
        let mesh = put.mesh();
        if !self.keep {
            *put = Packed::default();
        }
        let mut e = self.commands.spawn((
            Name::new(name),
            Triangles(count),
            Mesh3d(self.meshes.add(mesh)),
            Transform::from_translation((at - self.middle).as_vec3()),
            Visibility::Hidden,
            ChildOf(self.root),
            more,
        ));
        if !casts {
            e.insert(NotShadowCaster);
        }
        self.hung.push(e.id());
    }
    /// A cart full of TNT: `tnt_cart` builds it there.
    fn tnt(&mut self, cart: FullCart) {
        let middle = self.middle;
        let e = self.commands.spawn((
            Name::new("TNT cart"),
            FullCartAt { cart, middle },
            Transform::default(),
            Visibility::Hidden,
            ChildOf(self.root),
        ));
        self.hung.push(e.id());
    }
    fn rock(&mut self, at: DVec3, put: &mut Packed, paints: &Paints, casts: bool) {
        let looks = (
            MeshMaterial3d(paints.rock.clone()),
            VisibilityRange::abrupt(0.0, FAR),
        );
        self.hang("Rock", put, at, casts, looks);
    }
    fn thing(
        &mut self,
        name: &'static str,
        put: &mut Packed,
        paint: &Handle<Blended>,
        at: DVec3,
        (from, to): (f32, f32),
        casts: bool,
    ) {
        let looks = (MeshMaterial3d(paint.clone()), range(from, to));
        self.hang(name, put, at, casts, looks);
    }
}

/// Stands every place where the world has it: they lie as they are in the mine, all alike.
fn stand(
    choices: Res<Choices>,
    offset: Res<WorldOffset>,
    mut place: ResMut<Place>,
    mut roots: Query<(&Hangs, &mut Transform)>,
) {
    let Choices::Endless(own) = &*choices else {
        return;
    };
    let stand = own.standing();
    // (The rock is asked where it stands now: a ride is laid after its first place is there.)
    place.stands_so(stand);
    for (hangs, mut at) in &mut roots {
        let to = Transform {
            translation: offset.render(stand.out(hangs.0)),
            rotation: stand.turn.as_quat(),
            ..default()
        };
        // (Written only when it changes: a thousand things hang on it.)
        if *at != to {
            *at = to;
        }
    }
}

/// What is seen of every place from `eye`: from the rails it is at, and through every door that
/// is seen from there, or from the next door, what is seen from that one.
fn seen_from(pieces: &BTreeMap<Id, &Piece>, eye: DVec3) -> BTreeMap<Id, Seen> {
    let mut out: BTreeMap<Id, Seen> = BTreeMap::new();
    let mut open: Vec<Id> = Vec::new();
    for (id, p) in pieces {
        if let Some(seen) = p.seen(eye) {
            out.insert(*id, seen);
            open.push(*id);
        }
    }
    let mut been: BTreeSet<(Id, usize)> = BTreeSet::new();
    while let Some(id) = open.pop() {
        for (n, (next, at)) in pieces[&id].doors.iter().enumerate() {
            let Some(beyond) = pieces.get(next) else {
                continue;
            };
            let near = at.distance(eye) < FAR as f64;
            if !near || !out[&id].has(pieces[&id].first_door + n) || !been.insert((id, n)) {
                continue;
            }
            if let Some(seen) = beyond.seen(*at) {
                out.entry(*next).or_default().join(&seen);
                open.push(*next);
            }
        }
    }
    out
}

/// Shows what can be seen from where the camera is, and hides the rest.
#[allow(clippy::too_many_arguments)]
fn show_seen(
    mut shown: ResMut<Shown>,
    choices: Res<Choices>,
    crash: Res<Crash>,
    showroom: Res<super::camera::Showroom>,
    cli: Res<crate::CliOptions>,
    offset: Res<WorldOffset>,
    camera: Single<&Transform, With<super::camera::ChaseCamera>>,
    mut parts: Query<&mut Visibility, Without<PlaceLamp>>,
    mut lamps: Query<&mut PlaceLamp>,
) {
    let Choices::Endless(own) = &*choices else {
        return;
    };
    let t = std::time::Instant::now();
    let shown = &mut *shown;
    let eye = own
        .standing()
        .back(offset.0 + camera.translation.as_dvec3());
    let pieces: BTreeMap<Id, &Piece> = (shown.up.iter())
        .filter(|(_, u)| u.done)
        .map(|(id, u)| (*id, &*u.piece))
        .collect();
    let mut seen = match crash.active() || showroom.on || cli.show_all {
        true => BTreeMap::new(),
        false => seen_from(&pieces, eye),
    };
    // (Farther from all rails than the rider's camera goes anything may be seen.)
    if seen.is_empty() {
        seen = pieces.iter().map(|(id, p)| (*id, p.all())).collect();
    }
    let see = |on: bool| {
        if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    for (n, j) in shown.joints.iter_mut().enumerate() {
        for (k, (key, ..)) in j.joint.chunks.iter().enumerate() {
            // Seen by any of its places; one that none of them has a face in, by any at all.
            let mut has = None;
            let of = |id: &Id| Some((seen.get(id)?, &shown.up.get(id)?.piece));
            for (s, p) in j.joint.of.iter().filter_map(of) {
                let own = p.chunks.iter().position(|c| c == key);
                has = match (own, has) {
                    (Some(c), has) => Some(has.unwrap_or(false) || s.has(c)),
                    (None, has) => has,
                };
            }
            let any = j.joint.of.iter().any(|id| seen.contains_key(id));
            let want = shown.by.get(key) == Some(&n) && has.unwrap_or(any);
            if std::mem::replace(&mut j.seen[k], want) != want {
                if let Ok(mut v) = parts.get_mut(j.chunks[k]) {
                    *v = see(want);
                }
            }
        }
    }
    let by = &shown.by;
    for (id, up) in shown.up.iter_mut().filter(|(_, u)| u.done) {
        let mut now = seen.remove(id).unwrap_or_default();
        for (n, key) in up.piece.chunks.iter().enumerate() {
            if by.contains_key(key) {
                now.hide(n);
            }
        }
        for n in now.changed(&up.seen) {
            let on = now.has(n);
            for e in up.things.get(n).into_iter().flatten() {
                if let Ok(mut lamp) = lamps.get_mut(*e) {
                    lamp.seen = on;
                } else if let Ok(mut v) = parts.get_mut(*e) {
                    *v = see(on);
                }
            }
        }
        up.seen = now;
    }
    slow("what is seen", t);
}

// ---- The words while a mine is dug ----

#[derive(Component)]
struct Words;

fn spawn_words(mut commands: Commands) {
    let all = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    commands
        .spawn((
            Name::new("Digging"),
            Words,
            all,
            BackgroundColor(Color::BLACK),
            // (Under the menus.)
            GlobalZIndex(-1),
        ))
        .with_child((
            Text::new(""),
            TextFont {
                font_size: FontSize::Px(24.0),
                ..default()
            },
            TextColor(Color::srgb(0.92, 0.92, 0.9)),
        ));
}

/// "Digging the mine", while it is longer than a blink.
fn say(
    wait: Res<Wait>,
    seed: Res<RunSeed>,
    real: Res<Time<Real>>,
    mut words: Single<(&mut Visibility, &Children), With<Words>>,
    mut texts: Query<&mut Text>,
) {
    let since = wait.digging.map(|t| real.elapsed_secs() - t);
    let (up, children) = &mut *words;
    let want = match since {
        Some(_) => Visibility::Inherited,
        None => Visibility::Hidden,
    };
    if **up != want {
        **up = want;
    }
    let says = match since {
        Some(t) if t > 0.5 => format!("Digging mine {} ... {t:.0} s", seed.0),
        _ => String::new(),
    };
    for child in children.iter() {
        if let Ok(mut text) = texts.get_mut(child) {
            if text.0 != says {
                text.0.clone_from(&says);
            }
        }
    }
}
