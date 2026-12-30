//! One place of the new mine to ride (round `mine-2`, `--place`). `minecart_gen::mine` lays its
//! lines, digs its rock and says what stands along them; that is done before the window opens
//! ([`Place::dig`]). Here it is drawn with the game's own rails, ties, timber, gravel and lamps:
//! in full near the camera, in plain boxes farther off. The rock is drawn in one way however far
//! off it is (`mine::rock::Drawn`).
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
use minecart_gen::mesh::ChunkMesh;
use minecart_gen::mine::choose::{every_way, Choosing};
use minecart_gen::mine::dress::{Dress, Lamp, LAMP_DEEP};
use minecart_gen::mine::endless::Endless;
use minecart_gen::mine::joined::{Joined, Lines, MINES};
use minecart_gen::mine::net::Chosen;
use minecart_gen::mine::rock::{chunk_of, Digging, Key, Seen, Sights, Thing};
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
use super::derail::{Crash, DerailSet, Ragdoll};
use super::endless::Piece as Whole;
use super::in_way::{self, Lying, OnLine};
use super::lighting::{LAMP_COLOR, LAMP_INTENSITY, LAMP_RANGE};
use super::meshes::{flat_material, FlatMesh};
use super::packed::{Corners, Packed};
use super::terrain::{to_bevy_mesh, BallastLook, RockChunk, TerrainSettings};
use super::timber::{crib_under, draw_beams, draw_broken, timber_color};
use super::tnt_cart::{FullCart, FullCartAt};
use super::track::{
    build_rails, build_ties, steel_shade, Siblings, TrackState, GAUGE_HALF, LAMP_SOURCE_RADIUS,
    LANTERN_COLOR, LANTERN_INTENSITY, LANTERN_RANGE, RAIL_HEIGHT, TIE_HALF_LEN, TIE_SPACING,
    TIE_THICKNESS,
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
                (show_seen, light_lamps)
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

/// A stretch of track is drawn in full this near, metres to its middle; plain boxes from there on.
pub const FULL: f32 = 26.0;
/// The most triangles of a place that may be in view at once from anywhere along the rails: as
/// the rider looks ahead, and as they look round zoomed out. A guard against rock that runs
/// away, no promise of speed: on three PCs it was not the triangles that decided how many
/// pictures a second there are (`notes/rounds/detail-cost.md`). Counted 2026-12-26, thousands:
/// cave 709 and 948, chasm 847 and 1,093, shaft 468 and 798, mine one 634 and 946, mine two 847
/// and 1,104. The limit is some 30 percent over the worst.
const MOST_IN_VIEW: [usize; 2] = [1_100_000, 1_400_000];
/// Nothing is drawn past this (the fog hides it).
pub const FAR: f32 = 205.0;
/// How gradually one kind of track gives way to the next, metres.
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
pub enum Choices {
    Known(Box<Choosing>),
    /// The ride without an end ([`super::endless`]).
    Endless(Box<Endless>),
}

impl Choices {
    pub fn maintain(&mut self, track: &mut Track, s: f64, v: f64) -> Vec<SegmentId> {
        match self {
            Self::Known(c) => c.maintain(track, s, v),
            Self::Endless(c) => c.maintain(track, s, v),
        }
    }
    pub fn choose(
        &mut self,
        track: &mut Track,
        switch: NodeId,
        lean: f64,
        deadzone: f64,
    ) -> Option<Chosen> {
        match self {
            Self::Known(c) => c.choose(track, switch, lean, deadzone),
            Self::Endless(c) => c.choose(track, switch, lean, deadzone),
        }
    }
    pub fn drop_before(&mut self, track: &mut Track, s: f64) -> Vec<SegmentId> {
        match self {
            Self::Known(c) => c.drop_before(track, s),
            Self::Endless(c) => c.drop_before(track, s),
        }
    }
}

/// The place that is ridden.
#[derive(Resource)]
pub struct Place {
    /// Until the game starts, which has it as [`Choices`].
    pub choosing: Option<Choosing>,
    /// `None` for the ride without an end.
    pub ride: Option<&'static Ride>,
    /// The rock that is there: of the ride without an end, that of the places round the cart.
    pub rock: Joined,
    /// The rock as it is drawn for a wreck to hit, in cubes of [`BLOCK`] metres:
    /// triangles from the middle of each. Where two places meet both have some of a cube.
    blocks: Vec<Arc<Blocks>>,
    /// The chunks that are drawn of two places together, and their cubes.
    joints: HashMap<Key, Arc<Blocks>>,
    /// Drawn once the game has started.
    drawn: Option<Drawn>,
    /// What can be seen from where along the rails: the chunks of rock, the stretches of
    /// track, the lamps, numbered on in the order of `drawn` ([`Part`]). None for the ride
    /// without an end, whose places have each their own.
    sights: Option<Sights>,
    /// The cubic metres of its passages that the rails go through, and those round them.
    passages: Vec<Arc<Passages>>,
    stands: Stands,
}

pub type Passages = HashSet<[i32; 3]>;

/// See [`Place::passages`].
pub fn passages(rock: &Joined) -> Passages {
    let mut out = HashSet::new();
    for (way, &(part, n)) in rock.ways.iter().zip(&rock.at) {
        for p in &rock.parts[part].passages[n] {
            let steps = (p.b - p.a).ceil().max(1.0);
            for i in 0..=steps as usize {
                let at = way.at(p.a + (p.b - p.a) * i as f64 / steps).pos;
                let [x, y, z] = at.floor().as_ivec3().to_array();
                for d in 0..27 {
                    out.insert([x + d % 3 - 1, y + d / 3 % 3 - 1, z + d / 9 - 1]);
                }
            }
        }
    }
    out
}

pub type Blocks = HashMap<[i32; 3], Corners>;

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
}

