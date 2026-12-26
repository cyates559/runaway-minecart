//! One place of the new mine to ride (round `mine-2`, `--place`). `minecart_gen::mine` lays its
//! lines, digs its rock and says what stands along them; that is done before the window opens
//! ([`Place::dig`]). Here it is drawn with the game's own rails, ties, timber, gravel and lamps:
//! in full near the camera, in plain boxes farther off, and the rock in three sizes of cells.
//!
//! Of all that, only what can be seen from the rails by the camera is drawn (`rock::Sights`).
//!
//! The ride goes over some of the place's lines one after the other (`mine::Ride`). The place
//! stands twice: as it lies for the line the cart is on, and, turned and moved, as it lies for
//! the next one (or still for the last), wherever the cart is near the doorway between the two.
//!
//! With `--mine` it is several places as they lie beside each other, and the ride goes out of
//! one through a door into the next (round `mine-3`, `mine::joined`): one place here is but the
//! shortest of those.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use avian3d::prelude::{LinearVelocity, RigidBody};
use bevy::camera::visibility::{VisibilityRange, VisibilitySystems, VisibleEntities};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use glam::DVec3;
use minecart_gen::camera::par_rows;
use minecart_gen::density::{level_basis, BedJoints, DensityParams};
use minecart_gen::halls::Opens;
use minecart_gen::mine::choose::{every_way, Choosing};
use minecart_gen::mine::dress::{Dress, Lamp, LAMP_DEEP};
use minecart_gen::mine::joined::{Joined, Lines, MINES};
use minecart_gen::mine::rock::{
    fineness, full_track, Budget, Cost, Digging, Fineness, Seen, Sights, Thing, CHUNK, LEVELS,
};
use minecart_gen::mine::{End, Id, Ride, Settings, Standing, Stands, NAMED};
use minecart_gen::space::{SpaceLayout, SpaceParams};
use minecart_gen::timber::{Beam, TIE_UNDERSIDE, TIMBER};
use minecart_gen::track::{
    Hazard, HazardKind, Node, NodeId, NodeKind, Piece, Sample, Segment, SegmentId, SegmentInfo,
    Show, Track,
};
use minecart_gen::yard;
use minecart_gen::SAMPLE_SPACING;

use super::blend::{blended, Blended};
use super::cart::CartSim;
use super::coarser::Shown;
use super::derail::{Crash, DerailSet, Ragdoll};
use super::lighting::{LAMP_COLOR, LAMP_INTENSITY, LAMP_RANGE};
use super::meshes::{flat_material, FlatMesh};
use super::terrain::{to_bevy_mesh, BallastLook, RockChunk, TerrainSettings};
use super::timber::{crib_under, draw_beams, timber_color};
use super::track::{
    build_rails, build_ties, steel_shade, Siblings, TrackState, GAUGE_HALF, LAMP_SOURCE_RADIUS,
    RAIL_HEIGHT, TIE_HALF_LEN, TIE_HALF_WIDTH, TIE_SPACING, TIE_THICKNESS,
};
use super::world::{Pace, WorldOffset};

pub struct PlacePlugin;

impl Plugin for PlacePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WreckRock>()
            .add_systems(Startup, spawn_place.run_if(resource_exists::<Place>))
            .add_systems(
                FixedUpdate,
                rock_for_wreck
                    .after(DerailSet)
                    .run_if(resource_exists::<Place>),
            )
            .add_systems(
                Update,
                stand_place
                    .before(super::camera::CameraSet)
                    .run_if(resource_exists::<Place>),
            )
            .add_systems(
                Update,
                (show_seen, super::coarser::coarsen, light_lamps)
                    .chain()
                    .after(super::camera::CameraSet)
                    .run_if(resource_exists::<Place>),
            )
            .add_systems(
                PostUpdate,
                count_view
                    .after(VisibilitySystems::CheckVisibility)
                    .run_if(resource_exists::<Place>),
            )
            .add_systems(
                Update,
                change_pace
                    .run_if(super::tester_notes::note_box_closed)
                    .run_if(resource_exists::<Place>),
            );
    }
}

/// How fast time runs in a place unless told otherwise, so that there is time to look, and how
/// far [`SLOWER`] and [`FASTER`] and a pad's LB and RB take it.
pub const PACE: f32 = 0.6;
const PACES: (f32, f32) = (0.2, 1.0);
/// The letters first: every keyboard has those (the user's has no minus and plus).
const SLOWER: [KeyCode; 4] = [
    KeyCode::KeyZ,
    KeyCode::PageDown,
    KeyCode::Minus,
    KeyCode::NumpadSubtract,
];
const FASTER: [KeyCode; 4] = [
    KeyCode::KeyX,
    KeyCode::PageUp,
    KeyCode::Equal,
    KeyCode::NumpadAdd,
];

/// A stretch of track is drawn in full this near, metres to its middle, times its detail; plain
/// boxes from there on.
const FULL: f32 = 26.0;
/// The most triangles of a place there may be in view at once (the user's limit for a picture
/// is 500,000), and how high and low the detail may go for it (`Sights::detail`).
const BUDGET: usize = 480_000;
const DETAIL: (f64, f64) = (0.8, 1.9);
/// Nothing is drawn past this (the fog hides it).
pub const FAR: f32 = 205.0;
/// How gradually one size of rock or one kind of track gives way to the next, metres.
const FADE: f32 = 5.0;
/// The length of track in one mesh, metres.
const STRETCH: f64 = 12.0;
/// The rock is there for a wreck to hit in cubes this big, metres: those this near to any part
/// of it, or to where that will be this many seconds on.
const BLOCK: f64 = 6.4;
const WRECK: (f64, [f64; 4]) = (2.5, [0.0, 0.12, 0.25, 0.4]);
/// A lamp out in the open is brighter than the game's in their drifts: strength and reach.
const OPEN_LAMP: (f32, f32) = (260_000.0, 18.0);
/// A lamp far from the eye lights a smaller patch: that near and nearer it has its whole reach,
/// that far and farther only so much of it, and past the last it is but a speck of light. At
/// 4K the lamps are nearly all that a picture of the place costs, each by the patch it lights.
const LAMP_FADE: (f32, f32) = (25.0, 80.0);
const LAMP_FAR: f32 = 10.0;
const LAMP_OFF: f32 = 170.0;
/// Two lines share their ties near a switch: this much of either.
const SWITCH: f64 = 40.0;

/// The ways over the lines of the place, where every switch works (`--choose-ways`, round
/// `mine-4`): the track is laid by them in place of the lap.
#[derive(Resource)]
pub struct Choices(pub Choosing);

/// The place that is ridden.
#[derive(Resource)]
pub struct Place {
    /// Until the game starts, which has it as [`Choices`].
    pub choosing: Option<Choosing>,
    pub ride: &'static Ride,
    pub rock: Joined,
    /// The rock in its finest cells for a wreck to hit, in cubes of [`BLOCK`] metres:
    /// triangles from the middle of each.
    blocks: Blocks,
    /// Drawn once the game has started.
    drawn: Option<Drawn>,
    /// What can be seen from where along the rails: the chunks of rock, the stretches of
    /// track, the lamps, numbered on in the order of `drawn` ([`Part`]).
    sights: Sights,
    /// [`Drawn::swung`].
    swung: f64,
    stands: Stands,
}

type Blocks = HashMap<[i32; 3], Arc<Vec<[f32; 3]>>>;

fn block(p: DVec3) -> [i32; 3] {
    (p / BLOCK).floor().as_ivec3().to_array()
}

/// The blocks of rock that stand round the wreck of a crash (its number).
#[derive(Resource, Default)]
struct WreckRock {
    crash: u64,
    there: HashSet<(usize, [i32; 3])>,
}

/// Everything that is drawn of a place.
pub struct Drawn {
    pub rock: Vec<RockChunkMeshes>,
    pub track: Vec<Stretch>,
    /// The most triangles of it that are in view from any spot of the rails.
    pub in_view: usize,
    /// What all distances are taken times when the rider looks round zoomed out, and the most
    /// triangles in view then ([`super::coarser`]).
    pub swung: (f64, usize),
}

pub struct RockChunkMeshes {
    /// Its distances of `LEVELS` are taken times this ([`BUDGET`]).
    pub detail: f64,
    pub mid: DVec3,
    pub levels: [Option<Mesh>; LEVELS.len()],
}

/// A stretch of a line, everything about its middle.
pub struct Stretch {
    /// [`FULL`] is taken times this for it ([`BUDGET`]).
    pub detail: f64,
    pub mid: DVec3,
    /// Spots of it, a couple of metres apart.
    pub spots: Vec<DVec3>,
    pub rails: Mesh,
    /// Ties, timber and gravel.
    pub wood: Mesh,
    /// The same with the rails, from far off.
    pub far: Mesh,
    pub lamps: Option<Mesh>,
    pub lights: Vec<(Vec3, bool)>,
}

impl Place {
    /// The place that `--place` asks for: one of [`NAMED`], or the place at `i,j,k` of the mine
    /// of `seed`, for which `over` must say which lines are ridden.
    pub fn named(name: &str, seed: Option<u64>, over: Option<&str>) -> Result<Place, String> {
        if let Some(n) = NAMED.iter().find(|n| n.name == name) {
            return Self::dig(
                seed.unwrap_or(n.seed),
                &[n.id],
                over.unwrap_or(n.over),
                false,
            );
        }
        let at: Vec<i64> = name
            .split(',')
            .filter_map(|v| v.trim().parse().ok())
            .collect();
        let (&[i, j, k], Some(over)) = (&at[..], over) else {
            let names: Vec<String> = (NAMED.iter())
                .map(|n| format!("  {:<8} {}", n.name, n.about))
                .collect();
            return Err(format!(
                "no place named {name}; there are\n{}\nor --place <i,j,k> --over <lines>",
                names.join("\n")
            ));
        };
        Self::dig(seed.unwrap_or(3), &[(i, j, k)], over, false)
    }

    /// The ride over several places that `--mine` asks for: one of [`MINES`]. With `choose`
    /// every switch of it works.
    pub fn mine(name: &str, choose: bool) -> Result<Place, String> {
        let Some(m) = MINES.iter().find(|m| m.name == name) else {
            let names: Vec<&str> = MINES.iter().map(|m| m.name).collect();
            return Err(format!(
                "no mine named {name}; there are: {}",
                names.join(", ")
            ));
        };
        Self::dig(m.seed, m.ids, m.over, choose)
    }

    /// Digs one place, or several with doors into each other, and lays the ride through as the game's lap. Takes some ten seconds and
    /// says what it is doing. `over`: see [`minecart_gen::mine::Dug::routes`].
    pub fn dig(seed: u64, ids: &[Id], over: &str, choose: bool) -> Result<Place, String> {
        let t = std::time::Instant::now();
        let took = || t.elapsed().as_secs_f64();
        println!("laying the tracks ...");
        let lines = Lines::lay(seed, ids, &Settings::default()).ok_or("no place to dig")?;
        let count = lines.all.lines.len();
        let (lines, ride, choosing) = if choose {
            let (lines, ride, choosing) = every_way(lines, over)?;
            (lines, ride, Some(choosing))
        } else {
            let (lines, ride) = lines.ride(over)?;
            (lines, ride, None)
        };
        println!(
            "{count} tracks in {:.0} s; digging the rock round them ...",
            took()
        );
        let rock = Joined::dig(seed, &lines, &Digging::default());
        println!(
            "dug after {:.0} s, {:.0} s of processor; building what you see ...",
            took(),
            worked()
        );
        if let Ok(ways) = std::env::var("MINECART_COUNT") {
            // Every way on the same rock, one after the other, and no window.
            for way in ways.split(',') {
                println!("WAY {way}");
                if !Fineness::choose(way) {
                    return Err("no such way to draw rock".into());
                }
                Drawn::new(&ride, &rock);
            }
            std::process::exit(0);
        }
        let (drawn, blocks, sights) = Drawn::new(&ride, &rock);
        println!(
            "ready after {:.0} s: {} chunks of rock, {} stretches of track, {} lamps, \
             {},000 triangles in view at most",
            took(),
            drawn.rock.len(),
            drawn.track.len(),
            drawn.track.iter().map(|t| t.lights.len()).sum::<usize>(),
            drawn.in_view / 1000,
        );
        Ok(Place {
            choosing,
            ride: ride.lay(),
            rock,
            blocks,
            swung: drawn.swung.0,
            drawn: Some(drawn),
            sights,
            stands: [None; 2],
        })
    }

    /// How deep in the rock a spot of the game's world lies, about metres; below 0 in the open.
    pub fn depth(&self, p: DVec3) -> f64 {
        self.ride.depth_in(|p| self.rock.deep(p), &self.stands, p)
    }

    /// The blocks of rock that come within `reach` of some spots of the world: which copy of
    /// the place and which block of it.
    fn blocks_near(&self, spots: &[DVec3], reach: f64) -> HashSet<(usize, [i32; 3])> {
        let mut out = HashSet::new();
        for (copy, s) in self.stands.iter().enumerate() {
            let Some(s) = s else { continue };
            for p in spots {
                let p = s.back(*p);
                let (a, b) = (
                    block(p - DVec3::splat(reach)),
                    block(p + DVec3::splat(reach)),
                );
                for x in a[0]..=b[0] {
                    for y in a[1]..=b[1] {
                        out.extend((a[2]..=b[2]).map(|z| (copy, [x, y, z])));
                    }
                }
            }
        }
        out.retain(|(_, k)| self.blocks.contains_key(k));
        out
    }