pub struct RockChunkMeshes {
    pub mid: DVec3,
    pub mesh: Mesh,
}

/// A stretch of a line, everything about its middle.
pub struct Stretch {
    pub mid: DVec3,
    /// Spots of it, a couple of metres apart.
    pub spots: Vec<DVec3>,
    pub rails: Mesh,
    /// Ties, timber and gravel.
    pub wood: Mesh,
    /// The same with the rails, from far off.
    pub far: Mesh,
    pub lamps: Option<Mesh>,
    /// The glass of the red lantern on a closed lane's buffer stop.
    pub lantern: Option<Mesh>,
    pub lights: Vec<Light>,
    /// The carts full of TNT that close it ([`super::tnt_cart`]).
    pub tnt: Vec<FullCart>,
}

/// A light, from the middle of its stretch.
#[derive(Clone, Copy)]
pub struct Light {
    pub at: Vec3,
    pub kind: Burns,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Burns {
    /// A lamp in a drift, and one out in the open.
    Drift,
    Open,
    /// The lantern of a closed lane.
    Red,
}

impl Burns {
    /// Its colour, strength and reach.
    pub fn burns(self) -> (Color, f32, f32) {
        match self {
            Self::Drift => (LAMP_COLOR, LAMP_INTENSITY, LAMP_RANGE),
            Self::Open => (LAMP_COLOR, OPEN_LAMP.0, OPEN_LAMP.1),
            Self::Red => (LANTERN_COLOR, LANTERN_INTENSITY, LANTERN_RANGE),
        }
    }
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
                (false, false),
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
        Self::dig(seed.unwrap_or(3), &[(i, j, k)], over, (false, true))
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
        Self::dig(m.seed, m.ids, m.over, (choose, false))
    }

    /// Digs one place, or several with doors into each other, and lays the ride through as the game's lap. Takes some ten seconds and
    /// says what it is doing. `over`: see [`minecart_gen::mine::Dug::routes`].
    /// `lies`: with what lies in the way there in the endless mine and its dead end choices, to
    /// be looked at; the cart does not meet them. (The named rides stay as they were ridden.)
    pub fn dig(
        seed: u64,
        ids: &[Id],
        over: &str,
        (choose, lies): (bool, bool),
    ) -> Result<Place, String> {
        let t = std::time::Instant::now();
        let took = || t.elapsed().as_secs_f64();
        println!("laying the tracks ...");
        let set = if lies {
            Settings::default()
        } else {
            Settings::named()
        };
        let lines = Lines::lay(seed, ids, &set).ok_or("no place to dig")?;
        let lines = if lies { lines.lying() } else { lines };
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
        println!("dug after {:.0} s; building what you see ...", took());
        let (drawn, blocks, sights) = Drawn::new(&ride, &rock);
        println!(
            "ready after {:.0} s: {} chunks of rock, {} stretches of track, {} lamps",
            took(),
            drawn.rock.len(),
            drawn.track.len(),
            drawn.track.iter().map(|t| t.lights.len()).sum::<usize>(),
        );
        Ok(Place {
            choosing,
            ride: Some(ride.lay()),
            passages: vec![Arc::new(passages(&rock))],
            rock,
            blocks: vec![Arc::new(blocks)],
            joints: HashMap::new(),
            drawn: Some(drawn),
            sights: Some(sights),
            stands: [None; 2],
        })
    }

    /// The ride without an end, before anything of it is there.
    pub fn endless() -> Place {
        Place {
            choosing: None,
            ride: None,
            rock: Joined::of(Vec::new()),
            blocks: Vec::new(),
            joints: HashMap::new(),
            drawn: None,
            sights: None,
            passages: Vec::new(),
            stands: [None; 2],
        }
    }