    /// A block of rock as it stands in the world.
    fn block(&self, (copy, key): (usize, [i32; 3])) -> Option<RockChunk> {
        let s = self.stands[copy].as_ref()?;
        let mid = (DVec3::from(key.map(f64::from)) + 0.5) * BLOCK;
        Some((s.out(mid), s.turn, self.blocks.get(&key)?.clone()))
    }

    /// Stands the copies of the place where the track wants them for a cart at `s`.
    pub fn stand(&mut self, track: &Track, s: f64) {
        self.stands = (self.ride).stands(yard::lap(), track, s, &self.stands);
    }

    pub fn stands(&self) -> impl Iterator<Item = &Standing> {
        self.stands.iter().flatten()
    }

    /// What all distances of a copy are taken times for an eye in the world.
    pub fn coarser(&self, copy: usize, eye: DVec3) -> f32 {
        let out = self.stands[copy].as_ref();
        let out = out.map_or(0.0, |s| self.sights.out(s.back(eye)));
        (1.0 - out * (1.0 - self.swung)) as f32
    }

    pub fn take_drawn(&mut self) -> Option<Drawn> {
        self.drawn.take()
    }
}

impl Drawn {
    /// Builds all of it, and looks what of it is seen from where.
    fn new(ride: &Ride, rock: &Joined) -> (Self, Blocks, Sights) {
        let mut clock = Clock::new();
        let dress = ride.dress_with(|n, shown| rock.dress(n, shown));
        clock.lap("dressing");
        let (chunks, blocks) = draw_rock(ride, rock);
        clock.lap("drawing rock");
        let track = draw_track(ride, rock, &dress);
        clock.lap("drawing track");
        let mut drawn = Drawn {
            rock: chunks,
            track,
            in_view: 0,
            swung: (1.0, 0),
        };
        let far = (FAR + FADE) as f64;
        let sights = Sights::new(
            &rock.parts,
            &rock.ways,
            &ride.looked_from(),
            &drawn.things(),
            far,
        );
        clock.lap("what is seen from where");
        drawn.keep_to_budget(&sights);
        clock.lap("settling the detail");
        if std::env::var_os("MINECART_COUNT").is_some() {
            drawn.count(&sights);
        }
        (drawn, blocks, sights)
    }

    /// All of it as things to be seen or not, in the order that [`Part`] numbers them.
    fn things(&self) -> Vec<Thing> {
        let rock = self.rock.iter().map(|c| Thing::Rock(c.mid));
        let track = (self.track.iter()).map(|t| Thing::Stands(t.spots.clone()));
        let lamps = self.track.iter().flat_map(|t| {
            (t.lights.iter()).map(|(at, open)| {
                let reach = if *open { OPEN_LAMP.1 } else { LAMP_RANGE };
                Thing::Lamp(t.mid + at.as_dvec3(), reach as f64)
            })
        });
        rock.chain(track).chain(lamps).collect()
    }

    /// What everything costs to draw: the rock, then the track.
    fn costs(&self) -> (Vec<Cost>, Budget) {
        let of = |m: &Mesh| triangles(m) as usize;
        let one = settled();
        let rock = self.rock.iter().map(|c| Cost {
            mid: c.mid,
            round: 0.87 * CHUNK,
            sizes: if one {
                vec![(0.0, c.levels.iter().flatten().map(of).sum())]
            } else {
                (0..LEVELS.len())
                    .map(|l| (LEVELS[l], c.levels[l].as_ref().map_or(0, of)))
                    .collect()
            },
        });
        let track = self.track.iter().map(|t| {
            let full = (0.0, of(&t.rails) + of(&t.wood));
            Cost {
                mid: t.mid,
                round: 0.5 * STRETCH + 6.0,
                sizes: if full_track() {
                    vec![full]
                } else {
                    vec![full, (FULL as f64, of(&t.far))]
                },
            }
        });
        let costs = rock.chain(track).collect();
        let budget = Budget {
            triangles: BUDGET,
            detail: DETAIL,
            fade: FADE as f64,
            far: (FAR + FADE) as f64,
        };
        (costs, budget)
    }

    /// `detail-cost`: says what is in view at the worst spots, the rock and the track by
    /// themselves, with and without leaving out what cannot be seen.
    fn count(&self, sights: &Sights) {
        let (costs, budget) = self.costs();
        let detail: Vec<f64> = (self.rock.iter().map(|c| c.detail))
            .chain(self.track.iter().map(|t| t.detail))
            .collect();
        let rocks = self.rock.len();
        let kind = |n: usize| usize::from(n >= rocks);
        let k = |n: usize| (n + 500) / 1000;
        for (name, swung) in [("usual view", None), ("zoomed out", Some(self.swung.0))] {
            for hide in [true, false] {
                let mut all = sights.count(&costs, &detail, &budget, kind, swung, hide);
                all.sort_by_key(|v| v[0] + v[1]);
                let (most, half) = (all[all.len() - 1], all[all.len() / 2]);
                println!(
                    "COUNT {name}, {}: most {}k (rock {}k, track {}k), half the pictures under {}k",
                    if hide { "hidden left out" } else { "all there" },
                    k(most[0] + most[1]),
                    k(most[0]),
                    k(most[1]),
                    k(half[0] + half[1]),
                );
            }
        }
        let all: u32 = (self.rock.iter())
            .flat_map(|c| c.levels.iter().flatten().map(triangles))
            .sum();
        println!(
            "COUNT all the rock there is, in every size: {}k",
            all / 1000
        );
    }

    /// Settles how far off everything is drawn fine.
    fn keep_to_budget(&mut self, sights: &Sights) {
        if settled() {
            // Nothing changes: there is nothing to settle.
            return;
        }
        let (costs, budget) = self.costs();
        let (detail, in_view) = sights.detail(&costs, &budget);
        self.swung = sights.coarser(&costs, &detail, &budget);
        let (rock, track) = detail.split_at(self.rock.len());
        for (c, d) in self.rock.iter_mut().zip(rock) {
            c.detail = *d;
        }
        for (t, d) in self.track.iter_mut().zip(track) {
            t.detail = *d;
        }
        self.in_view = in_view;
    }
}

/// Whether everything is drawn in one size, whatever the eye does (`--rock fine` and `dug`).
fn settled() -> bool {
    fineness() != Fineness::ByDistance
}

/// `detail-cost`: says how long each step took, on the clock and in seconds of processor time.
struct Clock(std::time::Instant, f64);

impl Clock {
    fn new() -> Self {
        Self(std::time::Instant::now(), worked())
    }
    fn lap(&mut self, what: &str) {
        let now = Self::new();
        println!(
            "TIME {what}: {:.1} s, {:.1} s of processor",
            (now.0 - self.0).as_secs_f64(),
            now.1 - self.1
        );
        *self = now;
    }
}