    /// These are the places round the cart now, and the chunks that are drawn of two together.
    /// Returns the rock there was, to be freed when there is time.
    pub fn round(
        &mut self,
        pieces: &[Arc<Whole>],
        joints: HashMap<Key, Arc<Blocks>>,
    ) -> impl Send + 'static {
        let rock = Joined::of(pieces.iter().map(|p| p.rock.clone()).collect());
        let was = std::mem::replace(&mut self.rock, rock);
        self.blocks = pieces.iter().map(|p| p.blocks.clone()).collect();
        self.passages = pieces.iter().map(|p| p.passages.clone()).collect();
        self.joints = joints;
        was
    }

    /// The endless mine stands so in the world now.
    pub fn stands_so(&mut self, stand: Standing) {
        self.stands = [Some(stand), None];
    }

    /// How deep in the rock a spot of the game's world lies, about metres; below 0 in the open.
    pub fn depth(&self, p: DVec3) -> f64 {
        let Some(ride) = self.ride else {
            let stand = self.stands[0].filter(|_| !self.rock.parts.is_empty());
            return stand.map_or(-1e3, |s| self.rock.deep(s.back(p)));
        };
        ride.depth_in(|p| self.rock.deep(p), &self.stands, p)
    }

    /// Whether a spot on the rails, in the game's world, lies in a passage through the rock.
    pub fn in_passage(&self, p: DVec3) -> bool {
        let at = |s: &Standing| s.back(p).floor().as_ivec3().to_array();
        let within = |at: [i32; 3]| self.passages.iter().any(|p| p.contains(&at));
        self.stands().any(|s| within(at(s)))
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
        out.retain(|(_, k)| self.cube(k).next().is_some());
        out
    }

    /// The rock of a block, by the places that have some.
    fn cube<'a>(&'a self, key: &'a [i32; 3]) -> impl Iterator<Item = &'a Corners> {
        let mid = (DVec3::from(key.map(f64::from)) + 0.5) * BLOCK;
        let both = self.joints.get(&chunk_of(mid));
        let alone = self.blocks.iter().filter(move |_| both.is_none());
        both.into_iter()
            .chain(alone)
            .filter_map(move |b| b.get(key))
    }

    /// A block of rock as it stands in the world.
    fn block(&self, (copy, key): (usize, [i32; 3])) -> Vec<RockChunk> {
        let Some(s) = self.stands[copy].as_ref() else {
            return Vec::new();
        };
        let mid = (DVec3::from(key.map(f64::from)) + 0.5) * BLOCK;
        let all = self.cube(&key);
        all.map(|c| (s.out(mid), s.turn, Arc::new(c.all())))
            .collect()
    }

    /// Stands the copies of the place where the track wants them for a cart at `s`.
    pub fn stand(&mut self, track: &Track, s: f64) {
        if let Some(ride) = self.ride {
            self.stands = ride.stands(yard::lap(), track, s, &self.stands);
        }
    }

    pub fn stands(&self) -> impl Iterator<Item = &Standing> {
        self.stands.iter().flatten()
    }

    pub fn take_drawn(&mut self) -> Option<Drawn> {
        self.drawn.take()
    }
}

impl Drawn {
    /// Builds all of a ride, and looks what of it is seen from where.
    fn new(ride: &Ride, rock: &Joined) -> (Self, Blocks, Sights) {
        let dress = ride.dress_with(|n, shown| rock.dress(n, shown));
        let (chunks, blocks) = draw_rock(rock, |m| ride.trim(m));
        let drawn = Drawn {
            rock: chunks,
            track: draw_track(rock, &dress, &ride.shown),
        };
        let sights = drawn.sights(rock, &ride.looked_from());
        (drawn, blocks, sights)
    }

    fn sights(&self, rock: &Joined, from: &[(usize, f64, f64)]) -> Sights {
        sights(rock, from, &self.things())
    }

    /// All of it as things to be seen or not, in the order that [`Part`] numbers them.
    pub fn things(&self) -> Vec<Thing> {
        let track = self.track.iter().map(|t| (t.mid, &t.spots, &t.lights));
        things(self.rock.iter().map(|c| c.mid), track)
    }
}

/// Chunks of rock by their middles, and stretches of track by their middles, spots and lights,
/// as things to be seen or not.
pub fn things<'a>(
    rock: impl Iterator<Item = DVec3>,
    track: impl Iterator<Item = (DVec3, &'a Vec<DVec3>, &'a Vec<Light>)> + Clone,
) -> Vec<Thing> {
    let lamps = track.clone().flat_map(|(mid, _, lights)| {
        let lamp = move |l: &Light| Thing::Lamp(mid + l.at.as_dvec3(), l.kind.burns().2 as f64);
        lights.iter().map(lamp)
    });
    let track = track.map(|t| Thing::Stands(t.1.clone()));
    rock.map(Thing::Rock).chain(track).chain(lamps).collect()
}

/// What of some things is seen from along lines of a rock, as far as there is anything drawn.
pub fn sights(rock: &Joined, from: &[(usize, f64, f64)], things: &[Thing]) -> Sights {
    let far = (FAR + FADE) as f64;
    Sights::new(&rock.parts, &rock.ways, from, things, far)
}

pub fn triangles(m: &Mesh) -> u32 {
    let n = m.indices().map_or(m.count_vertices(), |i| i.len());
    (n / 3) as u32
}

fn draw_rock(
    rock: &Joined,
    trim: impl Fn(&mut ChunkMesh) + Sync,
) -> (Vec<RockChunkMeshes>, Blocks) {
    meshes_of(&rock.drawn(trim))
}

/// Chunks of rock as the game draws them, and the cubes a wreck hits.
fn meshes_of(drawn: &[minecart_gen::mine::rock::Drawn]) -> (Vec<RockChunkMeshes>, Blocks) {
    let meshes = par_rows(drawn.len(), |i| RockChunkMeshes {
        mid: drawn[i].mid,
        mesh: to_bevy_mesh(&drawn[i].mesh),
    });
    let blocks = blocks_of(drawn.iter().flat_map(|d| d.faces()));
    (meshes, blocks)
}

fn blocks_of(faces: impl Iterator<Item = [DVec3; 3]>) -> Blocks {
    let mut blocks: HashMap<[i32; 3], Vec<[f32; 3]>> = HashMap::new();
    for at in faces {
        let key = block((at[0] + at[1] + at[2]) / 3.0);
        let mid = (DVec3::from(key.map(f64::from)) + 0.5) * BLOCK;
        let own = blocks.entry(key).or_default();
        own.extend(at.map(|p| (p - mid).as_vec3().to_array()));
    }
    let blocks = blocks.into_iter().map(|(k, v)| (k, Corners::of(&v)));
    blocks.collect()
}

/// Some chunks of rock put away, each with its middle, and the cubes a wreck hits.
pub fn put_rock<F: minecart_gen::mine::rock::Painted>(
    rock: &F,
    keys: &std::collections::BTreeSet<Key>,
    small: &minecart_gen::mine::rock::Blocks,
) -> (Vec<(DVec3, Packed)>, Blocks) {
    let all = minecart_gen::mine::rock::drawn_by(rock, keys, small, |d| {
        let put = Packed::of(&to_bevy_mesh(&d.mesh));
        // (A chunk is so many whole blocks.)
        ((d.mid, put), blocks_of(d.faces()))
    });
    let (put, blocks): (Vec<_>, Vec<Blocks>) = all.into_iter().unzip();
    (put, blocks.into_iter().flatten().collect())
}

fn draw_track(rock: &Joined, dress: &[Dress], shown: &[(f64, f64)]) -> Vec<Stretch> {
    draw_track_by(rock, dress, shown, |t| t)
}

/// The track with something made of each stretch at once, and only that kept.
pub fn draw_track_by<T: Send>(
    rock: &Joined,
    dress: &[Dress],
    shown: &[(f64, f64)],
    make: impl Fn(Stretch) -> T + Sync,
) -> Vec<T> {
    let lines: Vec<OnLine> = (0..shown.len())
        .map(|n| OnLine::of(&rock.ways[n], n, &dress[n]))
        .collect();
    let mut todo = Vec::new();
    for (n, &(a, b)) in shown.iter().enumerate() {
        let b = b.min(rock.ways[n].len());
        let at = cuts((a, b), lines[n].lying.iter().map(|l| l.span));
        todo.extend(at.windows(2).map(|w| (n, w[0], w[1])));
    }
    par_rows(todo.len(), |i| {
        let (n, a, b) = todo[i];
        make(stretch(rock, &lines[n], n, a, b))
    })
}