/// Seconds the processors have worked for this program.
#[cfg(windows)]
fn worked() -> f64 {
    extern "system" {
        fn GetCurrentProcess() -> isize;
        fn GetProcessTimes(p: isize, a: *mut u64, b: *mut u64, c: *mut u64, d: *mut u64) -> i32;
    }
    let mut t = [0u64; 4];
    let [a, b, c, d] = &mut t;
    // SAFETY: four places of eight bytes, as the call wants them (FILETIME).
    unsafe { GetProcessTimes(GetCurrentProcess(), a, b, c, d) };
    (t[2] + t[3]) as f64 / 1e7
}

#[cfg(not(windows))]
fn worked() -> f64 {
    0.0
}

fn triangles(m: &Mesh) -> u32 {
    let n = m.indices().map_or(m.count_vertices(), |i| i.len());
    (n / 3) as u32
}

fn draw_rock(ride: &Ride, rock: &Joined) -> (Vec<RockChunkMeshes>, Blocks) {
    let drawn = rock.drawn(|m| ride.trim(m));
    let meshes = par_rows(drawn.len(), |i| {
        let levels = &drawn[i].levels;
        RockChunkMeshes {
            detail: 1.0,
            mid: drawn[i].mid,
            levels: std::array::from_fn(|l| {
                (!levels[l].is_empty()).then(|| to_bevy_mesh(&levels[l]))
            }),
        }
    });
    let mut blocks: HashMap<[i32; 3], Vec<[f32; 3]>> = HashMap::new();
    for d in &drawn {
        for tri in d.levels[0].positions.as_chunks::<3>().0 {
            let at = tri.map(|v| d.mid + Vec3::from(v).as_dvec3());
            let key = block((at[0] + at[1] + at[2]) / 3.0);
            let mid = (DVec3::from(key.map(f64::from)) + 0.5) * BLOCK;
            let own = blocks.entry(key).or_default();
            own.extend(at.map(|p| (p - mid).as_vec3().to_array()));
        }
    }
    let blocks = blocks.into_iter().map(|(k, v)| (k, Arc::new(v)));
    (meshes, blocks.collect())
}

fn draw_track(ride: &Ride, rock: &Joined, dress: &[Dress]) -> Vec<Stretch> {
    let mut todo = Vec::new();
    for (n, &(a, b)) in ride.shown.iter().enumerate() {
        let b = b.min(rock.ways[n].len());
        let k = ((b - a) / STRETCH).round().max(1.0);
        for i in 0..k as usize {
            let at = |i: usize| a + (b - a) * i as f64 / k;
            todo.push((n, at(i), at(i + 1)));
        }
    }
    par_rows(todo.len(), |i| {
        let (n, a, b) = todo[i];
        stretch(rock, &dress[n], n, a, b)
    })
}

/// A run of samples as a piece of the game's track, `change` if its ties are another's where
/// the two run together.
pub(super) fn segment(no: u64, samples: Vec<Sample>, gaps: &[(f64, f64)], change: bool) -> Segment {
    let len = samples[samples.len() - 1].s - samples[0].s;
    let node = |k: u64| Node {
        id: NodeId(k),
        kind: NodeKind::Continue,
    };
    let gap = |&(s0, s1): &(f64, f64)| Hazard {
        kind: HazardKind::FullGap,
        s0,
        s1,
        tell_s: s0,
        see_from_s: s0,
        t_react: 0.0,
        v_hi: 0.0,
        look: 0,
    };
    Segment {
        id: SegmentId(no),
        piece: if change {
            Piece::Shift { len, across: 1.0 }
        } else {
            Piece::Straight { len }
        },
        samples,
        start_node: node(2 * no),
        end_node: node(2 * no + 1),
        info: SegmentInfo::default(),
        parent: None,
        branch: None,
        stub: false,
        show: Show::Both,
        sets: None,
        crossed: None,
        joins: Vec::new(),
        hazards: gaps.iter().map(gap).collect(),
        // Its bed is the dressing's to say.
        timbered_before_cut: Some(false),
        near_hall: false,
    }
}

/// The numbers the lines' ties and rails draw their unevenness from start here.
const LINE_NO: u64 = 7_000;

/// The lines that run together with one between two of its metres, each measured in that line's
/// metres; and whether it is the one that changes over there.
fn beside(rock: &Joined, line: usize, a: f64, b: f64) -> (Vec<Segment>, bool) {
    let mut out = Vec::new();
    let mut change = false;
    let len = |n: usize| rock.ways[n].len();
    let mut add = |n: usize, from: f64, to: f64, by: f64, changes: bool| {
        let (from, to) = (from.max(0.0), to.min(len(n)));
        if to - from > 1.0 && to + by > a - 1.0 && from + by < b + 1.0 {
            let samples = rock.ways[n].even(from, to, by);
            out.push(segment(LINE_NO + n as u64, samples, &[], changes));
            return true;
        }
        false
    };
    // (Where one only goes on from the end of the other there is no switch.)
    let leaves = |e: End| match e {
        End::On(m, at) if at < len(m) - 0.5 => Some((m, at)),
        _ => None,
    };
    let joins = |e: End| match e {
        End::On(m, at) if at > 0.5 => Some((m, at)),
        _ => None,
    };
    for (n, w) in rock.ways.iter().enumerate().filter(|(n, _)| *n != line) {
        if let Some((_, at)) = leaves(w.from).filter(|x| x.0 == line) {
            add(n, 0.0, SWITCH, at, true);
        }
        if let Some((_, at)) = joins(w.to).filter(|x| x.0 == line) {
            add(n, w.len() - SWITCH, w.len(), at - w.len(), true);
        }
    }
    let own = &rock.ways[line];
    if let Some((m, at)) = leaves(own.from) {
        change |= add(m, at, at + SWITCH, -at, false);
    }
    if let Some((m, at)) = joins(own.to) {
        change |= add(m, at - SWITCH, at, own.len() - at, false);
    }
    (out, change)
}

/// The game's plain tunnel, for the parts of its drawing that ask about halls.
fn plain() -> SpaceLayout {
    let params = SpaceParams {
        enabled: false,
        ..Default::default()
    };
    SpaceLayout::new(1, params)
}

fn stretch(rock: &Joined, dress: &Dress, line: usize, a: f64, b: f64) -> Stretch {
    let way = &rock.ways[line];
    let mid = way.at(0.5 * (a + b)).pos;
    let offset = WorldOffset(mid);
    let (others, change) = beside(rock, line, a, b);
    let no = LINE_NO + line as u64;
    let seg = segment(no, way.even(a, b, 0.0), &way.gaps, change);
    let siblings = (!others.is_empty()).then(|| Siblings::on_sheet(&seg, others.iter().collect()));
    let siblings = siblings.as_ref();
    let here = |s: f64| s >= a && s < b;

    let rails = build_rails(&seg, &seg.samples, siblings, &[], &offset);
    let mut wood = build_ties(&seg, a, b, siblings, &[], &offset);
    let beams: Vec<Beam> = (dress.beams.iter())
        .filter(|(s, _)| here(*s))
        .map(|b| b.1)
        .collect();
    let mut timber = FlatMesh::new();
    draw_beams(&mut timber, &offset, &beams);
    for (s, ground) in dress.cribs.iter().filter(|c| here(c.0)) {
        for (x, y) in [-GAUGE_HALF, GAUGE_HALF].into_iter().zip(ground) {
            let key = (no, (s * 10.0) as u64 * 2 + u64::from(x > 0.0));
            crib_under(&mut timber, &offset, &way.at(*s), x, *y, key);
        }
    }
    if !timber.is_empty() {
        join(&mut wood, &timber.build());
    }
    let (space, look) = (plain(), BallastLook::default());
    for &(g0, g1) in &dress.gravel {
        if g0 >= b || g1 <= a {
            continue;
        }
        // The whole bed, so that its ends run out in one also where a stretch ends in them; of
        // it what lies in this stretch, cut where the next one goes on.
        let bed = segment(no, way.even(g0, g1, 0.0), &[], change);
        let last = bed.samples.len() - 1;
        let at = |s: f64| (((s - g0) / SAMPLE_SPACING).round().max(0.0) as usize).min(last);
        let from = at(a);
        let to = if b >= g1 { last } else { at(b) };
        if to <= from {
            continue;
        }
        let joints = BedJoints {
            start: g0 > 0.0,
            end: g1 < way.len(),
        };
        let ground = minecart_gen::ground::Drawn::new(rock, minecart_gen::mine::rock::CELL, |p| p);
        let mesh = super::ballast::build_ballast_on(
            &bed,
            &bed.samples[from..=to],
            siblings,
            &look,
            &Opens::plain(&space),
            &DensityParams::default(),
            joints,
            &ground,
            &offset,
        );
        join(&mut wood, &mesh);
    }

    let mut lamps = FlatMesh::new();
    let mut lights = Vec::new();
    for lamp in dress.lamps.iter().filter(|l| here(l.s)) {
        housing(&mut lamps, lamp, &offset);
        lights.push((offset.render(lamp.light), lamp.open));
    }
    let far = from_afar(way, dress, no, &beams, (a, b), siblings, &seg, &offset);
    let along = |a: DVec3, b: DVec3| {
        let n = (a.distance(b) / 2.0).ceil().max(1.0);
        (0..=n as usize).map(move |i| a.lerp(b, i as f64 / n))
    };
    let mut spots: Vec<DVec3> = (seg.samples.iter().step_by(4))
        .map(|s| s.frame.pos)
        .collect();
    spots.extend(beams.iter().flat_map(|b| along(b.a, b.b)));
    Stretch {
        detail: 1.0,
        mid,
        spots,
        rails,
        wood,
        far,
        lamps: (!lamps.is_empty()).then(|| lamps.build()),
        lights,
    }
}

/// One mesh put to another; both made by [`FlatMesh`].
fn join(to: &mut Mesh, more: &Mesh) {
    to.merge(more).expect("two flat meshes of the same make");
}

/// A lamp's housing: half as wide and high as the game's lamps say, and as deep.
fn housing(m: &mut FlatMesh, l: &Lamp, offset: &WorldOffset) {
    m.obb(
        offset.render(l.base + l.inward * (LAMP_DEEP * 0.5)),
        (l.along * 0.13).as_vec3(),
        (l.up * 0.16).as_vec3(),
        (l.inward * (LAMP_DEEP * 0.5)).as_vec3(),
        Color::WHITE,
    );
}

/// A stretch from far off: every timber a plain box, the rails and the gravel a few faces.
#[allow(clippy::too_many_arguments)]
fn from_afar(
    way: &minecart_gen::mine::rock::Way,
    dress: &Dress,
    no: u64,
    beams: &[Beam],
    (a, b): (f64, f64),
    siblings: Option<&Siblings>,
    seg: &Segment,
    offset: &WorldOffset,
) -> Mesh {
    let mut m = FlatMesh::new();
    for b in beams {
        let axis = (b.b - b.a) * 0.5;
        let side = axis.cross(b.up).normalize_or_zero();
        let up = side.cross(axis).normalize_or_zero();
        let (k0, k1, k2) = b.key;
        let color = if k2 == minecart_gen::timber::STEEL_KEY {
            steel_shade(0.42, k0, k1, 3)
        } else {
            timber_color(k0, k1, k2)
        };
        m.obb(
            offset.render((b.a + b.b) * 0.5),
            (side * (b.w * 0.5)).as_vec3(),
            (up * (b.h * 0.5)).as_vec3(),
            axis.as_vec3(),
            color,
        );
    }
    for (s, ground) in dress.cribs.iter().filter(|c| c.0 >= a && c.0 < b) {
        let f = way.at(*s);
        let (right, up) = level_basis(f.tangent);
        for (x, y) in [-GAUGE_HALF, GAUGE_HALF].into_iter().zip(ground) {
            let top = f.pos + f.right * x + f.up * (TIE_UNDERSIDE - TIMBER);
            let foot = f.pos + right * (top - f.pos).dot(right) + up * *y;
            let tall = (top - foot).dot(up).max(0.05);
            m.obb(
                offset.render(foot + up * (tall * 0.5)),
                (right * 0.46).as_vec3(),
                (up * (tall * 0.5)).as_vec3(),
                (f.tangent * 0.5).as_vec3(),
                timber_color(no, (s * 10.0) as u64, 20),
            );
        }
    }
    // The ties, but not where another line's lie.
    let mut k = (a / TIE_SPACING).ceil() as u64;
    while (k as f64) * TIE_SPACING < b {
        let s = k as f64 * TIE_SPACING;
        k += 1;
        if way.is_bare(s) || siblings.is_some_and(|x| x.shares_bed(seg, s)) {
            continue;
        }
        let f = way.at(s);
        let at =
            |x: f64, y: f64, z: f64| offset.render(f.pos + f.right * x + f.up * y + f.tangent * z);
        let (w, top) = (TIE_HALF_WIDTH, -RAIL_HEIGHT);
        let (low, l) = (top - TIE_THICKNESS, TIE_HALF_LEN);
        let color = timber_color(no, k - 1, 7);
        let over = at(0.0, 9.0, 0.0);
        m.quad(
            at(-w, top, -l),
            at(w, top, -l),
            at(w, top, l),
            at(-w, top, l),
            color,
            over,
        );
        for (z, way) in [(-l, -9.0), (l, 9.0)] {
            let face = [at(-w, low, z), at(w, low, z), at(w, top, z), at(-w, top, z)];
            m.quad(face[0], face[1], face[2], face[3], color, at(0.0, top, way));
        }
    }
    let rings = ((b - a) / 2.0).ceil().max(1.0) as usize;
    for i in 0..rings {
        let s = |i: usize| a + (b - a) * i as f64 / rings as f64;
        let half = 0.5 * (s(i) + s(i + 1));
        if way.is_bare(half) {
            continue;
        }
        let (f, g) = (way.at(s(i)), way.at(s(i + 1)));
        let bar =
            |m: &mut FlatMesh, p: (f64, f64), q: (f64, f64), color: Color, out: (f64, f64)| {
                let at = |f: &minecart_gen::track::Frame, p: (f64, f64)| {
                    offset.render(f.pos + f.right * p.0 + f.up * p.1)
                };
                m.quad(
                    at(&f, p),
                    at(&f, q),
                    at(&g, q),
                    at(&g, p),
                    color,
                    at(&f, out),
                );
            };
        for x in [-GAUGE_HALF, GAUGE_HALF] {
            let steel = steel_shade(0.55, no, i as u64, 3);
            let side = steel_shade(0.38, no, i as u64, 4);
            let (l, r, low) = (x - 0.033, x + 0.033, -RAIL_HEIGHT);
            bar(&mut m, (l, 0.0), (r, 0.0), steel, (x, 9.0));
            bar(&mut m, (l, low), (l, 0.0), side, (-9.0, 0.0));
            bar(&mut m, (r, low), (r, 0.0), side, (9.0, 0.0));
        }
        if dress.gravel.iter().any(|g| half > g.0 && half < g.1) {
            let look = BallastLook::default();
            let color = Color::srgb(look.color[0], look.color[1], look.color[2]);
            let (w, y) = (look.top_half_width, -look.top_below_rail);
            let (foot, low) = (look.foot_half_width, -look.foot_below_rail);
            bar(&mut m, (-w, y), (w, y), color, (0.0, 9.0));
            bar(&mut m, (-foot, low), (-w, y), color, (-9.0, 9.0));
            bar(&mut m, (w, y), (foot, low), color, (9.0, 9.0));
        }
    }
    m.build()
}