/// Where a line is cut into stretches, both its ends with them: about every [`STRETCH`] metres,
/// but never within a thing that lies in the way, which is drawn in one piece.
pub(super) fn cuts((a, b): (f64, f64), whole: impl Iterator<Item = (f64, f64)>) -> Vec<f64> {
    /// No cut this near to another for a thing's sake, metres.
    const NEAR: f64 = 4.0;
    let k = ((b - a) / STRETCH).round().max(1.0);
    let mut at: Vec<f64> = (0..=k as usize)
        .map(|i| a + (b - a) * i as f64 / k)
        .collect();
    for (lo, hi) in whole {
        let (lo, hi) = (lo.max(a), hi.min(b));
        let before = at.len();
        at.retain(|c| *c <= lo || *c >= hi);
        if at.len() == before {
            continue;
        }
        for end in [lo, hi] {
            if at.iter().all(|c| (c - end).abs() > NEAR) {
                at.push(end);
            }
        }
        at.sort_by(f64::total_cmp);
    }
    at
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
pub(super) const LINE_NO: u64 = 7_000;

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

fn stretch(rock: &Joined, own: &OnLine, line: usize, a: f64, b: f64) -> Stretch {
    let (way, dress) = (&rock.ways[line], &*own.dress);
    let mid = way.at(0.5 * (a + b)).pos;
    let offset = WorldOffset(mid);
    let (others, change) = beside(rock, line, a, b);
    let no = LINE_NO + line as u64;
    let mut seg = segment(no, way.even(a, b, 0.0), &way.gaps, change);
    seg.hazards.extend(own.hazards(a, b));
    let siblings = (!others.is_empty()).then(|| Siblings::on_sheet(&seg, others.iter().collect()));
    let siblings = siblings.as_ref();
    let here = |s: f64| s >= a && s < b;

    let rails = build_rails(&seg, &seg.samples, siblings, &own.bites, &offset);
    let mut wood = build_ties(&seg, a, b, siblings, &own.bites, &offset);
    let beams: Vec<Beam> = (dress.beams.iter())
        .filter(|(s, _)| here(*s))
        .map(|b| b.1)
        .collect();
    let mut timber = FlatMesh::new();
    draw_beams(&mut timber, &offset, &beams);
    let broken: Vec<_> = (own.broken.iter())
        .filter(|(s, _)| here(*s))
        .map(|b| b.1)
        .collect();
    draw_broken(&mut timber, &offset, &broken);
    for (s, ground) in dress.cribs.iter().filter(|c| here(c.0)) {
        for (x, y) in [-GAUGE_HALF, GAUGE_HALF].into_iter().zip(ground) {
            if own.lost(*s, x) {
                continue;
            }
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
        lights.push(Light {
            at: offset.render(lamp.light),
            kind: if lamp.open { Burns::Open } else { Burns::Drift },
        });
    }
    let mut lantern = None;
    let mut things = Vec::new();
    for lying in own.lying.iter().filter(|l| here(l.what.at())) {
        things.extend(lying.rocks(rock, way, &offset));
    }
    for lying in own.lying.iter().filter(|l| here(l.what.at())) {
        let Some((stop, glass, red)) = closed(rock, way, lying, &offset) else {
            continue;
        };
        things.push(stop);
        lantern = glass;
        lights.extend(red.into_iter().map(|at| Light {
            at,
            kind: Burns::Red,
        }));
    }
    let tnt: Vec<FullCart> = (own.lying.iter().filter(|l| here(l.what.at())))
        .filter_map(|l| l.tnt(rock, way, &dress.gravel))
        .collect();
    things.extend(tnt.iter().map(|t| t.spill(&offset)));
    things.iter().for_each(|thing| join(&mut wood, thing));
    let mut far = from_afar(way, own, no, &beams, (a, b), siblings, &seg, &offset);
    if !broken.is_empty() {
        let mut ends = FlatMesh::new();
        draw_broken(&mut ends, &offset, &broken);
        join(&mut far, &ends.build());
    }
    if let Some(on_right) = switch_stand(rock, line).filter(|_| a <= 0.0) {
        let mut stand = FlatMesh::new();
        super::track::build_switch_stand(&mut stand, &seg, on_right, &offset);
        let stand = stand.build();
        join(&mut wood, &stand);
        // (It says where the points are: seen as far as the track is.)
        join(&mut far, &stand);
    }
    // (What the cart ends at or has to lean for is seen as far as the track is.)
    things.iter().for_each(|thing| join(&mut far, thing));
    let along = |a: DVec3, b: DVec3| {
        let n = (a.distance(b) / 2.0).ceil().max(1.0);
        (0..=n as usize).map(move |i| a.lerp(b, i as f64 / n))
    };
    let mut spots: Vec<DVec3> = (seg.samples.iter().step_by(4))
        .map(|s| s.frame.pos)
        .collect();
    spots.extend(beams.iter().flat_map(|b| along(b.a, b.b)));
    let own_things = own.lying.iter().filter(|l| here(l.what.at()));
    spots.extend(own_things.flat_map(|l| l.spots()));
    Stretch {
        mid,
        spots,
        rails,
        wood,
        far,
        lamps: (!lamps.is_empty()).then(|| lamps.build()),
        lantern,
        lights,
        tnt,
    }
}

/// Whether a line begins at a switch, leaving one that goes on; and if so, whether the released
/// game's switch stand is on the right of its points: on the side it does not leave to.
fn switch_stand(rock: &Joined, line: usize) -> Option<bool> {
    /// So far on the two tracks are told apart, metres.
    const APART: f64 = 10.0;
    let own = &rock.ways[line];
    let End::On(m, at) = own.from else {
        return None;
    };
    let host = &rock.ways[m];
    if at >= host.len() - 0.5 {
        return None;
    }
    let (here, there) = (own.at(APART.min(own.len())), host.at(at + APART));
    Some((here.pos - there.pos).dot(there.right) < 0.0)
}

/// The released game's buffer stop where a lane is closed, with its red lantern: the wood, the
/// glass, and where it burns. Its face is where the cart meets it (`net::Ways`). `None` where
/// nothing warns of a boulder.
fn closed(
    rock: &Joined,
    way: &minecart_gen::mine::rock::Way,
    lying: &Lying,
    offset: &WorldOffset,
) -> Option<(Mesh, Option<Mesh>, Vec<Vec3>)> {
    let seg = &lying.seg;
    let (a, b) = (seg.s_start(), seg.s_end());
    // Its posts stand on the rock under the rails, or on the ties where there is none near.
    let ground = |s: f64, x: f64| in_way::ground(rock, way, s, x).unwrap_or(TIE_UNDERSIDE);
    let mut wood = FlatMesh::new();
    for prop in super::hazard_dress::buffer_stop_props(seg, a, b, &ground) {
        let (r, g, b) = prop.color;
        wood.obb(
            offset.render(prop.centre),
            prop.hx.as_vec3(),
            prop.hy.as_vec3(),
            prop.hz.as_vec3(),
            Color::srgb(r, g, b),
        );
    }
    if wood.is_empty() {
        return None;
    }
    let (glass, red) = super::track::build_lanterns(seg, a, b, offset);
    Some((wood.build(), glass, red))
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
    own: &OnLine,
    no: u64,
    beams: &[Beam],
    (a, b): (f64, f64),
    siblings: Option<&Siblings>,
    seg: &Segment,
    offset: &WorldOffset,
) -> Mesh {
    let dress = &*own.dress;
    let mut m = FlatMesh::new();
    // Where something lies in the way: each rail's missing lengths, and what is there instead.
    let lies = own.hazards(a, b).next().is_some();
    let voids = [-1.0, 1.0].map(|side| {
        let all = lies.then(|| super::track::rail_voids(seg, None, side));
        all.unwrap_or_default()
    });
    if lies {
        super::track::draw_bent_rails(&mut m, seg, &own.bites, offset);
    }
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
            if own.lost(*s, x) {
                continue;
            }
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
        // (How far it reaches to each side, where something lies in the way.)
        let Some((w0, w1)) = own.tie(seg, s, k - 1) else {
            continue;
        };
        let top = -RAIL_HEIGHT;
        let (low, l) = (top - TIE_THICKNESS, TIE_HALF_LEN);
        let color = timber_color(no, k - 1, 7);
        for (y, way) in [(top, 9.0), (low, -9.0)] {
            let face = [at(w0, y, -l), at(w1, y, -l), at(w1, y, l), at(w0, y, l)];
            m.quad(face[0], face[1], face[2], face[3], color, at(0.0, way, 0.0));
        }
        for (z, way) in [(-l, -9.0), (l, 9.0)] {
            let face = [
                at(w0, low, z),
                at(w1, low, z),
                at(w1, top, z),
                at(w0, top, z),
            ];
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
        let bar = |m: &mut FlatMesh,
                   (f, g): (&minecart_gen::track::Frame, &minecart_gen::track::Frame),
                   p: (f64, f64),
                   q: (f64, f64),
                   color: Color,
                   out: (f64, f64)| {
            let at = |f: &minecart_gen::track::Frame, p: (f64, f64)| {
                offset.render(f.pos + f.right * p.0 + f.up * p.1)
            };
            m.quad(at(f, p), at(f, q), at(g, q), at(g, p), color, at(f, out));
        };
        for (x, voids) in [-GAUGE_HALF, GAUGE_HALF].into_iter().zip(&voids) {
            let steel = steel_shade(0.55, no, i as u64, 3);
            let side = steel_shade(0.38, no, i as u64, 4);
            let (l, r, low) = (x - 0.033, x + 0.033, -RAIL_HEIGHT);
            for (u, v) in in_way::left_of((s(i), s(i + 1)), voids) {
                let on = (&way.at(u), &way.at(v));
                bar(&mut m, on, (l, 0.0), (r, 0.0), steel, (x, 9.0));
                bar(&mut m, on, (l, low), (l, 0.0), side, (-9.0, 0.0));
                bar(&mut m, on, (r, low), (r, 0.0), side, (9.0, 0.0));
                bar(&mut m, on, (l, low), (r, low), side, (x, -9.0));
            }
        }
        if dress.gravel.iter().any(|g| half > g.0 && half < g.1) {
            let look = BallastLook::default();
            let color = Color::srgb(look.color[0], look.color[1], look.color[2]);
            let (w, y) = (look.top_half_width, -look.top_below_rail);
            let (foot, low) = (look.foot_half_width, -look.foot_below_rail);
            bar(&mut m, (&f, &g), (-w, y), (w, y), color, (0.0, 9.0));
            bar(&mut m, (&f, &g), (-foot, low), (-w, y), color, (-9.0, 9.0));
            bar(&mut m, (&f, &g), (w, y), (foot, low), color, (9.0, 9.0));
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
pub struct Triangles(pub u32);

/// Shown from `from` metres off to `to`, fading into what is shown before and after it. (The
/// engine keeps every distinct range there ever was in a table of 65,535 and frees none: when
/// that is full, things come and go at wrong distances. So a range is never made anew while one
/// rides: `notes/rounds/mine-far-rock.md`.)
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

pub fn lamp_glass() -> StandardMaterial {
    StandardMaterial {
        base_color: LAMP_COLOR,
        emissive: LinearRgba::rgb(9.0, 6.5, 3.5),
        ..default()
    }
}

fn spawn_place(
    mut place: ResMut<Place>,
    cli: Res<crate::CliOptions>,
    settings: Res<TerrainSettings>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut plain: ResMut<Assets<StandardMaterial>>,
    mut materials: ResMut<Assets<Blended>>,
    mut commands: Commands,
) {
    let (Some(drawn), Some(ride)) = (place.take_drawn(), place.ride) else {
        return;
    };
    let middle = ride.dug.heart.c;
    let rock = plain.add(flat_material(0.0, 1.0));
    let steel = materials.add(blended(flat_material(0.75, 0.45)));
    let wood = materials.add(blended(flat_material(0.0, 0.95)));
    let glass = materials.add(blended(lamp_glass()));
    let red = materials.add(blended(super::track::lantern_glass()));
    /// Rock comes and goes whole, far off in the fog; the others blend.
    enum Looks {
        Rock,
        Of(Handle<Blended>),
    }
    // Everything once: what it looks like, where it is and from how far it is seen.
    struct Thing {
        name: &'static str,
        mesh: Handle<Mesh>,
        looks: Looks,
        at: Vec3,
        range: (f32, f32),
        casts: bool,
        part: usize,
        triangles: u32,
    }
    let mut part = 0;
    let mut things = Vec::new();
    for c in drawn.rock {
        things.push(Thing {
            name: "Rock",
            part,
            triangles: triangles(&c.mesh),
            mesh: meshes.add(c.mesh),
            looks: Looks::Rock,
            at: (c.mid - middle).as_vec3(),
            range: (0.0, FAR),
            casts: settings.cast_shadows,
        });
        part += 1;
    }
    let (mut lights, mut full) = (Vec::new(), Vec::new());
    for t in drawn.track {
        let at = (t.mid - middle).as_vec3();
        full.extend(t.tnt.into_iter().map(|cart| (part, cart)));
        lights.extend(t.lights.iter().map(|l| (at + l.at, l.kind)));
        let mut add = |name, mesh, material: &Handle<Blended>, range, casts| {
            things.push(Thing {
                name,
                part,
                triangles: triangles(&mesh),
                mesh: meshes.add(mesh),
                looks: Looks::Of(material.clone()),
                at,
                range,
                casts,
            });
        };
        add("Rails", t.rails, &steel, (0.0, FULL), true);
        add("Ties and timber", t.wood, &wood, (0.0, FULL), true);
        add("Track from afar", t.far, &wood, (FULL, FAR), false);
        if let Some(lamps) = t.lamps {
            add("Lamps", lamps, &glass, (0.0, FAR), false);
        }
        if let Some(lantern) = t.lantern {
            add("Lamps", lantern, &red, (0.0, FAR), false);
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
                let mut e = p.spawn((
                    Name::new(t.name),
                    Mesh3d(t.mesh.clone()),
                    Transform::from_translation(t.at),
                    Part(copy, t.part),
                    Triangles(t.triangles),
                ));
                match &t.looks {
                    Looks::Rock => e.insert((
                        MeshMaterial3d(rock.clone()),
                        VisibilityRange::abrupt(t.range.0, t.range.1),
                    )),
                    Looks::Of(material) => e.insert((
                        MeshMaterial3d(material.clone()),
                        range(t.range.0, t.range.1),
                    )),
                };
                if !t.casts {
                    e.insert(NotShadowCaster);
                }
            }
            for (part, cart) in &full {
                p.spawn((
                    Name::new("TNT cart"),
                    Part(copy, *part),
                    FullCartAt {
                        cart: cart.clone(),
                        middle,
                    },
                    Transform::default(),
                    Visibility::Inherited,
                ));
            }
            for (n, (at, kind)) in lights.iter().enumerate().filter(|_| !cli.no_lamps) {
                p.spawn((Part(copy, part + n), lamp(*at, *kind, true)));
            }
        });
    }
    info!(
        "the place: {} meshes and {} lamps, twice",
        things.len(),
        lights.len()
    );
}

/// A lamp of a place, `seen` or not yet.
pub fn lamp(at: Vec3, kind: Burns, seen: bool) -> impl Bundle {
    let (color, intensity, range) = kind.burns();
    (
        Name::new("Lamp"),
        PlaceLamp { range, seen },
        PointLight {
            color,
            intensity,
            range,
            radius: LAMP_SOURCE_RADIUS,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(at),
        Visibility::Hidden,
    )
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
    match choices.as_deref() {
        Some(Choices::Known(c)) => place.stands = c.stands(&track.track, cart.cur.s, &was),
        Some(Choices::Endless(_)) => return,
        None => place.stand(&track.track, cart.cur.s),
    }
    let Some(ride) = place.ride else { return };
    let middle = ride.dug.heart.c;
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
pub struct PlaceLamp {
    range: f32,
    pub seen: bool,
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
            let sights = place.sights.as_ref().filter(|_| !all);
            let seen = sights.map(|s| s.from(eye));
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

const KINDS: [&str; 5] = [
    "Rock",
    "Rails",
    "Ties and timber",
    "Track from afar",
    "Lamps",
];

/// Counts what is drawn of the place, against the most there may be in view.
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
        "in view from {:.0} to {s:.0} m, thousands of triangles: half the spots under {}, most {} (at {:.0} m: {}), over {} at {} of {n}; lamps: {} on average, {} at most",
        view.told,
        all(&spots[n / 2]) / 1000,
        all(most) / 1000,
        most.2,
        words.join(", "),
        MOST_IN_VIEW[0] / 1000,
        spots.iter().filter(|v| all(v) as usize > MOST_IN_VIEW[0]).count(),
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
        // The boulders and the fallen rocks about, face for face as they are drawn.
        let at = offset.0 + crash.focus.as_dvec3();
        for stand in place.stands() {
            for (mid, faces) in in_way::rocks_near(&place.rock, stand.back(at)) {
                let there = (stand.out(mid), stand.turn, Arc::new(faces));
                super::derail::rock_collider(&mut commands, &offset, &there);
            }
        }
    }
    let mut spots = Vec::new();
    for (_, at, v) in bodies.iter().filter(|b| *b.0 == RigidBody::Dynamic) {
        let p = offset.0 + at.translation.as_dvec3();
        spots.extend(WRECK.1.map(|t| p + v.0.as_dvec3() * t));
    }
    for key in place.blocks_near(&spots, WRECK.0) {
        if rock.there.insert(key) {
            for block in place.block(key) {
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
    use minecart_gen::mine::rock::{Cost, CHUNK};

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

    fn spots_of(m: &Mesh) -> impl Iterator<Item = Vec3> + '_ {
        let at = m.attribute(Mesh::ATTRIBUTE_POSITION).expect("positions");
        at.as_float3()
            .expect("of three")
            .iter()
            .map(|p| (*p).into())
    }

    /// No picture from anywhere along the rails has more than [`MOST_IN_VIEW`].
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
        let lines = Lines::lay(seed, ids, &Settings::named()).expect("places");
        let (lines, ride) = match choose {
            true => every_way(lines, over).map(|x| (x.0, x.1)),
            false => lines.ride(over),
        }
        .expect("a ride");
        let rock = Joined::dig(seed, &lines, &Digging::default());
        let (drawn, _, sights) = Drawn::new(&ride, &rock);
        // A buffer stop is there from afar too, not only its lantern's glass.
        for t in &drawn.track {
            let Some(glass) = &t.lantern else { continue };
            let at = spots_of(glass).next().expect("a glass has corners");
            let near = spots_of(&t.far).filter(|p| p.distance(at) < 1.0).count();
            assert!(near >= 100, "{near} corners of the stop at {:?}", t.mid);
        }
        // Every switch has its stand, near by and from afar, beside its points and off the track.
        let mut stands = 0;
        for (n, way) in rock.ways.iter().enumerate() {
            let Some(on_right) = super::switch_stand(&rock, n) else {
                continue;
            };
            let f = way.at(0.0);
            let side = if on_right { f.right } else { -f.right };
            let plate = f.pos + side * 1.3 + f.up * 1.5;
            let has = |t: &Stretch, mesh: &Mesh| {
                spots_of(mesh).any(|p| (t.mid + p.as_dvec3()).distance(plate) < 0.4)
            };
            let track = &drawn.track;
            assert!(track.iter().any(|t| has(t, &t.wood)), "no stand: line {n}");
            assert!(
                track.iter().any(|t| has(t, &t.far)),
                "none from afar: line {n}"
            );
            stands += 1;
        }
        println!("{name}: {stands} switch stands");
        let of = |m: &Mesh| triangles(m) as usize;
        let chunks = drawn.rock.iter().map(|c| Cost {
            mid: c.mid,
            round: 0.87 * CHUNK,
            sizes: vec![(0.0, of(&c.mesh))],
        });
        let track = drawn.track.iter().map(|t| Cost {
            mid: t.mid,
            round: 0.5 * STRETCH + 6.0,
            sizes: vec![(0.0, of(&t.rails) + of(&t.wood)), (FULL as f64, of(&t.far))],
        });
        let costs: Vec<Cost> = chunks.chain(track).collect();
        let far = (FAR + FADE) as f64;
        let [ahead, round] = sights.most(&rock.parts, &costs, FADE as f64, far);
        println!("{name}: {ahead} triangles in view at most, {round} zoomed out and looking round");
        assert!(ahead > 100_000 && ahead <= MOST_IN_VIEW[0] && round <= MOST_IN_VIEW[1]);
        // Whoever is under a track sees its ties and its rails, near by and from afar (user,
        // 2026-12-27: "maybe we should render the bottom of the ties").
        let [near, far, looks] = shown_from_below(&rock, &drawn);
        println!("{name}: from below {near} near by and {far} from afar of {looks} looks up");
        assert!(looks > 100 && near * 100 >= looks * 99 && far * 100 >= looks * 99);
    }

    /// Looks straight up at the middle of every seventh tie and at a rail beside it: how many of
    /// the looks meet a face turned down, near by and from afar, and how many there were.
    fn shown_from_below(rock: &Joined, drawn: &Drawn) -> [usize; 3] {
        let spots = |of: &[&Mesh]| -> Vec<Vec3> { of.iter().flat_map(|m| spots_of(m)).collect() };
        let meshes: Vec<(DVec3, [Vec<Vec3>; 2])> = (drawn.track.iter())
            .map(|t| (t.mid, [spots(&[&t.rails, &t.wood]), spots(&[&t.far])]))
            .collect();
        let track = &drawn.track;
        let mut shown = [0; 3];
        for (line, way) in rock.ways.iter().enumerate() {
            for k in (1..(way.len() / TIE_SPACING) as usize).step_by(7) {
                let s = k as f64 * TIE_SPACING;
                // (At a switch the ties may be the other track's, and lie between these.)
                let drawn = |t: &Stretch| t.spots.iter().any(|p| p.distance(way.at(s).pos) < 2.0);
                if !track.iter().any(drawn)
                    || way.is_bare(s)
                    || !beside(rock, line, s, s).0.is_empty()
                {
                    continue;
                }
                let (tie, rail) = (way.at(s), way.at(s + 0.5 * TIE_SPACING));
                // (Off the tie's very middle, where its two triangles meet.)
                let tie_at = tie.pos + tie.right * 0.1 + tie.tangent * 0.03;
                let rail_at = rail.pos + rail.right * GAUGE_HALF;
                for (at, up) in [(tie_at, tie.up), (rail_at, rail.up)] {
                    for (n, seen) in shown.iter_mut().take(2).enumerate() {
                        *seen += usize::from(meshes.iter().any(|(mid, of)| {
                            let eye = (at - *mid).as_vec3();
                            mid.distance(at) < 0.5 * STRETCH + 4.0
                                && (of[n].as_chunks::<3>().0.iter())
                                    .any(|f| faces_down_at(f, eye, up.as_vec3()))
                        }));
                    }
                    shown[2] += 1;
                }
            }
        }
        shown
    }

    /// Whether the line through `at` along `up` meets this triangle within half a metre under
    /// `at`, on its front, from below.
    fn faces_down_at(f: &[Vec3; 3], at: Vec3, up: Vec3) -> bool {
        // (No tie and no piece of a rail is this long.)
        if f[0].distance_squared(at) > 9.0 {
            return false;
        }
        let n = (f[1] - f[0]).cross(f[2] - f[0]);
        let slant = n.dot(up);
        if slant >= -1e-9 {
            return false;
        }
        let t = (f[0] - at).dot(n) / slant;
        let p = at + up * t;
        let inside = |a: Vec3, b: Vec3| (b - a).cross(p - a).dot(n) >= 0.0;
        (-0.5..0.0).contains(&t) && inside(f[0], f[1]) && inside(f[1], f[2]) && inside(f[2], f[0])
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