/// The roots of the two copies: which one (0 or 1).
#[derive(Component)]
struct Copy(usize);

/// Which copy's something is, and which of its things to be seen or not ([`Drawn::things`]).
#[derive(Component)]
struct Part(usize, usize);

/// How many triangles it has.
#[derive(Component)]
struct Triangles(u32);

/// Shown from `from` metres off to `to`, fading into what is shown before and after it.
pub fn range(from: f32, to: f32) -> VisibilityRange {
    let ease = |at: f32| {
        if at <= 0.0 {
            0.0..0.0
        } else {
            at - FADE..at + FADE
        }
    };
    VisibilityRange {
        start_margin: ease(from),
        end_margin: ease(to),
        use_aabb: false,
    }
}

fn spawn_place(
    mut place: ResMut<Place>,
    cli: Res<crate::CliOptions>,
    settings: Res<TerrainSettings>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Blended>>,
    mut commands: Commands,
) {
    let Some(drawn) = place.take_drawn() else {
        return;
    };
    let middle = place.ride.dug.heart.c;
    let rock = materials.add(blended(flat_material(0.0, 1.0)));
    let steel = materials.add(blended(flat_material(0.75, 0.45)));
    let wood = materials.add(blended(flat_material(0.0, 0.95)));
    let glass = materials.add(blended(StandardMaterial {
        base_color: LAMP_COLOR,
        emissive: LinearRgba::rgb(9.0, 6.5, 3.5),
        ..default()
    }));
    // Everything once: what it looks like, where it is and from how far it is seen.
    struct Thing {
        name: &'static str,
        mesh: Handle<Mesh>,
        material: Handle<Blended>,
        at: Vec3,
        range: (f32, f32),
        casts: bool,
        part: usize,
        triangles: u32,
    }
    let mut part = 0;
    let mut things = Vec::new();
    for c in drawn.rock {
        for (l, mesh) in c.levels.into_iter().enumerate() {
            let Some(mesh) = mesh else { continue };
            let to = LEVELS.get(l + 1).map_or(FAR, |v| (*v * c.detail) as f32);
            things.push(Thing {
                name: ["Rock", "Rock farther off", "Rock far off"][l],
                part,
                triangles: triangles(&mesh),
                mesh: meshes.add(mesh),
                material: rock.clone(),
                at: (c.mid - middle).as_vec3(),
                range: if settled() {
                    (0.0, FAR)
                } else {
                    ((LEVELS[l] * c.detail) as f32, to)
                },
                casts: settings.cast_shadows,
            });
        }
        part += 1;
    }
    let mut lights = Vec::new();
    for t in drawn.track {
        let at = (t.mid - middle).as_vec3();
        let full = if full_track() {
            FAR
        } else {
            FULL * t.detail as f32
        };
        lights.extend(t.lights.iter().map(|l| (at + l.0, l.1)));
        let mut add = |name, mesh, material: &Handle<Blended>, range, casts| {
            things.push(Thing {
                name,
                part,
                triangles: triangles(&mesh),
                mesh: meshes.add(mesh),
                material: material.clone(),
                at,
                range,
                casts,
            });
        };
        add("Rails", t.rails, &steel, (0.0, full), true);
        add("Ties and timber", t.wood, &wood, (0.0, full), true);
        if !full_track() {
            add("Track from afar", t.far, &wood, (full, FAR), false);
        }
        if let Some(lamps) = t.lamps {
            add("Lamps", lamps, &glass, (0.0, FAR), false);
        }
        part += 1;
    }
    for copy in 0..2 {
        let root = commands.spawn((
            Name::new(format!("Place {copy}")),
            Copy(copy),
            Transform::default(),
            Visibility::Hidden,
        ));
        let root = root.id();
        commands.entity(root).with_children(|p| {
            for t in &things {
                let (from, to) = t.range;
                let shown = Shown { copy, from, to };
                let mut e = p.spawn((
                    Name::new(t.name),
                    Mesh3d(t.mesh.clone()),
                    MeshMaterial3d(t.material.clone()),
                    Transform::from_translation(t.at),
                    shown.times(1.0),
                    shown,
                    Part(copy, t.part),
                    Triangles(t.triangles),
                ));
                if !t.casts {
                    e.insert(NotShadowCaster);
                }
            }
            for (n, (at, open)) in lights.iter().enumerate().filter(|_| !cli.no_lamps) {
                let (intensity, range) = if *open {
                    OPEN_LAMP
                } else {
                    (LAMP_INTENSITY, LAMP_RANGE)
                };
                p.spawn((
                    Name::new("Lamp"),
                    Part(copy, part + n),
                    PlaceLamp { range, seen: true },
                    PointLight {
                        color: LAMP_COLOR,
                        intensity,
                        range,
                        radius: LAMP_SOURCE_RADIUS,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_translation(*at),
                ));
            }
        });
    }
    info!(
        "the place: {} meshes and {} lamps, twice",
        things.len(),
        lights.len()
    );
}

/// Stands the two copies where the track wants them, and hides the one that is not needed.
fn stand_place(
    mut place: ResMut<Place>,
    choices: Option<Res<Choices>>,
    track: Res<TrackState>,
    cart: Res<CartSim>,
    offset: Res<WorldOffset>,
    mut roots: Query<(&Copy, &mut Transform, &mut Visibility)>,
) {
    let was = place.stands;
    match choices {
        Some(c) => place.stands = c.0.stands(&track.track, cart.cur.s, &was),
        None => place.stand(&track.track, cart.cur.s),
    }
    let middle = place.ride.dug.heart.c;
    for (copy, mut at, mut seen) in &mut roots {
        let stand = place.stands[copy.0];
        if stand.map(|s| s.leg) != was[copy.0].map(|s| s.leg) {
            info!("copy {} of the place: {stand:?}", copy.0);
        }
        let want = match stand {
            Some(_) => Visibility::Inherited,
            None => Visibility::Hidden,
        };
        if *seen != want {
            *seen = want;
        }
        let Some(stand) = stand else { continue };
        let to = Transform {
            translation: offset.render(stand.out(middle)),
            rotation: stand.turn.as_quat(),
            ..default()
        };
        // (Written only when it changes: a thousand things hang on it.)
        if *at != to {
            *at = to;
        }
    }
}

/// A lamp of the place: how far it lights from near, and whether anything it lights is seen.
#[derive(Component)]
struct PlaceLamp {
    range: f32,
    seen: bool,
}

/// Shows what can be seen from where the camera is on the rails, and hides the rest: rock
/// behind rock, the track in other drifts, lamps that light nothing in sight. Farther from the
/// rails than the rider's camera goes, after a crash or in the showroom, everything is there.
#[allow(clippy::too_many_arguments)]
fn show_seen(
    place: Res<Place>,
    crash: Res<Crash>,
    showroom: Res<super::camera::Showroom>,
    cli: Res<crate::CliOptions>,
    offset: Res<WorldOffset>,
    camera: Single<&Transform, With<super::camera::ChaseCamera>>,
    mut parts: Query<(&Part, &mut Visibility, Option<&mut PlaceLamp>)>,
    mut was: Local<[Option<Option<Seen>>; 2]>,
) {
    let all = crash.active() || showroom.on || !cli.views.is_empty() || cli.show_all;
    let eye = offset.0 + camera.translation.as_dvec3();
    let mut now = was.clone();
    for (now, stand) in now.iter_mut().zip(&place.stands) {
        // (A copy that does not stand is hidden whole; what it showed last does not matter.)
        if let Some(stand) = stand {
            let eye = stand.back(eye);
            let seen = (!all).then(|| place.sights.from(eye));
            *now = Some(seen.flatten());
        }
    }
    if now == *was {
        return;
    }
    for (Part(copy, part), mut shown, lamp) in &mut parts {
        if now[*copy] == was[*copy] {
            continue;
        }
        let Some(seen) = &now[*copy] else { continue };
        let seen = seen.as_ref().is_none_or(|s| s.has(*part));
        if let Some(mut lamp) = lamp {
            if lamp.seen != seen {
                lamp.seen = seen;
            }
            continue;
        }
        let want = if seen {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *shown != want {
            *shown = want;
        }
    }
    *was = now;
}

/// Gives every lamp its reach by how far off it is ([`LAMP_FADE`]).
fn light_lamps(
    camera: Single<&GlobalTransform, With<super::camera::ChaseCamera>>,
    mut lamps: Query<(
        &PlaceLamp,
        &GlobalTransform,
        &mut PointLight,
        &mut Visibility,
    )>,
) {
    let eye = camera.translation();
    for (lamp, at, mut light, mut shown) in &mut lamps {
        let far = at.translation().distance(eye);
        let want = if lamp.seen && far < LAMP_OFF {
            let k = ((far - LAMP_FADE.0) / (LAMP_FADE.1 - LAMP_FADE.0)).clamp(0.0, 1.0);
            let k = k * k * (3.0 - 2.0 * k);
            light.range = lamp.range + (LAMP_FAR - lamp.range) * k;
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *shown != want {
            *shown = want;
        }
    }
}

/// What the camera has had in view since the last time it was told: spot by spot, two metres
/// apart, the triangles by what they are of ([`KINDS`]), and the lamps that burn.
#[derive(Default)]
struct InView {
    at: f64,
    told: f64,
    spots: Vec<([u32; KINDS.len()], u32, f64)>,
}

const KINDS: [&str; 7] = [
    "Rock",
    "Rock farther off",
    "Rock far off",
    "Rails",
    "Ties and timber",
    "Track from afar",
    "Lamps",
];

/// Counts what is drawn of the place, against the budget of 500,000 triangles in view.
fn count_view(
    camera: Single<&VisibleEntities, With<super::camera::ChaseCamera>>,
    things: Query<(&Triangles, &Name)>,
    lamps: Query<&ViewVisibility, With<PlaceLamp>>,
    cart: Res<CartSim>,
    mut view: Local<InView>,
) {
    let s = cart.cur.s;
    if (s - view.at).abs() < 2.0 {
        return;
    }
    view.at = s;
    let mut of = [0; KINDS.len()];
    for e in camera.iter(std::any::TypeId::of::<Mesh3d>()) {
        if let Ok((n, name)) = things.get(*e) {
            if let Some(k) = KINDS.iter().position(|k| *k == name.as_str()) {
                of[k] += n.0;
            }
        }
    }
    let lit = lamps.iter().filter(|v| v.get()).count() as u32;
    view.spots.push((of, lit, s));
    if view.spots.len() < 100 {
        return;
    }
    let mut spots = std::mem::take(&mut view.spots);
    let all = |v: &([u32; KINDS.len()], u32, f64)| v.0.iter().sum::<u32>();
    spots.sort_by_key(all);
    let n = spots.len();
    let most = &spots[n - 1];
    let words: Vec<String> = (KINDS.iter().zip(&most.0))
        .map(|(k, n)| format!("{} {}k", k.to_lowercase(), (n + 500) / 1000))
        .collect();
    info!(
        "in view from {:.0} to {s:.0} m, thousands of triangles: half the spots under {}, most {} (at {:.0} m: {}), over 500 at {} of {n}; lamps: {} on average, {} at most",
        view.told,
        all(&spots[n / 2]) / 1000,
        all(most) / 1000,
        most.2,
        words.join(", "),
        spots.iter().filter(|v| all(v) > 500_000).count(),
        spots.iter().map(|v| v.1 as usize).sum::<usize>() / n,
        spots.iter().map(|v| v.1).max().unwrap_or(0),
    );
    view.told = s;
}

/// Puts the rock round a wreck where it can hit it, a little ahead of every part of it: in a
/// tall cave it may come to rest far from any track.
fn rock_for_wreck(
    place: Res<Place>,
    crash: Res<Crash>,
    offset: Res<WorldOffset>,
    bodies: Query<(&RigidBody, &Transform, &LinearVelocity), With<Ragdoll>>,
    mut rock: ResMut<WreckRock>,
    mut commands: Commands,
) {
    if !crash.active() {
        return;
    }
    if rock.crash != crash.count {
        *rock = WreckRock {
            crash: crash.count,
            ..default()
        };
    }
    let mut spots = Vec::new();
    for (_, at, v) in bodies.iter().filter(|b| *b.0 == RigidBody::Dynamic) {
        let p = offset.0 + at.translation.as_dvec3();
        spots.extend(WRECK.1.map(|t| p + v.0.as_dvec3() * t));
    }
    for key in place.blocks_near(&spots, WRECK.0) {
        if rock.there.insert(key) {
            if let Some(block) = place.block(key) {
                super::derail::rock_collider(&mut commands, &offset, &block);
            }
        }
    }
}

fn change_pace(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    crash: Res<Crash>,
    showroom: Res<super::camera::Showroom>,
    mut pace: ResMut<Pace>,
    mut virt: ResMut<Time<Virtual>>,
) {
    // (There RB makes the camera fly faster.)
    if showroom.on {
        return;
    }
    let pad = |button| pads.iter().any(|p| p.just_pressed(button));
    let up = keys.any_just_pressed(FASTER) || pad(GamepadButton::RightTrigger);
    let down = keys.any_just_pressed(SLOWER) || pad(GamepadButton::LeftTrigger);
    let steps = f32::from(i8::from(up) - i8::from(down));
    if steps == 0.0 {
        return;
    }
    pace.0 = ((pace.0 + 0.1 * steps).clamp(PACES.0, PACES.1) * 10.0).round() / 10.0;
    // (A crash runs its own slow motion and comes back to the pace.)
    if !crash.active() {
        virt.set_relative_speed(pace.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every way there is to change how fast time runs does it, each by one step.
    #[test]
    fn keys_and_pad_change_the_pace() {
        let mut app = App::new();
        app.insert_resource(Pace(PACE))
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<super::super::camera::Showroom>()
            .init_resource::<Crash>()
            .init_resource::<Time<Virtual>>()
            .add_systems(Update, change_pace);
        let pad = app.world_mut().spawn(Gamepad::default()).id();
        let now = |app: &mut App, what: &str, want: f32| {
            app.update();
            let got = app.world().resource::<Pace>().0;
            assert!((got - want).abs() < 1e-4, "{what}: {got}, not {want}");
            let runs = app.world().resource::<Time<Virtual>>().relative_speed();
            assert_eq!(runs, got, "{what}");
            // All let go again.
            app.insert_resource(ButtonInput::<KeyCode>::default());
            *app.world_mut().get_mut::<Gamepad>(pad).unwrap() = Gamepad::default();
        };
        for (down, up) in SLOWER.into_iter().zip(FASTER) {
            for (key, want) in [(down, 0.5), (up, 0.6)] {
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .press(key);
                now(&mut app, &format!("{key:?}"), want);
            }
        }
        for (button, want) in [
            (GamepadButton::LeftTrigger, 0.5),
            (GamepadButton::RightTrigger, 0.6),
        ] {
            let mut pad = app.world_mut().get_mut::<Gamepad>(pad).unwrap();
            pad.digital_mut().press(button);
            now(&mut app, &format!("{button:?}"), want);
        }
        // Not while the camera flies on its own.
        app.world_mut()
            .resource_mut::<super::super::camera::Showroom>()
            .on = true;
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(FASTER[0]);
        app.update();
        assert_eq!(app.world().resource::<Pace>().0, 0.6);
    }

    /// The user's limit for a picture is 500,000 triangles; and there is room to draw a good
    /// part of a place fine from farther off than its least.
    /// (`one+`: mine one with every way of it to be chosen.)
    fn keeps_to_the_budget(name: &str) {
        let (name, choose) = (name.trim_end_matches('+'), name.ends_with('+'));
        let place = NAMED.iter().find(|n| n.name == name);
        let mine = MINES.iter().find(|m| m.name == name);
        let (seed, ids, over) = match (&place, mine) {
            (Some(n), _) => (n.seed, std::slice::from_ref(&n.id), n.over),
            (_, Some(m)) => (m.seed, m.ids, m.over),
            _ => panic!("no place and no mine named {name}"),
        };
        let lines = Lines::lay(seed, ids, &Settings::default()).expect("places");
        let (lines, ride) = match choose {
            true => every_way(lines, over).map(|x| (x.0, x.1)),
            false => lines.ride(over),
        }
        .expect("a ride");
        let rock = Joined::dig(seed, &lines, &Digging::default());
        let (drawn, ..) = Drawn::new(&ride, &rock);
        let all: Vec<f64> = (drawn.rock.iter().map(|c| c.detail))
            .chain(drawn.track.iter().map(|t| t.detail))
            .collect();
        let fine = all.iter().filter(|d| **d > DETAIL.0 + 0.05).count();
        let (most, n) = (drawn.in_view, all.len());
        println!(
            "{name}: {most} triangles in view at most; {fine} of {n} drawn finer than the least"
        );
        let (k, swung) = drawn.swung;
        println!("{name}: {swung} zoomed out and looking round, all distances times {k:.2}");
        assert!(most <= 500_000 && swung <= 500_000);
        assert!(fine * 3 > n);
    }

    #[test]
    fn the_cave_keeps_to_the_budget_wherever_the_rider_looks() {
        keeps_to_the_budget("cave");
    }

    #[test]
    fn the_chasm_keeps_to_the_budget_wherever_the_rider_looks() {
        keeps_to_the_budget("chasm");
    }

    #[test]
    fn the_shaft_keeps_to_the_budget_wherever_the_rider_looks() {
        keeps_to_the_budget("shaft");
    }

    #[test]
    fn mine_one_keeps_to_the_budget_wherever_the_rider_looks() {
        keeps_to_the_budget("one");
    }

    #[test]
    fn mine_two_keeps_to_the_budget_wherever_the_rider_looks() {
        keeps_to_the_budget("two");
    }

    #[test]
    fn mine_one_keeps_to_the_budget_on_every_way() {
        keeps_to_the_budget("one+");
    }

    #[test]
    fn mine_two_keeps_to_the_budget_on_every_way() {
        keeps_to_the_budget("two+");
    }

    /// A place that is made ridable has to be tried too.
    #[test]
    fn every_place_with_a_name_is_held_to_the_budget() {
        let names: Vec<&str> = NAMED.iter().map(|n| n.name).collect();
        assert_eq!(names, ["cave", "chasm", "shaft"], "each needs a test here");
        let mines: Vec<&str> = MINES.iter().map(|m| m.name).collect();
        assert_eq!(mines, ["one", "two"], "each needs a test here");
    }
}
