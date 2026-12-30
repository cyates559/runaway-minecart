//! The density field (SPEC §6.1): `density(p) > 0` is solid rock. Base solid, carved by a
//! swept pill around every track segment (the greybox tube's cross-section: a circle about an
//! axis above the rails, cut flat by a floor below them; a trench under a full gap; a pocket
//! past a dead end for its rubble), the clearance envelope kept empty, fbm roughness on the
//! walls, a near-flat floor so the dressing sits on it. Everything is a function of the world
//! position, the seed and the carve list alone, so a chunk meshes the same whenever it is built
//! (SPEC §14 chunk-hash determinism). f64, Bevy-free.

use std::collections::HashMap;

use glam::{DQuat, DVec3};

use crate::mesh::{BlockClass, ChunkCoord, Field, MeshStyle, CHUNK_CELLS};
use crate::noise::{fbm, gradient_noise};
use crate::rng::mix64;
use crate::space::{Section, SpaceKind, SpaceLayout, SpaceParams};
use crate::track::{BlockKind, BranchKind, Frame, HazardKind, NodeKind, Segment, SegmentId, Track};

/// Depth of the pit under a full gap, metres below the tunnel floor, and the ramp at each end
/// (R6; the greybox tube and the voxel floor both read these).
pub const GAP_PIT_DEPTH: f64 = 3.0;
pub const GAP_PIT_RAMP: f64 = 1.5;
/// The pit opens this far before the last rail and closes this far after the first rail
/// beyond the gap (R10, user: the bed tapers out and "the final metres of rail stand on a
/// timber bent"), so the lip reads as track hanging over the drop.
pub const GAP_PIT_LEAD: f64 = 3.0;
/// A Trap's dead end is closed by the rock itself (user, 2026-12-18: "remove all the square
/// blocks ... from rubble from all obstacles and traps... they don't fit with the world"; a
/// pile of boxes in a pocket before): a slope of solid rock ([`Plug::scree`]) that starts
/// this high where the rails end (or at a rockfall's face, where the cart's front stops) and
/// rises this much per metre along the track until it meets the roof.
/// Past a collapse's last rail the slope starts this much later, so the rails' end is clear.
pub const SCREE_GAP: f64 = 0.3;
pub const SCREE_STEP: f64 = 0.7;
pub const SCREE_RISE: f64 = 1.3;
/// The carve runs this far behind the first sample of a run, then closes: the cart starts in a
/// tunnel, not against a wall.
pub const START_CARVE_BACK: f64 = 10.0;
/// Every n-th track sample becomes a carve sample (0.5 m at `Δs` = 0.25 m); inside an open
/// span (R10) every `CARVE_STEP_OPEN`-th (2 m).
const CARVE_STEP: usize = 2;
const CARVE_STEP_OPEN: usize = 8;
/// Chunks within this distance of an open leaf end that are not wholly behind its end plane are
/// left unmeshed: the continuation will carve there. Farther away the chunks are meshed and the
/// app un-meshes any a later segment touches (R8 `terrain::uncover_new_segments`).
pub const LEAF_EXCLUDE_RADIUS: f64 = 60.0;
/// The clearance envelope (SPEC §6.1): the cart's cross-section swept over every roll angle up
/// to `φ_fail`, plus the ties. Nothing solid may enter it.
pub const ENVELOPE_HALF_WIDTH: f64 = 1.1;
pub const ENVELOPE_BELOW: f64 = 0.3;
pub const ENVELOPE_ABOVE: f64 = 1.3;
/// On a banked bend the cart, the ties and the stringers under them lean with the rails, out of
/// the level envelope: its low side lies up to a metre under it at the steepest bank, and the
/// rock stood up through the ties and against the low rail there (fault hunt, 2026-12-24; the
/// user: "Timbers/rails Clipping through dirt/rock"). So a banked piece has the envelope a
/// second time, leaning with the rails: from this bank on, in full at [`BANK_CLEAR_FULL_DEG`].
pub const BANK_CLEAR_FROM_DEG: f64 = 6.0;
pub const BANK_CLEAR_FULL_DEG: f64 = 12.0;
/// How far under the rails the leaning envelope reaches at a full bank: the ties and the
/// stringers under them (a level piece has its floor further down than this anyway).
pub const BANK_CLEAR_BELOW: f64 = 0.55;

/// The ballast's clear zone (user, 2026-12-17: "I want to see gravel ~1.7m away from the
/// track and not dirt ... right now there's some spots where dirt is still touching the
/// ties/rails"): under a bedded piece the rock is air within `BED_CLEAR_HALF_WIDTH` of the
/// centre line above `BED_CLEAR_TOP` (metres over the rail plane). The lattice cuts the rock at
/// grid-edge midpoints, so sideways its steps bleed up to about 0.7 m in from the zone's edge,
/// which is why it reaches 2.3 m; the zone's floor is cut as an exact plane
/// (`BED_PLANE_HALF_WIDTH`), 0.46 m under the rails, about the tunnel floor's own height (0.74 m
/// until 2026-12-18, when the user asked for the gravel "a bit shorter/less wide at the
/// bottom": its side showed 0.36 m then, from the top 0.24 m under the rails, its foot
/// 1.55 m out; the same day, "just a tiny bit less wide and/or short": 0.30 m and 1.45 m; 2026-12-26, their pick C of
/// "the base part should be shorter just a tiny bit": 0.22 m and 1.31 m). The gravel's top
/// cannot come down, the ties would hang over it; so the dirt comes up, here and in
/// `DensityParams::floor`, and `TIMBER_FLOOR_DROP` takes it back under timber.
pub const BED_CLEAR_HALF_WIDTH: f64 = 2.3;
pub const BED_CLEAR_TOP: f64 = -0.46;
/// The zone's ceiling: it only clears the floor, never a wall or a ceiling.
pub const BED_CLEAR_CEIL: f64 = 0.0;

/// The floor plane of the clear zone is cut exactly (not at the lattice's midpoint) for grid
/// edges within this lateral distance of a bedded track (user, 2026-12-17: the gravel's edge
/// wandered with the steps under it); the zone's outer edge keeps the lattice's steps.
pub const BED_PLANE_HALF_WIDTH: f64 = BED_CLEAR_HALF_WIDTH - 0.05;

/// Over this distance past `gravel_reach` the gravel shading fades into the dirt.
pub const GRAVEL_FADE: f64 = 0.5;
/// The gravel shading reaches this far under the rail plane (the deepest the zone's dirt goes,
/// and some) and no higher than this over it.
const GRAVEL_BELOW: f64 = 2.5;
const GRAVEL_ABOVE: f64 = 0.5;

/// The open span's clear zone (R10 item 17, user 2026-12-17: "so many rocks in the track in
/// this cavern", seen at s = 13209 of seed 13466426571386268339, a sky cut): in a hall or a
/// sky cut the rock keeps `HALL_CLEAR_HALF_WIDTH` clear of the track on either side up to
/// `HALL_CLEAR_ABOVE` over the rails; under them `HALL_CLEAR_BELOW` in a hall (the trestle
/// stands on the hall's floor far below) and `SKY_CLEAR_BELOW` in a sky cut (the track runs
/// on the canyon's floor, whose 3 m roughness rose to the rails beside the track). Through a
/// mouth the zone grows from the clearance envelope with the span blend `big`, so the tunnel
/// before it is unchanged.
pub const HALL_CLEAR_HALF_WIDTH: f64 = 3.0;
pub const HALL_CLEAR_BELOW: f64 = 1.5;
pub const HALL_CLEAR_ABOVE: f64 = 3.0;
pub const SKY_CLEAR_BELOW: f64 = 0.5;

/// Thin rock between a hall and a tunnel beside it melts (user, 2026-12-18: "floating rock
/// behind me from the switch behind me meeting the cavern", seed 17816902216333056244 at
/// 8,483 m: the cut branch's tunnel ran 10 m beside the hall and a blade of rock hung from
/// the roof between the two). The hall's carve and the tunnel's are joined with a smooth
/// minimum of this width, metres: rock thinner than half of it between them is gone, and the
/// edge where they meet is rounded by up to a quarter of it.
pub const MELT: f64 = 4.0;

/// The polynomial smooth minimum of two signed distances (1-Lipschitz like its arguments, so
/// the block classifier's distance bound holds).
#[inline]
fn smooth_min(a: f64, b: f64, k: f64) -> f64 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

/// How far past a pill's straight part its clear zones reach along the track: on a curve the
/// neighbouring pills' straight parts leave thin wedges between them on the outside of the bend
/// (a few centimetres at 3 m out), which must not let a point fall out of every zone.
const ZONE_Z_SLACK: f64 = 0.25;

/// The open span zone's box at blend `big`: (half-width, below, above), metres.
fn hall_zone(big: f64, open_top: bool) -> (f64, f64, f64) {
    let b = big.clamp(0.0, 1.0);
    let below = if open_top {
        SKY_CLEAR_BELOW
    } else {
        HALL_CLEAR_BELOW
    };
    (
        ENVELOPE_HALF_WIDTH + (HALL_CLEAR_HALF_WIDTH - ENVELOPE_HALF_WIDTH) * b,
        ENVELOPE_BELOW + (below - ENVELOPE_BELOW) * b,
        ENVELOPE_ABOVE + (HALL_CLEAR_ABOVE - ENVELOPE_ABOVE) * b,
    )
}

/// Whether a point at a hall pill's local coordinates (from the rails) lies in its clear zone.
fn in_hall_zone(big: f64, open_top: bool, x: f64, y: f64, z_pen: f64) -> bool {
    let (hw, below, above) = hall_zone(big, open_top);
    z_pen < ZONE_Z_SLACK && x.abs() < hw && y > -below && y < above
}

/// Whether a point at the local coordinates `(x, y, z_pen)` of a bedded pill lies in its clear
/// zone.
fn in_bed_zone(x: f64, y: f64, z_pen: f64) -> bool {
    z_pen < ZONE_Z_SLACK
        && x.abs() < BED_CLEAR_HALF_WIDTH
        && y > BED_CLEAR_TOP
        && y < BED_CLEAR_CEIL
}

/// R10 fix (user, 2026-12-17: "replace more and more of the ballast with timber"; then, the
/// third play-test: "I want to try without mixing the ballast and timber, just either or"): a
/// whole track piece rides on timber instead of the ballast bed when its steepest grade passes
/// `TIMBER_GRADE_DEG` or its steepest bank `TIMBER_BANK_DEG`, else the whole piece is bedded;
/// the change is at the piece joint, never along a piece. The carve lowers the floor by
/// `TIMBER_FLOOR_DROP` under a timbered piece, so the cribs under the stringers stand about
/// 0.4 m tall over the dirt.
/// 8° since 2026-12-18 (the user: "being that the gravel looks better I would say we can start
/// to use it a bit more, say on a bit steeper of grades"; asked, 8° of 6, 8, 10): 4° left 11 %
/// of the first 3 km bedded and nothing after, 8° about 65 % early and 30 % at 35 km.
pub const TIMBER_GRADE_DEG: f64 = 8.0;
pub const TIMBER_BANK_DEG: f64 = 12.0;
pub const TIMBER_FLOOR_DROP: f64 = 0.43;
/// The thresholds are read with this much slack, so rounding never decides (a piece at
/// exactly the limit is bedded).
const TIMBER_THRESHOLD_SLACK_DEG: f64 = 0.01;

/// A piece that touches a hall of the layout, or starts or ends within this of one by arc
/// length, rides on timber whole (2026-12-18, with the 8° limit): a hall's round end scoops the
/// floor out up to about 15 m past the hall (its full-size pills' caps), and a bed laid up to
/// the mouth hung over that. The user on a bed near a hall: "I don't think gravel would ever
/// be good for this".
pub const HALL_TIMBER_REACH: f64 = 20.0;

/// Whether a piece over `s0..s1` touches or comes within [`HALL_TIMBER_REACH`] of a hall.
pub fn near_hall(space: &SpaceLayout, s0: f64, s1: f64) -> bool {
    space
        .open_spans(s0 - HALL_TIMBER_REACH, s1 + HALL_TIMBER_REACH)
        .iter()
        .any(|sp| sp.kind == SpaceKind::Cavern)
}

/// The grade and the bank of a frame, degrees, both unsigned.
pub fn grade_and_bank_deg(f: &Frame) -> (f64, f64) {
    let (r, u) = level_basis(f.tangent);
    let pitch = f.tangent.y.clamp(-1.0, 1.0).asin().abs().to_degrees();
    let bank = f.up.dot(r).atan2(f.up.dot(u)).abs().to_degrees();
    (pitch, bank)
}

/// Whether a piece rides on timber (user, 2026-12-17: "either or", per piece): its steepest
/// sample passes the grade or the bank threshold.
pub fn segment_timbered(seg: &Segment) -> bool {
    if let Some(was) = seg.timbered_before_cut {
        return was;
    }
    seg.near_hall
        || seg.samples.iter().any(|smp| {
            let (pitch, bank) = grade_and_bank_deg(&smp.frame);
            pitch > TIMBER_GRADE_DEG + TIMBER_THRESHOLD_SLACK_DEG
                || bank > TIMBER_BANK_DEG + TIMBER_THRESHOLD_SLACK_DEG
        })
}

/// How much of a piece is carried on timber instead of the ballast bed: 1 for a timbered
/// piece, 0 for a bedded one (the per-piece rule; kept as a factor for the carve and the bed).
pub fn timber_carry(seg: &Segment) -> f64 {
    if segment_timbered(seg) {
        1.0
    } else {
        0.0
    }
}

/// Where the bed of a piece ends against timber (user, 2026-12-17: "the bed's last tie on a
/// short bent so nothing floats"): at a piece joint where not every piece meeting there is
/// carried the same way, the bedded pieces taper their bed out toward the joint and a short
/// bent stands at the joint. `start` is such a joint at the segment's start node, `end` at
/// its end node.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BedJoints {
    pub start: bool,
    pub end: bool,
}

impl BedJoints {
    pub const NONE: BedJoints = BedJoints {
        start: false,
        end: false,
    };

    /// The joints of `seg` in `track`: the start node joins the parent and all its children
    /// (the siblings), the end node this segment and its children.
    pub fn of(track: &Track, seg: &Segment) -> BedJoints {
        let mine = segment_timbered(seg);
        let differs = |other: &Segment| segment_timbered(other) != mine;
        let start = seg.parent.is_some_and(|pid| {
            track.segment_by_id(pid).is_some_and(|parent| {
                differs(parent)
                    || track
                        .segments()
                        .any(|c| c.parent == Some(pid) && c.id != seg.id && differs(c))
            })
        });
        let end = track
            .segments()
            .any(|c| c.parent == Some(seg.id) && differs(c));
        BedJoints { start, end }
    }
}

/// R10 fix (user, 2026-12-17: the sky-cut walls "end in floating blocks where the chunks
/// stop"): a sky cut is a canyon in a plateau at the wall height. Every `LID_SPACING` metres
/// of a cut one pill is a lid pill: above the rim the field is air across a box wider and
/// longer than any chunk the cut lists, so the last meshed chunks close the rim instead of
/// ending in an open edge.
pub const LID_SPACING: f64 = 24.0;

/// Depth of the pit under the tunnel floor at arc length `s` (zero outside full gaps).
pub fn gap_pit_depth(seg: &Segment, s: f64) -> f64 {
    seg.hazards
        .iter()
        .filter(|h| h.kind == HazardKind::FullGap)
        .map(|h| {
            let a = (s - (h.s0 - GAP_PIT_LEAD)) / GAP_PIT_RAMP;
            let b = ((h.s1 + GAP_PIT_LEAD) - s) / GAP_PIT_RAMP;
            let t = a.min(b).clamp(0.0, 1.0);
            GAP_PIT_DEPTH * t * t * (3.0 - 2.0 * t)
        })
        .fold(0.0, f64::max)
}

/// How far past a segment's last sample its carve continues at full section before the rock
/// closes it: a buffer stop's pocket holds the stop (the hemisphere of the last pill then
/// closes behind); a Trap's other endings and a cut stub get a short pocket that a rock plug
/// fills (a scree slope, the §6.1 plug); an open leaf is continued by the next segment and
/// gets none.
pub fn end_extension(seg: &Segment) -> f64 {
    if !seg.ends_dead() {
        return 0.0;
    }
    let trap_end = seg.hazards.iter().any(|h| h.kind == HazardKind::DeadEnd);
    if !trap_end {
        return 1.0;
    }
    let buffer = seg.hazards.iter().any(|h| {
        matches!(
            h.kind,
            HazardKind::Block {
                kind: BlockKind::BufferStop
            }
        )
    });
    if buffer {
        3.0
    } else {
        1.0
    }
}

/// Where the rock slope that closes a Trap's dead end starts, as an arc length: a rockfall's
/// face (the cart's front stops there, metres before the rails end; the rails beyond are
/// buried), [`SCREE_GAP`] past the rails' end of a collapse. `None` for a buffer stop (its pocket closes behind it) and for every segment
/// that is not a Trap's end.
pub fn scree_start(seg: &Segment) -> Option<f64> {
    if !seg.ends_dead() || !seg.hazards.iter().any(|h| h.kind == HazardKind::DeadEnd) {
        return None;
    }
    match seg.hazards.iter().find_map(|h| match h.kind {
        HazardKind::Block { kind } => Some((kind, h.s0)),
        _ => None,
    }) {
        // (A boulder or a cart full of TNT is on a lane that runs on, never at a Trap's end.)
        Some((
            BlockKind::BufferStop
            | BlockKind::Boulder(_)
            | BlockKind::RailsEnd(_)
            | BlockKind::Tnt(_),
            _,
        )) => None,
        Some((BlockKind::Rockfall, at)) => {
            Some((at + crate::track::CART_LENGTH * 0.5).clamp(seg.s_start(), seg.s_end()))
        }
        None => Some(seg.s_end() + SCREE_GAP),
    }
}

/// Tracks side by side under one wide timber set are carved this much bigger again: its second
/// beam lies over the first.
const WIDE_SET_SWELL: f64 = 0.35;

/// Level (unbanked) basis for a tangent: `(right, up)`. The tunnel follows yaw and pitch only,
/// so its floor stays level through banked curves (the same rule as the greybox tube, R1).
// (The new mine's rock asks it: clippy.toml.)
#[cfg_attr(not(test), deny(clippy::disallowed_methods))]
pub fn level_basis(tangent: DVec3) -> (DVec3, DVec3) {
    let right = tangent.cross(DVec3::Y).normalize_or_zero();
    let right = if right.length_squared() < 0.5 {
        DVec3::X
    } else {
        right
    };
    let up = right.cross(tangent).normalize();
    (right, up)
}

/// The field's knobs (SPEC §16 "Chunk cell size" and friends; F2 "Terrain", applied by a rebuild).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DensityParams {
    /// How the surface is placed on the grid (the user's pick after R8: the lattice).
    pub mesh_style: MeshStyle,
    /// Tunnel radius about the axis, metres (the greybox tube's 3.5 m, so R1–R7's dressing fits).
    pub tunnel_radius: f64,
    /// Height of the tunnel axis above the rail plane.
    pub axis_height: f64,
    /// Floor height relative to the rail plane (negative: below the rails).
    pub floor: f64,
    /// Half-width of the trench under a full gap.
    pub pit_half_width: f64,
    /// fbm roughness amplitude on walls and ceiling, metres (positive moves rock inward).
    pub wall_noise: f64,
    /// Base wavelength of the roughness, metres; each octave halves it.
    pub noise_scale: f64,
    pub noise_octaves: u32,
    pub noise_gain: f64,
    /// Roughness amplitude on the floor (small: rocks and posts sit on it).
    pub floor_noise: f64,
    /// Slow variation of the tunnel radius along the track, metres, and its wavelength.
    pub radius_wobble: f64,
    pub radius_wobble_len: f64,
    /// Roughness fades to nothing within this distance of the clearance envelope.
    pub envelope_margin: f64,
    /// Marching-tetrahedra cell size, metres (32³ cells per chunk).
    pub cell_size: f64,
    /// Shading: ambient-occlusion strength (0 = none) and probe reach, metres.
    pub ao_strength: f64,
    pub ao_reach: f64,
    /// Per-face brightness jitter (fraction).
    pub color_jitter: f64,
    /// Strata: band height, metres, and brightness contrast between bands (fraction).
    pub strata_height: f64,
    pub strata_contrast: f64,
    /// The lattice grid's rotation relative to the world, degrees: a straight along a world axis
    /// then never lines up with the grid, so its facets do not repeat slice after slice.
    pub grid_yaw_deg: f64,
    pub grid_pitch_deg: f64,
    /// Add a per-seed yaw of up to ±`grid_yaw_seeded_deg` to `grid_yaw_deg`, so runs differ in
    /// how the grid meets the track (pitch stays as set: any pitch terraces level floors).
    pub grid_yaw_seeded_deg: f64,
    /// A per-sample-point hash offset of the density, metres, that breaks exact periodicity.
    pub dither: f64,
    /// Rock and floor-dirt colours, sRGB.
    pub rock: [f32; 3],
    pub dirt: [f32; 3],
    /// The rock beside a ballast bed is shaded as gravel out to `gravel_reach` metres from
    /// the centre line, fading to dirt over the next `GRAVEL_FADE` (user, 2026-12-17: "making
    /// the dirt look just like gravel in those areas (1.75m or so)", so the lattice's stair
    /// steps beside the sloped bed read as gravel). sRGB, the ballast's colour by default.
    pub gravel: [f32; 3],
    pub gravel_reach: f64,
    /// R10: a second, low-frequency roughness inside caverns and sky cuts (amplitude in
    /// metres at the middle of a span, fading over the mouth; its base wavelength), so a
    /// hall is not a scaled-up tube.
    pub cavern_noise: f64,
    pub cavern_noise_scale: f64,
}

impl Default for DensityParams {
    fn default() -> Self {
        Self {
            mesh_style: MeshStyle::Lattice,
            tunnel_radius: 3.25,
            axis_height: 0.8,
            floor: -0.52,
            pit_half_width: 2.2,
            wall_noise: 0.35,
            noise_scale: 6.0,
            noise_octaves: 3,
            noise_gain: 0.5,
            floor_noise: 0.05,
            radius_wobble: 0.25,
            radius_wobble_len: 35.0,
            envelope_margin: 0.6,
            cell_size: 0.8,
            ao_strength: 0.55,
            ao_reach: 1.2,
            color_jitter: 0.06,
            strata_height: 2.6,
            strata_contrast: 0.12,
            grid_yaw_deg: 0.0,
            grid_pitch_deg: 0.0,
            grid_yaw_seeded_deg: 20.0,
            dither: 0.25,
            rock: [0.46, 0.44, 0.41],
            dirt: [0.42, 0.35, 0.27],
            gravel: [0.36, 0.38, 0.43],
            gravel_reach: 0.0,
            cavern_noise: 3.0,
            cavern_noise_scale: 24.0,
        }
    }
}

impl DensityParams {
    /// A hash of every value, so a settings change is noticed (the terrain rebuilds).
    pub fn hash(&self) -> u64 {
        let mut h = 0x5EED_u64;
        let mut mix = |x: f64| {
            h = mix64(h ^ (x * 1e6).round() as i64 as u64);
        };
        for v in [
            self.tunnel_radius,
            self.axis_height,
            self.floor,
            self.pit_half_width,
            self.wall_noise,
            self.noise_scale,
            self.noise_octaves as f64,
            self.noise_gain,
            self.floor_noise,
            self.radius_wobble,
            self.radius_wobble_len,
            self.envelope_margin,
            self.cell_size,
            self.ao_strength,
            self.ao_reach,
            self.color_jitter,
            self.strata_height,
            self.strata_contrast,
            self.mesh_style as u8 as f64,
            self.grid_yaw_deg,
            self.grid_pitch_deg,
            self.grid_yaw_seeded_deg,
            self.dither,
            self.cavern_noise,
            self.cavern_noise_scale,
        ] {
            mix(v);
        }
        mix(self.gravel_reach);
        for c in self
            .rock
            .iter()
            .chain(self.dirt.iter())
            .chain(self.gravel.iter())
        {
            mix(*c as f64);
        }
        h
    }

    /// How far from a carve sample's position rock can still be affected by it.
    /// How far from a pill's rail point its carve can reach: the top of the section (the axis
    /// height plus the radius) or the bottom of the deepest pocket (a full gap's pit),
    /// whichever is farther, plus the wobble, the roughness and a margin. A point farther than
    /// this from every pill is solid without looking (so the figure must cover every carved
    /// point, else the surface snaps to the grid there).
    pub fn reach(&self) -> f64 {
        let top = self.axis_height + self.tunnel_radius;
        let bottom = -(self.floor - GAP_PIT_DEPTH);
        top.max(bottom) + self.radius_wobble + self.wall_noise + 0.6
    }
}

/// One pill of the carve: the track frame at a point, the tunnel radius and floor there.
#[derive(Clone, Copy, Debug)]
pub struct CarveSample {
    /// The rail-plane centre line point.
    pub pos: DVec3,
    pub tangent: DVec3,
    /// Level basis (see [`level_basis`]).
    pub right: DVec3,
    pub up: DVec3,
    /// The bank of the rails there, as the cosine and the sine of the roll: the rails' own up
    /// is `up * roll.0 + right * roll.1`. `(1, 0)` on level rails.
    pub roll: (f64, f64),
    pub radius: f64,
    /// Floor height relative to the rail plane, the pit under a full gap included.
    pub floor: f64,
    /// Half the spacing to the neighbouring pills: the straight part of this one.
    pub half_len: f64,
    /// A Trap branch: the rock is darker and browner (the R6 tell carried into the terrain).
    pub trap: bool,
    pub s: f64,
    pub seg: SegmentId,
    /// A tunnel beside another track's hall ([`crate::halls::HallPlace::Near`]): thin rock
    /// between the two melts ([`MELT`]).
    pub near: bool,
    /// The pill belongs to track the cart can still reach (R9 streaming: only live pills ask
    /// for their chunks to be meshed; a discarded branch's pills still carve, §6.1).
    pub live: bool,
    /// How much higher than usual this pill's section reaches (metres): the predicted flight
    /// height over an airtime piece (`SegmentInfo::flight_top`, user 2026-12-16: the tub
    /// clipped the ceiling over a crest). [`DensityField::pill_sd`] raises the section's
    /// centre by half of it and grows the radius by half, so the ceiling follows the flight
    /// while the floor, the local coordinates and the clearance envelope stay on the rails.
    pub lift: f64,
    /// R10 open spans. The section's circle is centred `axis` above the rail plane (the
    /// tunnel's `axis_height`; a cavern's dome centre); a box slot `slot_hw` wide reaches
    /// from the floor up to the axis (the pit trench under a full gap, or a hall's walls);
    /// `x_off` shifts the whole section sideways (the hall wanders); `open_top` makes the
    /// slot a canyon with no ceiling whose half-width grows by `flare` per metre of height;
    /// `big` is the span blend in `[0, 1]` that scales the low-frequency roughness.
    pub axis: f64,
    pub slot_hw: f64,
    pub x_off: f64,
    pub open_top: bool,
    pub flare: f64,
    pub big: f64,
    /// How far beyond `reach` this pill's carve extends: sideways, up and down (a world-axis
    /// box around `pos`), and the box's half-diagonal for the sphere test.
    pub ext: DVec3,
    pub ext_r: f64,
    /// A lid pill of a sky cut (R10 fix, see [`LID_SPACING`]): above `top` (metres over the
    /// rails) the field is air across a box `lid_hw` wide, `lid_hl` long and `lid_h` tall.
    /// `top` is infinite on every other pill.
    pub top: f64,
    pub lid_hw: f64,
    pub lid_hl: f64,
    pub lid_h: f64,
    /// The pill carries a ballast bed (a bedded piece, no pit, not in a hall): the rock keeps
    /// out of the bed's clear zone (`BED_CLEAR_HALF_WIDTH`, `BED_CLEAR_TOP`).
    pub bed: bool,
}

impl CarveSample {
    /// [`Self::roll`] as the clearance envelope leans with it: not at all on a gravel bed,
    /// which banks 12 degrees at most and lies on a floor cut for it.
    fn leaning(&self) -> (f64, f64) {
        if self.bed {
            (1.0, 0.0)
        } else {
            self.roll
        }
    }

    /// The box this pill is filed under in the candidate grid: its carve, and a lid pill's
    /// plateau box (world axes, so the longer lid side counts both ways).
    pub fn file_bounds(&self) -> (DVec3, DVec3) {
        let (lo, hi) = self.bounds(0.0);
        if !self.top.is_finite() {
            return (lo, hi);
        }
        let side = self.lid_hw.max(self.lid_hl);
        let lat = DVec3::new(side, 0.0, side);
        (
            lo.min(self.pos - lat),
            hi.max(self.pos + lat + DVec3::new(0.0, self.top + self.lid_h, 0.0)),
        )
    }

    /// The world-space box this pill can carve, `reach` included.
    pub fn bounds(&self, reach: f64) -> (DVec3, DVec3) {
        (
            self.pos - DVec3::new(self.ext.x + reach, self.ext.z + reach, self.ext.x + reach),
            self.pos + DVec3::new(self.ext.x + reach, self.ext.y + reach, self.ext.x + reach),
        )
    }
}

/// The pills of one segment in the carve list: a contiguous index range, and where its rails
/// end (the pocket past a dead end extends further).
#[derive(Clone, Copy, Debug)]
struct SegPills {
    first: u32,
    end: u32,
    s_end: f64,
}

/// The pills beside the tunnel's own at a ledge of the test yard (`crate::yard::Ledge`, W1b),
/// every 2 m: the hollow beside the shelf, a dome's width across from the shelf's edge down to
/// its floor, and over an open ledge a second pill that takes the tunnel's roof away down to
/// the tunnel's floor and no lower.
fn yard_side_pills(base: &CarveSample, params: &DensityParams) -> [Option<CarveSample>; 2] {
    let every = 2.0;
    let step = CARVE_STEP as f64 * crate::SAMPLE_SPACING;
    if (base.s / every).floor() == ((base.s - step) / every).floor() {
        return [None, None];
    }
    let Some((ledge, t)) = crate::yard::ledge_at(base.s).filter(|(_, t)| *t > 0.05) else {
        return [None, None];
    };
    let common = CarveSample {
        half_len: every * 0.5 + step,
        lift: 0.0,
        open_top: false,
        flare: 0.0,
        big: 0.0,
        top: f64::INFINITY,
        lid_hw: 0.0,
        lid_hl: 0.0,
        lid_h: 0.0,
        bed: false,
        near: false,
        ..*base
    };
    let hw = t * ledge.half_width;
    let mut beside = CarveSample {
        radius: hw,
        slot_hw: hw,
        x_off: ledge.edge + hw,
        axis: params.axis_height + t * (ledge.height - ledge.half_width - params.axis_height),
        floor: params.floor - t * ledge.depth,
        ext: DVec3::new(
            ledge.edge + 2.0 * hw + 1.0,
            t * ledge.height + 1.0,
            t * ledge.depth + 1.0,
        ),
        ..common
    };
    beside.ext_r = beside.ext.length();
    let over = ledge.open_above.then(|| {
        let r = t * ledge.over_radius;
        let mut over = CarveSample {
            radius: r,
            slot_hw: 0.0,
            x_off: ledge.over_x,
            axis: params.axis_height + t * (ledge.over_axis - params.axis_height),
            floor: params.floor,
            ext: DVec3::new(
                ledge.over_x.abs() + r + 1.0,
                t * ledge.over_axis + r + 1.0,
                0.0,
            ),
            ..common
        };
        over.ext_r = over.ext.length();
        over
    });
    [Some(beside), over]
}

/// The rock plug that closes a cut stub (SPEC §6.1: "discarding never un-carves; the stub's
/// closing wall is an added rock plug at the stub end"): a box across the tunnel in the stub's
/// end frame, solid whatever the carve says, placed [`PLUG_GAP`] past the last rail.
#[derive(Clone, Copy, Debug)]
pub struct Plug {
    /// Centre of the box.
    pub pos: DVec3,
    pub tangent: DVec3,
    pub right: DVec3,
    pub up: DVec3,
    pub half_len: f64,
    pub half_width: f64,
    /// Vertical extent relative to the centre (level frame).
    pub y_lo: f64,
    pub y_hi: f64,
    /// A scree slope instead of a box: the floor's height (relative to the centre) and the
    /// rock's surface over it, [`SCREE_STEP`] at the box's near end rising [`SCREE_RISE`] per
    /// metre along the tangent.
    pub scree: Option<f64>,
    pub seg: SegmentId,
    /// A round column of radius `half_width` about the centre's plumb line in place of the
    /// box (the test yard's rock pier, W1b).
    pub round: bool,
    /// Slow roughness added to the plug's faces, metres (0: flat faces, as a stub's plug).
    pub rough: f64,
}

/// The plug starts this far past the stub's last rail and is this thick, metres.
pub const PLUG_GAP: f64 = 1.0;
pub const PLUG_THICKNESS: f64 = 3.0;

impl Plug {
    /// Solid density of the plug at `p` (positive inside the box), and its sphere of influence.
    pub fn sd(&self, p: DVec3) -> f64 {
        let rel = p - self.pos;
        let z = rel.dot(self.tangent);
        let x = rel.dot(self.right);
        let y = rel.dot(self.up);
        let side = if self.round {
            self.half_width - (x * x + z * z).sqrt()
        } else {
            (self.half_len - z.abs()).min(self.half_width - x.abs())
        };
        let sd = side.min(y - self.y_lo).min(self.y_hi - y);
        match self.scree {
            Some(floor) => sd.min(floor + SCREE_STEP + SCREE_RISE * (z + self.half_len) - y),
            None => sd,
        }
    }

    pub fn bound_radius(&self) -> f64 {
        (self.half_len.powi(2)
            + self.half_width.powi(2)
            + self.y_lo.abs().max(self.y_hi.abs()).powi(2))
        .sqrt()
            + self.rough
    }

    /// The box's eight corners.
    pub fn corners(&self) -> [DVec3; 8] {
        let mut out = [DVec3::ZERO; 8];
        for (k, c) in out.iter_mut().enumerate() {
            let z = if k & 1 != 0 {
                self.half_len
            } else {
                -self.half_len
            };
            let x = if k & 2 != 0 {
                self.half_width
            } else {
                -self.half_width
            };
            let y = if k & 4 != 0 { self.y_hi } else { self.y_lo };
            *c = self.pos + self.tangent * z + self.right * x + self.up * y;
        }
        out
    }
}

/// The carve list: every pill of every segment (stubs and discarded branches included, §6.1),
/// bucketed in a uniform grid for the nearest-pill search. Grows a segment at a time as the
/// planner adds them (R9 streaming) and forgets segments far behind the cart; a forgotten
/// pill stays in `samples` as a tombstone (not in the grid, so never visited).
#[derive(Clone)]
pub struct TrackCarve {
    pub samples: Vec<CarveSample>,
    grid: HashMap<(i32, i32, i32), Vec<u32>>,
    cell: f64,
    /// Distance from a pill's `pos` beyond which it cannot affect the density.
    pub reach: f64,
    pub min: DVec3,
    pub max: DVec3,
    by_seg: HashMap<SegmentId, SegPills>,
    /// Where a segment runs inside another track's hall it makes no pills; the hall's volume
    /// around it (a world box and the arc length), so the segment still asks for the chunks
    /// its rails pass through ([`DensityField::chunks_of_segment`]). Without it only the
    /// hall's owner asked, and stopped when its branch was cut at a fork (R10 review).
    asks: HashMap<SegmentId, Vec<(DVec3, DVec3, f64)>>,
    /// Plugs closing cut stubs, by the stub segment.
    pub plugs: Vec<Plug>,
    seed: u64,
    params: DensityParams,
    /// Where the mine opens up (R10): the pills follow its section.
    pub space: SpaceLayout,
    /// The world halls (R10 item 16), observed segment by segment in plan order as they are
    /// added: a hall is carved by its owner's pills only; another track's pills inside it are
    /// not made (they would carve nothing the hall has not) and ask for no chunks.
    pub halls: crate::halls::HallMap,
}

impl TrackCarve {
    pub fn new(seed: u64, params: &DensityParams, space: SpaceParams) -> Self {
        let reach = params.reach();
        Self {
            samples: Vec::new(),
            grid: HashMap::new(),
            cell: reach.max(1.0),
            reach,
            min: DVec3::splat(f64::INFINITY),
            max: DVec3::splat(f64::NEG_INFINITY),
            by_seg: HashMap::new(),
            asks: HashMap::new(),
            plugs: Vec::new(),
            seed,
            params: *params,
            space: SpaceLayout::new(seed, space),
            halls: crate::halls::HallMap::new(
                params.tunnel_radius,
                params.axis_height,
                params.cavern_noise + 0.5,
            ),
        }
    }

    pub fn from_track(track: &Track, seed: u64, params: &DensityParams) -> Self {
        let mut carve = Self::new(seed, params, SpaceParams::default());
        for seg in track.drawn_segments() {
            carve.add_segment(seg);
        }
        carve
    }

    /// Add a segment's pills (nothing if the segment is already in the list).
    pub fn add_segment(&mut self, seg: &Segment) {
        if self.by_seg.contains_key(&seg.id) {
            return;
        }
        self.halls.observe_segment(seg, &self.space);
        let halls = &self.halls;
        let params = &self.params;
        let seed = self.seed;
        let first = self.samples.len() as u32;
        let step = CARVE_STEP as f64 * crate::SAMPLE_SPACING;
        let radius_at = |s: f64| -> f64 {
            params.tunnel_radius
                + params.radius_wobble
                    * gradient_noise(
                        seed ^ 0x7E55,
                        DVec3::new(s / params.radius_wobble_len.max(1.0), 0.37, 0.61),
                    )
        };
        let trap = seg.info.kind == BranchKind::Trap;
        let carve_reach = self.reach;
        let mut last_lid: Option<f64> = None;
        let n = seg.samples.len();
        // The tallest predicted flight over an airtime piece, replayed: the tunnel rises with
        // it so the cart has the same headroom in the air as on the rails.
        let path: Vec<(f64, f64)> = seg
            .info
            .flight_top
            .and_then(|top| {
                let i = seg.samples.partition_point(|smp| smp.s < top.s_lift - 1e-6);
                // A stub cut short of its lift-off keeps the record but has no flight.
                (i < seg.samples.len())
                    .then(|| {
                        crate::track::simulate_flight_path(top.gravity, &seg.samples, i, top.v)
                    })
                    .flatten()
            })
            .map(|(_, path)| path)
            .unwrap_or_default();
        let lift_at = |s: f64| -> f64 {
            if path.len() < 2 || s <= path[0].0 || s >= path[path.len() - 1].0 {
                return 0.0;
            }
            let k = path
                .partition_point(|(ps, _)| *ps < s)
                .clamp(1, path.len() - 1);
            let (s0, h0) = path[k - 1];
            let (s1, h1) = path[k];
            let t = ((s - s0) / (s1 - s0).max(1e-9)).clamp(0.0, 1.0);
            h0 + (h1 - h0) * t
        };
        let space = self.space;
        // R10 fix (user, 2026-12-17): the floor drops under a timbered piece, whole pieces only.
        let carry = timber_carry(seg);
        let mut asks: Vec<(DVec3, DVec3, f64)> = Vec::new();
        let mut push =
            |pos: DVec3, tangent: DVec3, banked: DVec3, s: f64, pit: f64, half_len: f64| {
                let (right, up) = level_basis(tangent);
                let roll = (banked.dot(up), banked.dot(right));
                let lift = lift_at(s);
                // R10 item 16: only a hall's owner carves it; another track inside it makes no
                // pill; one near it (under its floor, over its crown, in its walls) is a tunnel.
                let mut sec = space.section_at(s);
                let place = if halls.halls.is_empty() {
                    crate::halls::HallPlace::Clear
                } else {
                    halls.place(seg.id, s, pos, lift)
                };
                match place {
                    crate::halls::HallPlace::Owner { .. } => {}
                    crate::halls::HallPlace::Inside { hall, .. } => {
                        // The box the owner's pill has there (see the cavern arm below).
                        let slices = &halls.halls[hall].slices;
                        let near = slices.iter().min_by(|a, b| {
                            a.pos
                                .distance_squared(pos)
                                .total_cmp(&b.pos.distance_squared(pos))
                        });
                        if let Some(sl) = near {
                            let lat = sl.t * (sl.half_width + sl.x_off.abs()) + 1.0 + carve_reach;
                            let down = sl.t * sl.depth + 1.0 + carve_reach;
                            let over = sl.t * sl.height + 1.0 + carve_reach;
                            asks.push((
                                sl.pos - DVec3::new(lat, down, lat),
                                sl.pos + DVec3::new(lat, over, lat),
                                s,
                            ));
                        }
                        return;
                    }
                    _ if sec.kind == SpaceKind::Cavern => sec = Section::TUNNEL,
                    _ => {}
                }
                let t = sec.t;
                // R10 fix (user, 2026-12-17): a timbered stretch is carved bigger, so the sets'
                // caps clear the chase camera; the swell eases in and out over `timber_ramp`.
                let swell = (space.params.timber_radius - params.tunnel_radius).max(0.0)
                    * space.timber_blend(s)
                    + if seg.show == crate::track::Show::Drawn {
                        WIDE_SET_SWELL * space.timber_blend(s)
                    } else {
                        0.0
                    };
                let r0 = radius_at(s) + swell;
                let mut pill = CarveSample {
                    pos,
                    tangent,
                    right,
                    up,
                    roll,
                    radius: r0,
                    // R10 fix: the floor drops under a timbered grade or bank, so the cribs show.
                    floor: params.floor - pit - TIMBER_FLOOR_DROP * carry,
                    half_len,
                    trap,
                    s,
                    seg: seg.id,
                    near: place == crate::halls::HallPlace::Near,
                    live: true,
                    lift,
                    axis: params.axis_height,
                    slot_hw: if pit > 0.0 {
                        params.pit_half_width
                    } else {
                        0.0
                    },
                    x_off: 0.0,
                    open_top: false,
                    flare: 0.0,
                    big: 0.0,
                    // A flight lifts the circle's centre by half the lift and grows its radius
                    // by half: `lift` further up, half a lift further out.
                    ext: DVec3::new(lift * 0.5 + swell, lift + swell, 0.0),
                    ext_r: lift + swell,
                    top: f64::INFINITY,
                    lid_hw: 0.0,
                    lid_hl: 0.0,
                    lid_h: 0.0,
                    bed: carry == 0.0 && pit <= 0.0 && !(sec.kind == SpaceKind::Cavern && t > 0.0),
                };
                match sec.kind {
                    SpaceKind::Cavern if t > 0.0 => {
                        // A dome of radius `half_width` whose crown is `height` over the rails,
                        // over a box slot of the same half-width down to the floor `depth` below.
                        let hw = sec.half_width;
                        let a_c = sec.height - hw;
                        pill.radius = r0 + t * (hw - r0);
                        pill.axis = params.axis_height + t * (a_c - params.axis_height);
                        pill.floor = (params.floor - t * sec.depth).min(pill.floor);
                        pill.slot_hw = pill.slot_hw.max(t * hw);
                        pill.x_off = t * sec.x_off;
                        pill.big = t;
                        let lat = t * (hw + sec.x_off.abs()) + 1.0;
                        pill.ext = DVec3::new(lat, t * sec.height + 1.0, t * sec.depth + 1.0);
                    }
                    SpaceKind::Sky if t > 0.0 => {
                        // A canyon: the tunnel's crown opens into a flaring slot with no ceiling.
                        let hw = sec.half_width;
                        let h = sec.height;
                        pill.open_top = true;
                        pill.slot_hw = pill.slot_hw.max(t * hw);
                        pill.flare = t * space.params.sky_flare;
                        pill.big = t;
                        let lat = t * (hw + space.params.sky_flare * h) + 1.0;
                        pill.ext = DVec3::new(lat, t * h + 1.0, 0.0);
                        // A lid pill (R10 fix): the plateau at the wall height. Its listing box
                        // reaches the rolling plateau surface; its air box reaches past every
                        // chunk the cut lists (a listed chunk overhangs the box by up to a chunk).
                        if last_lid.is_none_or(|l| s - l >= LID_SPACING) {
                            last_lid = Some(s);
                            let chunk = crate::mesh::CHUNK_CELLS as f64 * params.cell_size;
                            let lat_full = hw + space.params.sky_flare * h + 1.0;
                            pill.top = h;
                            pill.lid_hw = lat_full + carve_reach + chunk + 2.0;
                            pill.lid_hl = LID_SPACING * 0.5 + carve_reach + chunk + 2.0;
                            pill.lid_h = params.cavern_noise + 1.5 + carve_reach + chunk + 2.0;
                            pill.ext = DVec3::new(lat, h + params.cavern_noise + 1.5, 0.0);
                        }
                    }
                    _ => {}
                }
                pill.ext_r = pill.ext.length().max(lift);
                if pill.top.is_finite() {
                    let lid = DVec3::new(pill.lid_hw, pill.top + pill.lid_h, pill.lid_hl);
                    pill.ext_r = pill.ext_r.max(lid.length());
                }
                // The test yard's ledges (W1b): the tunnel's pill stays as it is, on its bed, and
                // pills beside it open the hollow the shelf looks out on.
                let side = if space.params.yard {
                    yard_side_pills(&pill, params)
                } else {
                    [None, None]
                };
                self.samples.push(pill);
                self.samples.extend(side.into_iter().flatten());
            };
        // Behind the first sample of the run: a short tunnel that then closes.
        if seg.parent.is_none() {
            let f = &seg.samples[0].frame;
            let s0 = seg.s_start();
            let mut back = step;
            while back <= START_CARVE_BACK {
                push(
                    f.pos - f.tangent * back,
                    f.tangent,
                    f.up,
                    s0 - back,
                    0.0,
                    step * 0.5,
                );
                back += step;
            }
        }
        // Pills every `CARVE_STEP` samples; inside an open span (a section many metres
        // across) every `CARVE_STEP_OPEN`, since a hall does not need half-metre pills.
        let mut i = 0;
        // The step taken to reach the current pill: its straight part reaches back half of
        // that, so no slab between a wide-spaced pill and the close-spaced one after it (the
        // way out of an open span) is left without a pill's straight part, where neither the
        // clearance envelope nor a clear zone would hold.
        let mut step_prev = 0usize;
        while i < n {
            let smp = &seg.samples[i];
            let sec = space.section_at(smp.s);
            // The owner of a hall keeps the layout's blend (the pill layout of R10); another
            // track makes no pills inside a hall, so only the owner's matter here.
            let open = sec.t >= 0.5
                && (sec.kind != SpaceKind::Cavern
                    || matches!(
                        halls.place(seg.id, smp.s, smp.frame.pos, 0.0),
                        crate::halls::HallPlace::Owner { .. }
                    ));
            let step_here = if open { CARVE_STEP_OPEN } else { CARVE_STEP };
            push(
                smp.frame.pos,
                smp.frame.tangent,
                smp.frame.up,
                smp.s,
                gap_pit_depth(seg, smp.s),
                step_here.max(step_prev) as f64 * crate::SAMPLE_SPACING * 0.5,
            );
            if i == n - 1 {
                break;
            }
            step_prev = step_here;
            i = (i + step_here).min(n - 1);
        }
        // The pocket past a dead end, along the end tangent.
        let ext = end_extension(seg);
        if ext > 0.0 {
            let f = &seg.samples[n - 1].frame;
            let s_end = seg.s_end();
            let mut d = step;
            while d <= ext {
                push(
                    f.pos + f.tangent * d,
                    f.tangent,
                    f.up,
                    s_end + d,
                    0.0,
                    step * 0.5,
                );
                d += step;
            }
        }
        if !asks.is_empty() {
            self.asks.insert(seg.id, asks);
        }
        self.add_scree(seg);
        if space.params.yard {
            self.plugs.extend(crate::yard::plugs(seg));
        }
        let end = self.samples.len() as u32;
        let reach = self.reach;
        for i in first..end {
            let smp = &self.samples[i as usize];
            // A pill whose carve extends past `reach` (a lift, a hall, a canyon) is filed
            // under every cell its extent touches, so a query within `reach` of its section
            // still finds it.
            let (b_lo, b_hi) = smp.file_bounds();
            let lo = Self::key(b_lo, self.cell);
            let hi = Self::key(b_hi, self.cell);
            for x in lo.0..=hi.0 {
                for y in lo.1..=hi.1 {
                    for z in lo.2..=hi.2 {
                        self.grid.entry((x, y, z)).or_default().push(i);
                    }
                }
            }
            let (r_lo, r_hi) = smp.bounds(reach);
            self.min = self.min.min(r_lo);
            self.max = self.max.max(r_hi);
        }
        self.by_seg.insert(
            seg.id,
            SegPills {
                first,
                end,
                s_end: seg.s_end(),
            },
        );
    }

    /// The segment's rails now end at `s_end` (a stub cut, R5): its pills past there keep
    /// carving but no longer ask for their chunks.
    pub fn truncate_segment(&mut self, id: SegmentId, s_end: f64) {
        let Some(sp) = self.by_seg.get_mut(&id) else {
            return;
        };
        if s_end >= sp.s_end - 1e-9 {
            return;
        }
        sp.s_end = s_end;
        for i in sp.first..sp.end {
            let smp = &mut self.samples[i as usize];
            if smp.s > s_end + 1e-9 {
                smp.live = false;
            }
        }
    }

    /// The segment left the track graph (discarded at a choice, or dropped behind the cart):
    /// its pills keep carving but no longer ask for their chunks.
    pub fn discard_segment(&mut self, id: SegmentId) {
        let Some(sp) = self.by_seg.get(&id).copied() else {
            return;
        };
        for i in sp.first..sp.end {
            self.samples[i as usize].live = false;
        }
    }

    /// Whether [`Self::forget_before`] would forget anything (cheap, read-only: the streamer
    /// asks before taking the field mutably, which copies it while mesh tasks hold it).
    pub fn has_before(&self, s: f64) -> bool {
        self.by_seg.values().any(|sp| sp.s_end < s)
    }

    /// Forget every segment whose rails end before `s` (tombstoned: out of the grid, never
    /// visited again). Returns the segments forgotten.
    pub fn forget_before(&mut self, s: f64) -> Vec<SegmentId> {
        let gone: Vec<SegmentId> = self
            .by_seg
            .iter()
            .filter(|(_, sp)| sp.s_end < s)
            .map(|(id, _)| *id)
            .collect();
        for id in &gone {
            let sp = self.by_seg.remove(id).unwrap();
            self.asks.remove(id);
            for i in sp.first..sp.end {
                let pos = self.samples[i as usize].pos;
                if let Some(bucket) = self.grid.get_mut(&Self::key(pos, self.cell)) {
                    bucket.retain(|j| *j != i);
                }
                self.samples[i as usize].live = false;
            }
        }
        self.plugs.retain(|p| self.by_seg.contains_key(&p.seg));
        gone
    }

    pub fn has_segment(&self, id: SegmentId) -> bool {
        self.by_seg.contains_key(&id)
    }

    /// Segments in the list.
    pub fn segment_count(&self) -> usize {
        self.by_seg.len()
    }

    /// Pills still in the grid.
    pub fn pill_count(&self) -> usize {
        self.by_seg
            .values()
            .map(|sp| (sp.end - sp.first) as usize)
            .sum()
    }

    /// The pills of a segment (live or not), if it is in the list.
    /// The hall volumes around a segment's pill-less stretches (inside another track's hall):
    /// world boxes with the arc length each is for.
    pub fn segment_asks(&self, id: SegmentId) -> &[(DVec3, DVec3, f64)] {
        self.asks.get(&id).map_or(&[], |v| v.as_slice())
    }

    pub fn segment_pills(&self, id: SegmentId) -> Option<&[CarveSample]> {
        self.by_seg
            .get(&id)
            .map(|sp| &self.samples[sp.first as usize..sp.end as usize])
    }

    /// Close a cut stub with a rock plug past its last rail (idempotent per segment). Returns
    /// the plug, or `None` if the segment is unknown or already plugged.
    pub fn add_plug(&mut self, seg: &Segment) -> Option<Plug> {
        if !self.by_seg.contains_key(&seg.id) || self.plugs.iter().any(|p| p.seg == seg.id) {
            return None;
        }
        let f = &seg.samples[seg.samples.len() - 1].frame;
        // A stub ending in a hall (forks are allowed there, R10 item 16) ends on its trestle in
        // the hall's air: no tunnel to close.
        if self.halls.place(seg.id, seg.s_end(), f.pos, 0.0).t() >= 0.5 {
            return None;
        }
        let (right, up) = level_basis(f.tangent);
        let pr = &self.params;
        let swell = (self.space.params.timber_radius - pr.tunnel_radius).max(0.0)
            * self.space.timber_blend(seg.s_end());
        let section = pr.tunnel_radius + swell + pr.radius_wobble + pr.wall_noise;
        let plug = Plug {
            pos: f.pos + f.tangent * (PLUG_GAP + PLUG_THICKNESS * 0.5),
            tangent: f.tangent,
            right,
            up,
            half_len: PLUG_THICKNESS * 0.5,
            // Narrower than the clearance leaves room for: a sibling tunnel 8 m away has its
            // wall 4.75 m out.
            half_width: section + 0.2,
            y_lo: pr.floor - 1.5,
            y_hi: pr.axis_height + section + 0.2,
            scree: None,
            seg: seg.id,
            round: false,
            rough: 0.0,
        };
        self.plugs.push(plug);
        Some(plug)
    }

    /// Close a Trap's dead end with its rock slope ([`scree_start`]); nothing for any other
    /// segment, or where the end lies in a hall's air.
    fn add_scree(&mut self, seg: &Segment) {
        let Some(start) = scree_start(seg) else {
            return;
        };
        if self.plugs.iter().any(|p| p.seg == seg.id) {
            return;
        }
        let mut f = seg.eval(start);
        f.pos += f.tangent * (start - seg.s_end()).max(0.0);
        if self.halls.place(seg.id, start, f.pos, 0.0).t() >= 0.5 {
            return;
        }
        let (right, up) = level_basis(f.tangent);
        let pr = &self.params;
        let swell = (self.space.params.timber_radius - pr.tunnel_radius).max(0.0)
            * self.space.timber_blend(start);
        let section = pr.tunnel_radius + swell + pr.radius_wobble + pr.wall_noise;
        // From the start to past where the last pill's round end closes.
        let len = (seg.s_end() - start).max(0.0) + end_extension(seg) + section + 1.0;
        self.plugs.push(Plug {
            pos: f.pos + f.tangent * (len * 0.5),
            tangent: f.tangent,
            right,
            up,
            half_len: len * 0.5,
            half_width: section + 0.2,
            y_lo: pr.floor - 1.5,
            y_hi: pr.axis_height + section + 0.2,
            scree: Some(pr.floor),
            seg: seg.id,
            round: false,
            rough: 0.0,
        });
    }

    fn key(p: DVec3, cell: f64) -> (i32, i32, i32) {
        (
            (p.x / cell).floor() as i32,
            (p.y / cell).floor() as i32,
            (p.z / cell).floor() as i32,
        )
    }

    pub fn is_empty(&self) -> bool {
        self.by_seg.is_empty()
    }

    /// Indices of every pill that can affect a point inside `[min, max]`.
    pub fn candidates(&self, min: DVec3, max: DVec3) -> Vec<u32> {
        let lo = Self::key(min - DVec3::splat(self.reach), self.cell);
        let hi = Self::key(max + DVec3::splat(self.reach), self.cell);
        let mut out = Vec::new();
        for x in lo.0..=hi.0 {
            for y in lo.1..=hi.1 {
                for z in lo.2..=hi.2 {
                    if let Some(v) = self.grid.get(&(x, y, z)) {
                        out.extend_from_slice(v);
                    }
                }
            }
        }
        // A pill filed under several cells (a lift, a hall) is listed once (R10: a cavern
        // chunk gathered each of its pills 200 times over).
        out.sort_unstable();
        out.dedup();
        out
    }

    /// The carve with only the pills [`Self::candidates`] finds between two corners, in their
    /// order; all the halls and plugs. It answers for that box as the whole does.
    fn part(&self, min: DVec3, max: DVec3) -> TrackCarve {
        let ids = self.candidates(min, max);
        let lo = Self::key(min - DVec3::splat(self.reach), self.cell);
        let hi = Self::key(max + DVec3::splat(self.reach), self.cell);
        let mut grid = HashMap::new();
        for x in lo.0..=hi.0 {
            for y in lo.1..=hi.1 {
                for z in lo.2..=hi.2 {
                    if let Some(v) = self.grid.get(&(x, y, z)) {
                        let own = |i: &u32| ids.binary_search(i).expect("a candidate") as u32;
                        grid.insert((x, y, z), v.iter().map(own).collect());
                    }
                }
            }
        }
        TrackCarve {
            samples: ids.iter().map(|&i| self.samples[i as usize]).collect(),
            grid,
            cell: self.cell,
            reach: self.reach,
            min: self.min,
            max: self.max,
            by_seg: HashMap::new(),
            asks: HashMap::new(),
            plugs: self.plugs.clone(),
            seed: self.seed,
            params: self.params,
            space: self.space,
            halls: self.halls.clone(),
        }
    }
}

/// Local coordinates of a point relative to its nearest pill.
#[derive(Clone, Copy, Debug)]
pub struct Local {
    /// Lateral (+ right) and height above the rail plane, in the pill's level frame.
    pub x: f64,
    pub y: f64,
    /// How far the point lies beyond the pill's straight part along the track (zero inside a
    /// tunnel, positive only past a chain's end, where the hemisphere closes it).
    pub z_pen: f64,
    /// The bank the clearance envelope leans with at the pill (`CarveSample::leaning`).
    pub roll: (f64, f64),
    pub floor: f64,
    pub trap: bool,
    pub s: f64,
    /// The open-span blend of the nearest pill (R10): scales the low-frequency roughness.
    pub big: f64,
    /// The nearest pill carries a ballast bed.
    pub bed: bool,
    /// The point lies in the clear zone of any bedded pill or hall pill within reach (not only the nearest,
    /// so the answer never depends on which of two coincident pills at a piece joint is met
    /// first).
    pub bed_zone: bool,
    /// The least lateral distance from the centre line of any bedded pill within reach, for
    /// points near the floor (within `GRAVEL_BELOW` under and `GRAVEL_ABOVE` over the rails),
    /// metres; infinite where none. Drives the gravel shading.
    pub bed_near: f64,
    /// The point lies in the clearance envelope of a live pill other than the nearest one (R10
    /// item 16: where a track leaves a hall, or runs through another track's world hall, the
    /// hall's pills are nearer than the rails' own and their frame is not the rails'). A
    /// stub's plug still wins.
    pub in_envelope: bool,
    /// The nearest pill is live (track the cart can still reach). A cut stub's pills past its
    /// last rail are not: its plug closes their envelope too.
    pub live: bool,
}

/// The density field of one run: the carve list plus the seed and knobs. Cloned cheaply
/// enough (R9: the app keeps it in an `Arc` and copies on write while mesh tasks hold the
/// previous version).
#[derive(Clone)]
pub struct DensityField {
    pub params: DensityParams,
    pub seed: u64,
    pub carve: TrackCarve,
    /// Grid space → world space (the grid's rotation).
    rot: DQuat,
}

impl DensityField {
    pub fn new(track: &Track, seed: u64, params: DensityParams) -> Self {
        Self::new_with_space(track, seed, params, SpaceParams::default())
    }

    /// [`Self::new`] with the open-span layout the planner used (R10).
    pub fn new_with_space(
        track: &Track,
        seed: u64,
        params: DensityParams,
        space: SpaceParams,
    ) -> Self {
        let mut field = Self::with_space(seed, params, space);
        for seg in track.segments() {
            field.carve.add_segment(seg);
        }
        field
    }

    /// A field with no carve yet (R9: segments are added as the planner produces them).
    pub fn empty(seed: u64, params: DensityParams) -> Self {
        Self::with_space(seed, params, SpaceParams::default())
    }

    /// [`Self::empty`] with the open-span layout the planner used (R10).
    pub fn with_space(seed: u64, params: DensityParams, space: SpaceParams) -> Self {
        let seeded = params.grid_yaw_seeded_deg * unit_signed(mix64(seed ^ 0x9A4D_7A77));
        let rot = DQuat::from_rotation_y((params.grid_yaw_deg + seeded).to_radians())
            * DQuat::from_rotation_x(params.grid_pitch_deg.to_radians());
        Self {
            carve: TrackCarve::new(seed, &params, space),
            params,
            seed,
            rot,
        }
    }

    /// Add a segment's carve. Returns the chunks it touches, with the arc-length range of the
    /// pills touching each (for the app's streaming bookkeeping).
    pub fn add_segment(&mut self, seg: &Segment) -> Vec<(ChunkCoord, f64, f64)> {
        self.carve.add_segment(seg);
        self.chunks_of_segment(seg.id)
    }

    /// The chunks a segment's pills can affect, each with the `s` range of those pills.
    pub fn chunks_of_segment(&self, id: SegmentId) -> Vec<(ChunkCoord, f64, f64)> {
        let cell = self.params.cell_size;
        let reach = self.carve.reach;
        let mut range: HashMap<ChunkCoord, (f64, f64)> = HashMap::new();
        let mut ask = |(lo, hi): (DVec3, DVec3), s: f64| {
            for c in crate::mesh::chunks_touching(lo, hi, cell) {
                let e = range.entry(c).or_insert((f64::INFINITY, f64::NEG_INFINITY));
                e.0 = e.0.min(s);
                e.1 = e.1.max(s);
            }
        };
        for smp in self.carve.segment_pills(id).unwrap_or(&[]) {
            ask(self.grid_box(smp, reach), smp.s);
        }
        // Inside another track's hall the segment has no pills: the hall around it.
        for (lo, hi, s) in self.carve.segment_asks(id) {
            ask(self.grid_of_box(*lo, *hi), *s);
        }
        let mut out: Vec<(ChunkCoord, f64, f64)> =
            range.into_iter().map(|(c, (a, b))| (c, a, b)).collect();
        out.sort_by_key(|a| a.0);
        out
    }

    /// Close a cut stub with its rock plug (§6.1). Returns the chunks the plug touches (they
    /// need remeshing), empty if the segment is unknown or already plugged.
    pub fn add_plug(&mut self, seg: &Segment) -> Vec<ChunkCoord> {
        let Some(plug) = self.carve.add_plug(seg) else {
            return Vec::new();
        };
        let cell = self.params.cell_size;
        let (mut lo, mut hi) = (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY));
        for c in plug.corners() {
            let g = self.to_grid(c);
            lo = lo.min(g);
            hi = hi.max(g);
        }
        let mut out: Vec<ChunkCoord> = crate::mesh::chunks_touching(lo, hi, cell).collect();
        out.sort();
        out
    }

    /// The grid-space box a pill can carve (its world box, `reach` included, rotated into
    /// the grid and re-boxed).
    fn grid_box(&self, smp: &CarveSample, reach: f64) -> (DVec3, DVec3) {
        let (lo, hi) = smp.bounds(reach);
        self.grid_of_box(lo, hi)
    }

    /// The grid-space box around a world-space box.
    fn grid_of_box(&self, lo: DVec3, hi: DVec3) -> (DVec3, DVec3) {
        let (mut g_lo, mut g_hi) = (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY));
        for k in 0..8 {
            let c = DVec3::new(
                if k & 1 != 0 { hi.x } else { lo.x },
                if k & 2 != 0 { hi.y } else { lo.y },
                if k & 4 != 0 { hi.z } else { lo.z },
            );
            let g = self.to_grid(c);
            g_lo = g_lo.min(g);
            g_hi = g_hi.max(g);
        }
        (g_lo, g_hi)
    }

    /// The grid's rotation (grid space → world space). Chunk meshes are in grid space,
    /// relative to their grid-space origin.
    pub fn grid_rotation(&self) -> DQuat {
        self.rot
    }

    pub fn to_world(&self, grid: DVec3) -> DVec3 {
        self.rot * grid
    }

    pub fn to_grid(&self, world: DVec3) -> DVec3 {
        self.rot.inverse() * world
    }

    /// Density at `p` (positive = solid), searching the whole carve.
    pub fn density(&self, p: DVec3) -> f64 {
        let idx = self.carve.candidates(p, p);
        self.density_among(&idx, p)
    }

    /// The density without the per-point dither: the carve, the roughness and the plugs. The
    /// dither is white noise at the centimetre scale (it breaks the lattice's repeating
    /// facets), so a point query that must vary smoothly with its argument, like the camera's
    /// wall clamp, reads this one; the mesher reads [`Self::density`].
    pub fn density_smooth(&self, p: DVec3) -> f64 {
        let idx = self.carve.candidates(p, p);
        self.density_among_opts(&idx, p, false)
    }

    /// One pill's signed distance at the offset `rel` from its rail point (positive outside
    /// the tunnel section), with the local lateral, height and overshoot coordinates.
    #[inline]
    fn pill_sd(&self, n: &CarveSample, rel: DVec3) -> (f64, f64, f64, f64) {
        let z = rel.dot(n.tangent);
        let x_raw = rel.dot(n.right);
        let x = x_raw - n.x_off;
        let y = rel.dot(n.up);
        let z_pen = (z.abs() - n.half_len).max(0.0);
        // The section: a circle about the axis, plus a slot (the pit trench under a full
        // gap; a hall's walls, R10) from the floor up to the axis. Over a flight the circle's
        // centre rises by half the lift and its radius grows by half, so the ceiling follows
        // the flight and the floor stays put. Every term is a distance lower bound, which
        // the block classifier relies on.
        let dy = y - n.axis - n.lift * 0.5;
        let mut shape = (x * x + dy * dy + z_pen * z_pen).sqrt() - (n.radius + n.lift * 0.5);
        if n.slot_hw > 0.0 {
            let slot = if n.open_top {
                // A canyon: no ceiling, walls flaring out with height (the slope makes the
                // lateral term steeper than a distance, so it is scaled back down).
                (x.abs() - (n.slot_hw + n.flare * y.max(0.0))) / (1.0 + n.flare * n.flare).sqrt()
            } else {
                (x.abs() - n.slot_hw).max(dy)
            };
            let slot = (slot.max(0.0).powi(2) + z_pen * z_pen).sqrt() + slot.min(0.0);
            shape = shape.min(slot);
        }
        if n.top.is_finite() {
            // The plateau over a sky cut (R10 fix): air above the rim across the lid box. A
            // Chebyshev bound: exact inside, under the distance outside.
            let lid = (n.top - y)
                .max(y - n.top - n.lid_h)
                .max(x.abs() - n.lid_hw)
                .max(z.abs() - n.lid_hl);
            shape = shape.min(lid);
        }
        (shape.max(n.floor - y), x_raw, y, z_pen)
    }

    /// How far outside the clearance envelope of a pill a point lies (negative inside), from
    /// its coordinates in the pill's level frame: the level box, and on a banked piece the same
    /// box leaning with the rails ([`BANK_CLEAR_FROM_DEG`]), deeper by the timber under the
    /// ties and wider all round by half a cell of the rock's grid, since the rock is drawn at
    /// the middle between a grid point in rock and one in air and so stands up to half a cell
    /// into what the field keeps clear.
    fn envelope_sd(&self, x: f64, y: f64, z_pen: f64, (cos, sin): (f64, f64)) -> f64 {
        let level =
            (x.abs() - ENVELOPE_HALF_WIDTH).max((-ENVELOPE_BELOW - y).max(y - ENVELOPE_ABOVE));
        let bank = sin.abs().atan2(cos).to_degrees();
        if bank <= BANK_CLEAR_FROM_DEG {
            return level.max(z_pen);
        }
        let k =
            smoothstep((bank - BANK_CLEAR_FROM_DEG) / (BANK_CLEAR_FULL_DEG - BANK_CLEAR_FROM_DEG));
        let grow = k * (self.params.cell_size * 0.5 + 0.05);
        let below = ENVELOPE_BELOW + k * (BANK_CLEAR_BELOW - ENVELOPE_BELOW) + grow;
        // (The point in the rails' own frame.)
        let (xb, yb) = (x * cos - y * sin, y * cos + x * sin);
        let banked =
            (xb.abs() - ENVELOPE_HALF_WIDTH - grow).max((-below - yb).max(yb - ENVELOPE_ABOVE));
        level.min(banked).max(z_pen)
    }

    /// The carve's signed distance at `p` (positive outside the tunnels = solid, before any
    /// roughness) and the local coordinates relative to the nearest pill, over the given pills.
    pub fn carve_sd(&self, idx: &[u32], p: DVec3) -> (f64, Option<Local>) {
        let reach = self.carve.reach;
        let mut best = reach;
        let mut local: Option<Local> = None;
        let mut zone = false;
        let mut near = f64::INFINITY;
        // Whether some live pill's envelope holds the point (the nearest pill's own is tested
        // with its frame below).
        let mut env_any: Option<u32> = None;
        let mut env_two = false;
        let mut best_pill = None;
        // The deepest hall carve and the deepest carve of a tunnel beside a hall ([`MELT`]).
        let mut best_hall = f64::INFINITY;
        let mut best_near = f64::INFINITY;
        for &i in idx {
            let n = &self.carve.samples[i as usize];
            let rel = p - n.pos;
            let r = reach + n.ext_r;
            if rel.length_squared() > r * r {
                continue;
            }
            let (sd, x, y, z_pen) = self.pill_sd(n, rel);
            if n.near {
                best_near = best_near.min(sd);
            } else if n.big > 0.0 && !n.open_top {
                best_hall = best_hall.min(sd);
            }
            zone |= n.bed && in_bed_zone(x, y, z_pen);
            // The same 0.1 m allowance as the nearest pill's envelope test.
            let in_env = self.envelope_sd(x, y, z_pen, n.leaning()) < 0.1;
            if in_env && n.live {
                if env_any.is_some() {
                    env_two = true;
                } else {
                    env_any = Some(i);
                }
            }
            // A hall pill: the zone follows the rails (`x` is measured from them, not from the
            // hall's wandering centre line).
            zone |= n.big > 0.0 && in_hall_zone(n.big, n.open_top, x, y, z_pen);
            if n.bed && z_pen <= 0.0 && y > -GRAVEL_BELOW && y < GRAVEL_ABOVE {
                near = near.min(x.abs());
            }
            if sd < best {
                best = sd;
                best_pill = Some(i);
                local = Some(Local {
                    x,
                    y,
                    z_pen,
                    roll: n.leaning(),
                    floor: n.floor,
                    trap: n.trap,
                    s: n.s,
                    big: n.big,
                    bed: n.bed,
                    bed_zone: false,
                    bed_near: f64::INFINITY,
                    in_envelope: false,
                    live: n.live,
                });
            }
        }
        if let Some(l) = local.as_mut() {
            l.bed_zone = zone;
            l.bed_near = near;
            l.in_envelope = env_two || (env_any.is_some() && env_any != best_pill);
        }
        if best_near - best_hall < MELT && best_hall - best_near < MELT {
            best = best.min(smooth_min(best_hall, best_near, MELT));
        }
        (best, local)
    }

    /// Density at `p` over the given pills (a chunk's candidates), roughness and dither included.
    pub fn density_among(&self, idx: &[u32], p: DVec3) -> f64 {
        self.density_among_opts(idx, p, true)
    }

    /// [`Self::density_among`], with or without the dither.
    pub fn density_among_opts(&self, idx: &[u32], p: DVec3, with_dither: bool) -> f64 {
        let (sd, local) = self.carve_sd(idx, p);
        let Some(l) = local else {
            return sd;
        };
        // The clearance envelope is air, whatever the knobs say.
        // (Past a chain's end the envelope ends too, else the clamp would punch a box-shaped
        // hole through the closing wall.)
        let env = self.envelope_sd(l.x, l.y, l.z_pen, l.roll);
        if env < 0.1 {
            // A cut stub's carve runs on past its last rail (discarding never un-carves): its
            // plug must close the envelope there as well, or the wall has a cart-sized hole.
            if l.live {
                return sd.min(-0.05);
            }
            return self.plugged(idx, p, sd.min(-0.05));
        }
        // Air too: the envelope of any other live pill (item 16), the ballast's clear zone (no
        // dirt beside or under the gravel, user 2026-12-17) and the hall's (no rock rising into
        // or beside the track, item 17); a stub's plug still closes its tunnel.
        if l.in_envelope || l.bed_zone {
            return self.plugged(idx, p, sd.min(-0.05));
        }
        let w_env = smoothstep((env - 0.1) / self.params.envelope_margin.max(1e-3));
        // Walls and ceiling are rough; the floor nearly flat.
        let t_floor = (l.y - l.floor).clamp(0.0, 1.0);
        let amp =
            self.params.floor_noise + (self.params.wall_noise - self.params.floor_noise) * t_floor;
        let n = fbm(
            self.seed,
            p,
            self.params.noise_scale,
            self.params.noise_octaves,
            self.params.noise_gain,
        );
        let d = if with_dither && self.params.dither > 0.0 {
            let q = |v: f64| (v * 100.0).round() as i64 as u64;
            self.params.dither
                * unit_signed(mix64(
                    self.seed
                        ^ 0xD17E
                        ^ q(p.x).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                        ^ q(p.y).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
                        ^ q(p.z).wrapping_mul(0x1656_67B1_9E37_79F9),
                ))
        } else {
            0.0
        };
        // The dither follows the roughness profile, so the floor stays nearly clean.
        let d_weight = amp / self.params.wall_noise.max(1e-6);
        let mut out = sd + amp * w_env * n + w_env * d_weight * d;
        // R10: inside a hall or a canyon a second, slow roughness, fading toward the floor
        // like the first so the trestle posts find a floor.
        if l.big > 0.0 && self.params.cavern_noise > 0.0 {
            let big = fbm(
                self.seed ^ 0xCA7E,
                p,
                self.params.cavern_noise_scale,
                2,
                0.5,
            );
            out += w_env * t_floor * l.big * self.params.cavern_noise * big;
        }
        // A stub's plug is rock whatever the carve says (§6.1), but never inside the live
        // envelope (checked above: an envelope point returned already).
        self.plugged(idx, p, out)
    }

    /// The density `out` at `p` with the stubs' plugs: a plug is rock whatever its own
    /// tunnel's carve says (§6.1), but not where other track the cart can still reach has
    /// carved air (user, 2026-12-18: "weird blocky things in the sky in multiple directions",
    /// seed 17816902216333056244 at 1,988 m: a canyon's open sky crossed an old stub's end
    /// 56 m over the rails and left its plug hanging there, a box of 165 m3).
    fn plugged(&self, idx: &[u32], p: DVec3, mut out: f64) -> f64 {
        for plug in &self.carve.plugs {
            let mut ps = plug.sd(p);
            if plug.rough > 0.0 && ps > out - plug.rough {
                ps += plug.rough * fbm(self.seed ^ 0x9106, p, 4.0, 2, 0.5);
            }
            if ps <= out {
                continue;
            }
            let reach = self.carve.reach;
            let mut others = f64::INFINITY;
            for &i in idx {
                let n = &self.carve.samples[i as usize];
                if !n.live || n.seg == plug.seg {
                    continue;
                }
                let rel = p - n.pos;
                let r = reach + n.ext_r;
                if rel.length_squared() <= r * r {
                    others = others.min(self.pill_sd(n, rel).0);
                }
            }
            out = out.max(ps.min(others));
        }
        out
    }

    /// The roughness, dither and plug cannot move the surface more than this from the carve's
    /// own signed distance (the margin the block classifier needs).
    fn surface_slack(&self) -> f64 {
        self.params.wall_noise.max(self.params.floor_noise) + self.params.dither + 0.05
    }

    /// Classify a sphere (SPEC R9 hierarchical sampling): solid or air throughout, or mixed.
    /// Sound for the function [`Self::density_among`] computes, not only for the geometry:
    /// every pill within `reach + half_diag` of the centre is considered (any pill farther
    /// away is beyond `reach` of every point in the sphere and ignored there too), the pill
    /// distances are 1-Lipschitz lower bounds, and the margin covers the roughness. The air
    /// test also allows for the pill spacing (the pill nearest the centre may be out of reach
    /// of a sphere point that a neighbouring pill still carves).
    pub fn classify_among(&self, idx: &[u32], centre: DVec3, half_diag: f64) -> BlockClass {
        let reach = self.carve.reach;
        let mut best = reach;
        let mut big: f64 = 0.0;
        // A block that may reach into a clear zone is never all rock (the zones carve air
        // where the pill's distance says rock).
        let mut zone = false;
        // A hall and a tunnel beside it in reach: their carves may melt together ([`MELT`]),
        // up to a quarter of the width under the nearer one's distance.
        let (mut hall, mut near) = (false, false);
        for &i in idx {
            let n = &self.carve.samples[i as usize];
            let rel = centre - n.pos;
            let r = reach + half_diag + n.ext_r;
            if rel.length_squared() > r * r {
                continue;
            }
            let (sd, x, y, z_pen) = self.pill_sd(n, rel);
            if sd < best {
                best = sd;
            }
            near |= n.near;
            hall |= n.big > 0.0 && !n.open_top && !n.near;
            big = big.max(n.big);
            let h = half_diag;
            zone |= n.bed
                && z_pen < h + ZONE_Z_SLACK
                && x.abs() < BED_CLEAR_HALF_WIDTH + h
                && y > BED_CLEAR_TOP - h
                && y < BED_CLEAR_CEIL + h;
            let (hw, below, above) = hall_zone(n.big, n.open_top);
            zone |= n.big > 0.0
                && z_pen < h + ZONE_Z_SLACK
                && x.abs() < hw + h
                && y > -below - h
                && y < above + h;
        }
        for plug in &self.carve.plugs {
            if centre.distance(plug.pos) < plug.bound_radius() + half_diag + self.surface_slack() {
                return BlockClass::Mixed;
            }
        }
        let margin = self.surface_slack() + big * self.params.cavern_noise;
        let melt = if hall && near { MELT * 0.25 } else { 0.0 };
        if best - half_diag > margin + melt && !zone {
            BlockClass::Solid
        } else if best + half_diag < -margin - CARVE_STEP as f64 * crate::SAMPLE_SPACING {
            BlockClass::Air
        } else {
            BlockClass::Mixed
        }
    }

    /// Where the segment from `a` to `b` (world) crosses the floor plane of a bedded pill's
    /// clear zone (`BED_CLEAR_TOP`), as a fraction from `a`: for an edge lying within
    /// `BED_PLANE_HALF_WIDTH` of the centre line inside the pill's straight part, one end over
    /// the plane and one under it. Of a track's several such pills the one whose straight part
    /// holds the edge's midpoint most centrally decides (coincident pills at a joint share a
    /// frame); of several tracks, at a switch or a crossing, the one that leaves the least rock:
    /// the higher track's floor stood in the lower one's ties.
    /// The straight part counts as far as the zone's own does ([`ZONE_Z_SLACK`]): in the wedge
    /// between two pills on the outside of a bend the zone was dug and its floor not cut, and
    /// the rock drawn halfway up a cell there came through the ties (2026-12-26).
    /// Makes the dirt beside the gravel an exact plane instead of the lattice's stair steps.
    pub fn bed_plane_cut(&self, idx: &[u32], a: DVec3, b: DVec3) -> Option<f64> {
        let mid = (a + b) * 0.5;
        // (A track's best: which, how central, the cut, how much of the edge is air.)
        let mut best: [Option<(SegmentId, f64, f64, f64)>; 4] = [None; 4];
        for &i in idx {
            let n = &self.carve.samples[i as usize];
            if !n.bed {
                continue;
            }
            let rel = mid - n.pos;
            let z = rel.dot(n.tangent).abs();
            if z >= n.half_len + ZONE_Z_SLACK {
                continue;
            }
            let ra = a - n.pos;
            let rb = b - n.pos;
            let (xa, xb) = (ra.dot(n.right), rb.dot(n.right));
            if xa.abs() >= BED_PLANE_HALF_WIDTH || xb.abs() >= BED_PLANE_HALF_WIDTH {
                continue;
            }
            let (ya, yb) = (ra.dot(n.up), rb.dot(n.up));
            if (ya > BED_CLEAR_TOP) == (yb > BED_CLEAR_TOP) || (ya - yb).abs() < 1e-9 {
                continue;
            }
            let t = ((BED_CLEAR_TOP - ya) / (yb - ya)).clamp(0.0, 1.0);
            let air = if ya > BED_CLEAR_TOP { t } else { 1.0 - t };
            let own = best.iter_mut().find(|b| b.is_none_or(|b| b.0 == n.seg));
            if let Some(own) = own.filter(|b| b.is_none_or(|b| z < b.1)) {
                *own = Some((n.seg, z, t, air));
            }
        }
        let least = best
            .into_iter()
            .flatten()
            .max_by(|a, b| a.3.total_cmp(&b.3));
        least.map(|b| b.2)
    }

    /// The segments whose carve holds `p` (air there before any roughness), deepest first:
    /// the segment, how deep `p` lies in its carve (negative, metres) and whether that carve
    /// is a hall's. For the replay probe ("which track's carve opened the air here?").
    pub fn carvers_at(&self, p: DVec3) -> Vec<(SegmentId, f64, bool)> {
        let reach = self.carve.reach;
        let mut out: Vec<(SegmentId, f64, bool)> = Vec::new();
        for i in self.carve.candidates(p, p) {
            let n = &self.carve.samples[i as usize];
            let rel = p - n.pos;
            let r = reach + n.ext_r;
            if rel.length_squared() > r * r {
                continue;
            }
            let sd = self.pill_sd(n, rel).0;
            if sd >= 0.0 {
                continue;
            }
            match out.iter_mut().find(|c| c.0 == n.seg) {
                Some(c) if sd < c.1 => *c = (n.seg, sd, n.big > 0.0),
                Some(_) => {}
                None => out.push((n.seg, sd, n.big > 0.0)),
            }
        }
        out.sort_by(|a, b| a.1.total_cmp(&b.1));
        out
    }

    /// The nearest pill's local coordinates at `p`, if within reach.
    pub fn local_at(&self, p: DVec3) -> Option<Local> {
        let idx = self.carve.candidates(p, p);
        self.carve_sd(&idx, p).1
    }

    /// Whether `p` is rock as the mesh shows it: in the lattice style the drawn surface
    /// ([`Self::drawn_solid`], as in [`Self::wall_hit`]), else the density at the point.
    pub fn solid_at(&self, p: DVec3) -> bool {
        if self.params.mesh_style != MeshStyle::Lattice {
            return self.density(p) > 0.0;
        }
        let cell = self.params.cell_size;
        self.drawn_solid(p, &mut |v| {
            let g = DVec3::new(v[0] as f64, v[1] as f64, v[2] as f64) * cell;
            self.density(self.to_world(g)) > 0.0
        })
    }

    /// Whether `p` lies in the rock as the lattice style draws it, given which grid vertices
    /// are rock (`solid`, by grid index). The mesher cuts each cell into six tetrahedra that
    /// share the cell's diagonal ([`crate::mesh`], the Kuhn split) and puts the surface through
    /// the middle of every edge between a vertex in rock and one in air: within a tetrahedron
    /// that is where the straight blend of its four vertices (+1 rock, -1 air) is zero. The
    /// nearest vertex alone, which this used to ask, is right along the grid's axes and up to
    /// a third of a metre out on a wall that runs askew to them: lamps hung on that wall sat
    /// sunk in the drawn rock or off it, and posts stood short of the drawn floor (fault hunt,
    /// 2026-12-24). Under gravel the mesher cuts the floor to a plane instead
    /// ([`Self::bed_plane_cut`]); that is not followed here.
    fn drawn_solid(&self, p: DVec3, solid: &mut dyn FnMut([i64; 3]) -> bool) -> bool {
        lattice_solid(self.to_grid(p) / self.params.cell_size, solid)
    }

    /// March a ray from `from` along `dir` until it enters rock, up to `max_dist`; the surface
    /// point, refined by bisection. For hanging lamps and props on the real wall.
    pub fn wall_hit(&self, from: DVec3, dir: DVec3, max_dist: f64) -> Option<DVec3> {
        let dir = dir.normalize_or_zero();
        if dir == DVec3::ZERO {
            return None;
        }
        let to = from + dir * max_dist;
        let cell = self.params.cell_size;
        let lattice = self.params.mesh_style == MeshStyle::Lattice;
        // (The lattice asks the grid vertices round the ray, up to a cell from it.)
        let pad = DVec3::splat(if lattice { cell } else { 0.0 });
        let idx = self
            .carve
            .candidates(from.min(to) - pad, from.max(to) + pad);
        // In the lattice style the surface is the drawn one ([`Self::drawn_solid`]), which
        // asks the grid vertices round the point and not the point. The march's 0.1 m steps
        // and the bisection land in the same cell many times over (a cell is 0.8 m): the last
        // vertices' answers are kept.
        const KEPT: usize = 16;
        let seen: std::cell::RefCell<Vec<([i64; 3], bool)>> = Default::default();
        let solid = |p: DVec3| {
            if !lattice {
                return self.density_among(&idx, p) > 0.0;
            }
            self.drawn_solid(p, &mut |key| {
                let mut seen = seen.borrow_mut();
                if let Some((_, hit)) = seen.iter().find(|(k, _)| *k == key) {
                    return *hit;
                }
                let g = DVec3::new(key[0] as f64, key[1] as f64, key[2] as f64) * cell;
                let hit = self.density_among(&idx, self.to_world(g)) > 0.0;
                if seen.len() == KEPT {
                    seen.remove(0);
                }
                seen.push((key, hit));
                hit
            })
        };
        // Starting inside rock (or outside the carve, past the planned region): no surface.
        if solid(from) {
            return None;
        }
        let step = 0.1;
        let mut t0 = 0.0;
        let mut t = step;
        while t <= max_dist {
            if solid(from + dir * t) {
                let (mut a, mut b) = (t0, t);
                for _ in 0..8 {
                    let m = (a + b) * 0.5;
                    if solid(from + dir * m) {
                        b = m;
                    } else {
                        a = m;
                    }
                }
                return Some(from + dir * ((a + b) * 0.5));
            }
            t0 = t;
            t += step;
        }
        None
    }

    /// A chunk-local view of the field: the pills that can affect the chunk (and the shading
    /// probes around it), so a chunk's 33³ samples never search the grid.
    pub fn chunk_field(&self, coord: ChunkCoord) -> ChunkField<'_> {
        let cell = self.params.cell_size;
        let origin = coord.origin(cell);
        let size = CHUNK_CELLS as f64 * cell;
        let pad = DVec3::splat(self.params.ao_reach + 1.0);
        let (mut lo, mut hi) = (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY));
        for k in 0..8 {
            let c = self.to_world(
                origin
                    + DVec3::new(
                        if k & 1 != 0 { size } else { 0.0 },
                        if k & 2 != 0 { size } else { 0.0 },
                        if k & 4 != 0 { size } else { 0.0 },
                    ),
            );
            lo = lo.min(c);
            hi = hi.max(c);
        }
        let idx = self.carve.candidates(lo - pad, hi + pad);
        ChunkField { field: self, idx }
    }

    /// The same for a box of the world between two corners.
    pub fn field_between(&self, lo: DVec3, hi: DVec3) -> ChunkField<'_> {
        let (lo, hi) = self.padded(lo, hi);
        let idx = self.carve.candidates(lo, hi);
        ChunkField { field: self, idx }
    }

    fn padded(&self, lo: DVec3, hi: DVec3) -> (DVec3, DVec3) {
        let pad = DVec3::splat(self.params.ao_reach + self.params.cell_size * 2.0 + 1.0);
        (lo.min(hi) - pad, lo.max(hi) + pad)
    }

    /// A field that knows only the rock between two corners, and answers there as this one
    /// does ([`Self::field_between`] the same corners): to take to another thread. A thread
    /// that held the whole would make the game copy it (8 ms) when the track grows meanwhile.
    pub fn part(&self, lo: DVec3, hi: DVec3) -> DensityField {
        let (lo, hi) = self.padded(lo, hi);
        DensityField {
            params: self.params,
            seed: self.seed,
            carve: self.carve.part(lo, hi),
            rot: self.rot,
        }
    }

    /// The chunks the carve touches, nearest to the start of the run first, minus those a
    /// continuation of an open leaf could still carve (every chunk with a corner less than
    /// `reach` behind a leaf end's plane; see `notes/rounds/R8.md`).
    pub fn chunks(&self, leaf_ends: &[LeafEnd]) -> Vec<ChunkCoord> {
        let cell = self.params.cell_size;
        let reach = self.carve.reach;
        let mut first_s: HashMap<ChunkCoord, f64> = HashMap::new();
        for smp in &self.carve.samples {
            let (lo, hi) = self.grid_box(smp, reach);
            for c in crate::mesh::chunks_touching(lo, hi, cell) {
                let e = first_s.entry(c).or_insert(f64::INFINITY);
                *e = e.min(smp.s);
            }
        }
        let mut out: Vec<(f64, ChunkCoord)> = first_s
            .into_iter()
            .filter(|(c, _)| self.chunk_is_settled(*c, leaf_ends))
            .map(|(c, s)| (s, c))
            .collect();
        out.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        out.into_iter().map(|(_, c)| c).collect()
    }

    /// The world position of a chunk's centre.
    pub fn chunk_centre(&self, coord: ChunkCoord) -> DVec3 {
        let cell = self.params.cell_size;
        let size = CHUNK_CELLS as f64 * cell;
        self.to_world(coord.origin(cell) + DVec3::splat(size * 0.5))
    }

    /// Could a continuation of an open leaf carve this chunk soon? Not when the chunk is farther
    /// than [`LEAF_EXCLUDE_RADIUS`] from the leaf end, or wholly at least `reach` behind the
    /// end's plane (the next piece starts forward of it).
    pub fn chunk_is_settled(&self, coord: ChunkCoord, leaf_ends: &[LeafEnd]) -> bool {
        let cell = self.params.cell_size;
        let o = coord.origin(cell);
        let size = CHUNK_CELLS as f64 * cell;
        let centre = self.chunk_centre(coord);
        let half_diag = size * 0.5 * 3f64.sqrt();
        leaf_ends.iter().all(|leaf| {
            if centre.distance(leaf.pos) > LEAF_EXCLUDE_RADIUS + half_diag {
                return true;
            }
            (0..8).all(|k| {
                let c = self.to_world(
                    o + DVec3::new(
                        if k & 1 != 0 { size } else { 0.0 },
                        if k & 2 != 0 { size } else { 0.0 },
                        if k & 4 != 0 { size } else { 0.0 },
                    ),
                );
                leaf.tangent.dot(c - leaf.pos) <= -self.carve.reach
            })
        })
    }

    /// Every chunk whose rock could be within `reach` of these track points (the chunks a tube
    /// chunk needs before it can be hidden).
    pub fn chunks_near(&self, points: impl IntoIterator<Item = DVec3>) -> Vec<ChunkCoord> {
        let cell = self.params.cell_size;
        let reach = self.carve.reach;
        let mut out: Vec<ChunkCoord> = points
            .into_iter()
            .flat_map(|p| {
                let g = self.to_grid(p);
                crate::mesh::chunks_touching(g - DVec3::splat(reach), g + DVec3::splat(reach), cell)
            })
            .collect();
        out.sort();
        out.dedup();
        out
    }

    /// Cheap ambient occlusion for a face at `centroid` with outward `normal` (any one space,
    /// `solid` answering in it): the share of seven probes a short way out along (and around)
    /// the normal that are inside rock. A crevice or a floor-wall corner darkens; an open wall
    /// does not. 0 when [`DensityParams::ao_strength`] is 0. For [`Self::shade_at`].
    // (The new mine's rock asks it: clippy.toml.)
    #[cfg_attr(not(test), deny(clippy::disallowed_methods))]
    pub fn occlusion(&self, centroid: DVec3, normal: DVec3, solid: &dyn Fn(DVec3) -> bool) -> f64 {
        if self.params.ao_strength <= 0.0 {
            return 0.0;
        }
        let reach = self.params.ao_reach;
        let u = normal.any_orthonormal_vector();
        let v = normal.cross(u);
        let probes = [
            normal * (0.35 * reach),
            normal * (0.7 * reach),
            normal * (1.4 * reach),
            (normal * 0.6 + u * 0.8).normalize() * (0.8 * reach),
            (normal * 0.6 - u * 0.8).normalize() * (0.8 * reach),
            (normal * 0.6 + v * 0.8).normalize() * (0.8 * reach),
            (normal * 0.6 - v * 0.8).normalize() * (0.8 * reach),
        ];
        let n_solid = probes.iter().filter(|d| solid(centroid + **d)).count();
        n_solid as f64 / probes.len() as f64
    }

    /// Face colour (sRGB) at a surface point with the given outward normal and occlusion in
    /// `[0, 1]`: rock strata by height with a per-band tint, floor dirt where the face points
    /// up, the Trap's darker brown, a per-face jitter, and the occlusion darkening.
    // (The new mine's rock asks it: clippy.toml.)
    #[cfg_attr(not(test), deny(clippy::disallowed_methods))]
    pub fn shade_at(
        &self,
        p: DVec3,
        normal: DVec3,
        occlusion: f64,
        local: Option<Local>,
    ) -> [f32; 3] {
        let pr = &self.params;
        // Strata: bands of `strata_height`, each with its own brightness and warmth, with the
        // band boundaries wavy so they do not read as a ruler.
        let wave =
            0.6 * gradient_noise(self.seed ^ 0x57A7, DVec3::new(p.x * 0.05, 0.3, p.z * 0.05));
        let band = ((p.y + wave) / pr.strata_height.max(0.1)).floor() as i64;
        let bh = mix64(self.seed ^ (band as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xB4D5);
        let bright = 1.0 + pr.strata_contrast * unit_signed(bh);
        let warm = unit_signed(mix64(bh ^ 0x77));
        let mut c = [
            pr.rock[0] as f64 * bright * (1.0 + 0.06 * warm),
            pr.rock[1] as f64 * bright * (1.0 + 0.02 * warm),
            pr.rock[2] as f64 * bright * (1.0 - 0.06 * warm),
        ];
        // Floor dirt where the face points up.
        let upness = ((normal.dot(DVec3::Y) - 0.55) / 0.3).clamp(0.0, 1.0);
        for (k, v) in c.iter_mut().enumerate() {
            *v = *v * (1.0 - upness) + pr.dirt[k] as f64 * upness;
        }
        // Gravel beside a bed: every face, treads and risers alike, so the steps read as gravel.
        if let Some(l) = local.filter(|l| l.bed_near.is_finite() && pr.gravel_reach > 0.0) {
            let g =
                smoothstep((pr.gravel_reach + GRAVEL_FADE - l.bed_near) / GRAVEL_FADE.max(1e-6));
            for (k, v) in c.iter_mut().enumerate() {
                *v = *v * (1.0 - g) + pr.gravel[k] as f64 * g;
            }
        }
        if local.is_some_and(|l| l.trap) {
            c = [c[0] * 0.78 * 1.04, c[1] * 0.78 * 0.96, c[2] * 0.78 * 0.88];
        }
        // Per-face jitter from the quantised centroid (the same face shades the same in any
        // chunk order).
        let q = |v: f64| (v * 100.0).round() as i64 as u64;
        let j = unit_signed(mix64(
            self.seed
                ^ q(p.x).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                ^ q(p.y).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
                ^ q(p.z).wrapping_mul(0x1656_67B1_9E37_79F9),
        ));
        let f = 1.0 + pr.color_jitter * j;
        let ao = 1.0 - pr.ao_strength * occlusion.clamp(0.0, 1.0);
        [
            (c[0] * f * ao).clamp(0.0, 1.0) as f32,
            (c[1] * f * ao).clamp(0.0, 1.0) as f32,
            (c[2] * f * ao).clamp(0.0, 1.0) as f32,
        ]
    }
}

/// Whether the grid point `g` (in cells) lies in the rock as the lattice style draws it, given
/// which grid vertices are rock ([`DensityField::drawn_solid`]).
// (The new mine's rock asks it: clippy.toml.)
#[cfg_attr(not(test), deny(clippy::disallowed_methods))]
pub fn lattice_solid(g: DVec3, solid: &mut dyn FnMut([i64; 3]) -> bool) -> bool {
    let base = g.floor();
    let f = g - base;
    let mut v = [base.x as i64, base.y as i64, base.z as i64];
    // The tetrahedron that holds the point: from the cell's corner 0 to its corner 7 by
    // the axes in falling order of the point's fraction along them.
    let mut axes = [(f.x, 0usize), (f.y, 1), (f.z, 2)];
    axes.sort_by(|a, b| b.0.total_cmp(&a.0));
    // Its four corners and their weights at the point (they add up to 1).
    let mut corners = [([0i64; 3], 0.0f64); 4];
    let mut prev = 1.0;
    for (k, (t, axis)) in axes.into_iter().enumerate() {
        corners[k] = (v, prev - t);
        v[axis] += 1;
        prev = t;
    }
    corners[3] = (v, prev);
    // The heaviest first, and no more than decide it: a corner asked costs a look at the
    // whole field, and in most places one or two outweigh the rest.
    corners.sort_by(|a, b| b.1.total_cmp(&a.1));
    let (mut rock, mut air) = (0.0, 0.0);
    for (v, weight) in corners {
        if solid(v) {
            rock += weight;
        } else {
            air += weight;
        }
        if rock > 0.5 || air >= 0.5 {
            break;
        }
    }
    rock > 0.5
}

/// `[-1, 1]` from a hash.
fn unit_signed(h: u64) -> f64 {
    (h >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
}

fn smoothstep(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// An open end of the planned tree: the next segment will continue from here, so the rock
/// ahead of it is not settled yet.
#[derive(Clone, Copy, Debug)]
pub struct LeafEnd {
    pub pos: DVec3,
    pub tangent: DVec3,
}

/// The open leaf ends of a track: live segments with no child whose rails do not end.
pub fn leaf_ends(track: &Track) -> Vec<LeafEnd> {
    track
        .drawn_segments()
        .filter(|seg| !seg.ends_dead() && seg.end_node.kind != NodeKind::Merge)
        .filter(|seg| !track.segments().any(|c| c.parent == Some(seg.id)))
        .map(|seg| {
            let f = &seg.samples[seg.samples.len() - 1].frame;
            LeafEnd {
                pos: f.pos,
                tangent: f.tangent,
            }
        })
        .collect()
}

/// A chunk's view of a [`DensityField`]: a fixed candidate list.
pub struct ChunkField<'a> {
    field: &'a DensityField,
    idx: Vec<u32>,
}

impl ChunkField<'_> {
    pub fn candidates(&self) -> usize {
        self.idx.len()
    }

    /// A hash of the candidate pills' positions and the plugs in reach: two chunk fields with
    /// the same key compute the same densities whatever else their carves hold (tests).
    pub fn candidate_key(&self) -> u64 {
        let mut keys: Vec<[i64; 3]> = self
            .idx
            .iter()
            .map(|&i| {
                let p = self.field.carve.samples[i as usize].pos;
                [
                    (p.x * 1e3).round() as i64,
                    (p.y * 1e3).round() as i64,
                    (p.z * 1e3).round() as i64,
                ]
            })
            .collect();
        keys.sort();
        let mut h = 0xC4D1_u64;
        for k in keys {
            for v in k {
                h = mix64(h ^ v as u64);
            }
        }
        for plug in &self.field.carve.plugs {
            for v in [plug.pos.x, plug.pos.y, plug.pos.z] {
                h = mix64(h ^ (v * 1e3).round() as i64 as u64);
            }
        }
        h
    }
}

impl Field for ChunkField<'_> {
    /// `p` is in grid space (the mesher's frame).
    fn density(&self, p: DVec3) -> f64 {
        self.field.density_among(&self.idx, self.field.to_world(p))
    }

    fn exact_cut(&self, a: DVec3, b: DVec3) -> Option<f64> {
        self.field
            .bed_plane_cut(&self.idx, self.field.to_world(a), self.field.to_world(b))
    }

    fn classify(&self, centre: DVec3, half_diag: f64) -> BlockClass {
        self.field
            .classify_among(&self.idx, self.field.to_world(centre), half_diag)
    }

    fn shade(&self, centroid: DVec3, normal: DVec3) -> [f32; 3] {
        let solid = |p: DVec3| self.field.density_among(&self.idx, self.field.to_world(p)) > 0.0;
        self.shade_probed(centroid, normal, &solid)
    }

    fn shade_probed(
        &self,
        centroid: DVec3,
        normal: DVec3,
        solid: &dyn Fn(DVec3) -> bool,
    ) -> [f32; 3] {
        let occlusion = self.field.occlusion(centroid, normal, solid);
        let centroid_w = self.field.to_world(centroid);
        let normal_w = self.field.rot * normal;
        let local = self.field.carve_sd(&self.idx, centroid_w).1;
        self.field.shade_at(centroid_w, normal_w, occlusion, local)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::track::{PlanParams, Planner, Track};

    fn seed_track(seed: u64, dist: f64) -> Track {
        let mut track = Track::new();
        Planner::new(seed, PlanParams::default()).plan_to(&mut track, dist);
        track
    }

    /// The rails and the whole clearance envelope are air along every segment; the floor is
    /// below the ties (SPEC §6.1, R8 checklist "no rock ever intersects the rails or the cart").
    /// The tunnel rises over the tallest predicted flight of an airtime piece so the tub has
    /// its on-rail headroom in the air (user, 2026-12-16: "the crest causes the cart to clip
    /// through the ceiling"); without the lift the same points are rock.
    #[test]
    fn tunnel_follows_the_flight_over_a_crest() {
        use crate::track::SECTION_HEIGHT;
        type Best = (u64, Track, crate::track::SegmentId, Vec<(f64, f64)>);
        let mut best: Option<Best> = None;
        for seed in 1..=24u64 {
            let track = seed_track(seed, 2200.0);
            for seg in track.segments() {
                let Some(top) = seg.info.flight_top else {
                    continue;
                };
                // A flight in plain tunnel: in a hall or a canyon there is air over it anyway.
                if !SpaceLayout::new(seed, SpaceParams::default())
                    .open_spans(seg.s_start() - 20.0, seg.s_end() + 20.0)
                    .is_empty()
                {
                    continue;
                }
                // Alone: no other track's tunnel within 20 m (a sibling's would clear the
                // tub top without the lift).
                let lone = track
                    .segments()
                    .filter(|o| {
                        o.id != seg.id && o.s_end() > seg.s_start() && o.s_start() < seg.s_end()
                    })
                    .all(|o| {
                        o.samples.iter().step_by(4).all(|a| {
                            seg.samples
                                .iter()
                                .step_by(4)
                                .all(|b| a.frame.pos.distance(b.frame.pos) > 20.0)
                        })
                    });
                if !lone {
                    continue;
                }
                let i = seg.samples.partition_point(|smp| smp.s < top.s_lift - 1e-6);
                // A flight that runs on into the next piece is checked over both; this test
                // replays one piece's samples.
                if i >= seg.samples.len() {
                    continue;
                }
                let Some((_, path)) =
                    crate::track::simulate_flight_path(top.gravity, &seg.samples, i, top.v)
                else {
                    continue;
                };
                let h = path.iter().map(|p| p.1).fold(0.0, f64::max);
                if best
                    .as_ref()
                    .is_none_or(|b| b.3.iter().map(|p| p.1).fold(0.0, f64::max) < h)
                {
                    best = Some((seed, track.clone(), seg.id, path));
                }
            }
        }
        let (seed, mut track, id, path) = best.expect("an airtime piece in 24 seeds");
        let h_max = path.iter().map(|p| p.1).fold(0.0, f64::max);
        assert!(h_max > 1.0, "tallest predicted flight {h_max:.2} m");
        // On the airtime piece itself (a sibling branch may run at the same arc length).
        let tub_top = |track: &Track, s: f64, h: f64| {
            let f = track.segment_by_id(id).unwrap().eval(s);
            f.pos + f.up * (h + SECTION_HEIGHT + 0.3)
        };
        let params = DensityParams::default();
        let field = DensityField::new(&track, seed, params);
        for &(s, h) in &path {
            let d = field.density_smooth(tub_top(&track, s, h));
            assert!(
                d < 0.0,
                "seed {seed}: rock {d:.2} over the flight at s {s:.0}, {h:.2} m up"
            );
        }
        track.segment_by_id_mut(id).unwrap().info.flight_top = None;
        let flat = DensityField::new(&track, seed, params);
        // Without the lift the tunnel is lower over the peak: the tub top has at least 0.3 m
        // less air there, and meets rock if the flight rises over the plain crown.
        let &(s_peak, h_peak) = path.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        let with = field.density_smooth(tub_top(&track, s_peak, h_peak));
        let without = flat.density_smooth(tub_top(&track, s_peak, h_peak));
        assert!(
            without > with + 0.3,
            "seed {seed}: the lift should open the tunnel over the peak: {with:.2} vs {without:.2}"
        );
        if h_peak + SECTION_HEIGHT + 0.3 > params.axis_height + params.tunnel_radius + 0.5 {
            assert!(
                without > 0.0,
                "without the lift the tub top should meet rock: {without:.2}"
            );
        }
    }

    #[test]
    fn track_and_envelope_are_always_air() {
        for seed in [1u64, 4, 9] {
            let track = seed_track(seed, 900.0);
            let field = DensityField::new(&track, seed, DensityParams::default());
            let mut checked = 0;
            for seg in track.segments() {
                for smp in seg.samples.iter().step_by(3) {
                    // The rails past a rockfall's face are buried (the cart stops at it).
                    if scree_start(seg).is_some_and(|s0| smp.s > s0 - 1e-6) {
                        continue;
                    }
                    let f = &smp.frame;
                    let (right, up) = level_basis(f.tangent);
                    for (x, y) in [
                        (0.0, 0.0),
                        (0.45, 0.0),
                        (-0.45, 0.0),
                        (1.1, -0.3),
                        (-1.1, -0.3),
                        (1.1, 1.3),
                        (-1.1, 1.3),
                        (0.0, 1.3),
                        (0.0, -0.3),
                        (0.65, -0.3),
                    ] {
                        let p = f.pos + right * x + up * y;
                        let d = field.density(p);
                        assert!(
                            d < 0.0,
                            "seed {seed} s = {:.1}: ({x}, {y}) has density {d}",
                            smp.s
                        );
                        checked += 1;
                    }
                }
            }
            assert!(checked > 1000);
        }
    }

    /// The floor is flat where dressing sits, pits open under full gaps, dead ends get a
    /// pocket and then close, the run starts in a tunnel that closes behind it.
    #[test]
    fn floor_pits_and_dead_end_pockets() {
        let track = seed_track(18, 700.0);
        let field = DensityField::new(&track, 18, DensityParams::default());
        let jump = track
            .live_segments()
            .find(|s| s.hazards.iter().any(|h| h.kind == HazardKind::FullGap))
            .expect("seed 18 has a jump");
        let hz = jump
            .hazards
            .iter()
            .find(|h| h.kind == HazardKind::FullGap)
            .unwrap();
        let floor = DensityParams::default().floor;
        let mid = (hz.s0 + hz.s1) * 0.5;
        let f = jump.eval(mid);
        let (_, up) = level_basis(f.tangent);
        // Under the gap the floor is gone: 2.5 m below the normal floor is still air.
        assert!(field.density(f.pos + up * (floor - 2.5)) < 0.0);
        // The pit opens under the lip (R10): 1.5 m before the last rail the ground is gone
        // 2 m under the floor.
        let f_lip = jump.eval(hz.s0 - 1.5);
        let (_, up_lip) = level_basis(f_lip.tangent);
        assert!(field.density(f_lip.pos + up_lip * (floor - 2.0)) < 0.0);
        // Away from the gap, 0.6 m below the floor is rock (this piece is on timber: its own
        // floor is 0.43 m down) and 0.3 m above it is air.
        let f2 = jump.eval(hz.s0 - 12.0);
        let (_, up2) = level_basis(f2.tangent);
        assert!(field.density(f2.pos + up2 * (floor - 0.6)) > 0.0);
        assert!(field.density(f2.pos + up2 * (floor + 0.3)) < 0.0);
        // A dead end: the axis is air 3 m past the last rail and rock 12 m past it.
        let (seed, track) = (1..40u64)
            .map(|seed| (seed, seed_track(seed, 900.0)))
            .find(|(_, track)| {
                track.segments().any(|s| {
                    s.ends_dead() && s.hazards.iter().any(|h| h.kind == HazardKind::DeadEnd)
                })
            })
            .expect("some seed has a Trap dead end within 900 m");
        let field = DensityField::new(&track, seed, DensityParams::default());
        let end = track
            .segments()
            .find(|s| s.ends_dead() && s.hazards.iter().any(|h| h.kind == HazardKind::DeadEnd))
            .unwrap();
        let f = end.eval(end.s_end());
        let (_, up) = level_basis(f.tangent);
        let axis = f.pos + up * 0.8;
        assert!(field.density(axis + f.tangent * 3.0) < 0.0);
        assert!(field.density(axis + f.tangent * 12.0) > 0.0);
        // Behind the start of the run: air 5 m back, rock 20 m back.
        let first = track.segments().next().unwrap();
        let f0 = &first.samples[0].frame;
        let (_, up0) = level_basis(f0.tangent);
        assert!(field.density(f0.pos + up0 * 0.8 - f0.tangent * 5.0) < 0.0);
        assert!(field.density(f0.pos + up0 * 0.8 - f0.tangent * 20.0) > 0.0);
    }

    /// `wall_hit` finds the rock from the axis within the tunnel radius plus the roughness.
    #[test]
    fn wall_hit_lands_on_the_surface() {
        let track = seed_track(1, 400.0);
        let params = DensityParams {
            mesh_style: MeshStyle::Smooth,
            dither: 0.0,
            ..DensityParams::default()
        };
        let field = DensityField::new(&track, 1, params);
        let seg = track.segments().nth(2).unwrap();
        let f = seg.eval(seg.s_start() + 10.0);
        let (right, up) = level_basis(f.tangent);
        let from = f.pos + up * 2.1;
        let hit = field
            .wall_hit(from, right, 6.0)
            .expect("a wall to the right");
        let dist = (hit - from).length();
        assert!((2.6..=4.3).contains(&dist), "wall at {dist} m");
        assert!(field.density(hit + right * 0.05) > 0.0 && field.density(hit - right * 0.05) < 0.0);
        assert!(field.wall_hit(from, f.tangent, 3.0).is_none());
        // Outside the carve (far behind the start) there is no surface to hang anything on.
        let far =
            track.segments().next().unwrap().samples[0].frame.pos - DVec3::new(0.0, 0.0, 200.0);
        assert!(field.wall_hit(far, right, 6.0).is_none());
    }
}

#[cfg(test)]
mod space_carve_tests {
    use super::*;
    use crate::space::{SpaceKind, SpaceLayout, SpaceParams};
    use crate::track::{PlanParams, Planner, Track};

    fn plan(seed: u64, dist: f64) -> Track {
        let mut track = Track::new();
        let mut planner = Planner::new(seed, PlanParams::default());
        planner.plan_to(&mut track, 200.0);
        planner.extend_to(&mut track, dist);
        track
    }

    /// The track at `s` on the way whose piece begins last: past open switches several ways lie
    /// at one `s`, and the default one may be a helix, which has no hall and no swell.
    fn last_piece_at(track: &Track, s: f64) -> Option<Frame> {
        track.segment_at(s).map(|seg| seg.eval(s))
    }

    fn first_span(seed: u64, kind: SpaceKind, dist: f64) -> Option<crate::space::Span> {
        SpaceLayout::new(seed, SpaceParams::default())
            .open_spans(0.0, dist)
            .into_iter()
            .find(|sp| sp.kind == kind)
    }

    /// R10 item 17 (user, 2026-12-17: "so many rocks in the track in this cavern", a sky cut
    /// of seed 13466426571386268339): through the first sky cut and cavern of that seed, every
    /// point within 2.9 m beside the rails, from 2.9 m over them down to 0.45 m under (a sky
    /// cut) or 1.4 m under (a hall), is air, the mouths included.
    #[test]
    fn open_spans_keep_rock_clear_of_the_track() {
        let seed = 13466426571386268339;
        let track = plan(seed, 2_100.0);
        let field = DensityField::new_with_space(
            &track,
            seed,
            DensityParams::default(),
            SpaceParams::default(),
        );
        let layout = SpaceLayout::new(seed, SpaceParams::default());
        let spans = layout.open_spans(0.0, 2_000.0);
        assert!(spans.iter().any(|sp| sp.kind == SpaceKind::Sky));
        assert!(spans.iter().any(|sp| sp.kind == SpaceKind::Cavern));
        let mut probed = 0;
        for sp in &spans {
            let mut s = sp.s0 - 10.0;
            while s < sp.s1 + 10.0 {
                let sec = layout.section_at(s);
                let f = track.eval(s).unwrap();
                let (r, u) = level_basis(f.tangent);
                let (hw, below, above) = hall_zone(sec.t, sp.kind == SpaceKind::Sky);
                for xi in -6i32..=6 {
                    for yi in -6i32..=6 {
                        let (x, y) = (xi as f64 / 6.0 * (hw - 0.1), yi as f64 / 6.0);
                        let y = if y < 0.0 {
                            y * (below - 0.05)
                        } else {
                            y * (above - 0.1)
                        };
                        let p = f.pos + r * x + u * y;
                        probed += 1;
                        assert!(
                            field.density(p) < 0.0,
                            "{:?} at s = {s:.0}: rock at ({x:.2}, {y:.2})",
                            sp.kind
                        );
                    }
                }
                s += 1.0;
            }
        }
        assert!(probed > 30_000, "{probed}");
    }

    /// R10 review: the hall's clear zone (item 17) is centred on the rails, not on the hall's
    /// wandering centre line: along every hall of a few seeds, wherever the hall is at full
    /// section, the zone's corners beside, under and over the rails are air, also with the slow
    /// roughness turned up until it would reach them.
    #[test]
    fn the_hall_clear_zone_follows_the_rails_where_the_hall_wanders() {
        let mut wandering = 0;
        for seed in [1u64, 4, 7, 13466426571386268339] {
            let track = plan(seed, 3_000.0);
            let field = DensityField::new_with_space(
                &track,
                seed,
                DensityParams {
                    cavern_noise: 8.0,
                    ..DensityParams::default()
                },
                SpaceParams::default(),
            );
            for hall in &field.carve.halls.halls {
                for sl in hall.slices.iter().filter(|sl| sl.t >= 0.999) {
                    if sl.x_off.abs() > 3.0 {
                        wandering += 1;
                    }
                    for (x, y) in [
                        (-2.9, -1.4),
                        (2.9, -1.4),
                        (-2.9, 2.9),
                        (2.9, 2.9),
                        (0.0, -1.4),
                        (-2.9, 0.5),
                        (2.9, 0.5),
                    ] {
                        let p = sl.pos + sl.right * x + sl.up * y;
                        assert!(
                            field.local_at(p).is_some_and(|l| l.bed_zone),
                            "seed {seed} s {:.0}: ({x}, {y}) from the rails is outside the clear zone, the hall {:.1} m off centre",
                            sl.s,
                            sl.x_off
                        );
                        let d = field.density(p);
                        assert!(
                            d < 0.0,
                            "seed {seed} s {:.0}: rock ({d:.2}) at ({x}, {y}) from the rails, the hall {:.1} m off centre",
                            sl.s,
                            sl.x_off
                        );
                    }
                }
            }
        }
        assert!(
            wandering > 50,
            "{wandering} slices of halls well off centre"
        );
    }

    /// R10: in the middle of a cavern the hall is air far beside, below and above the rails
    /// and rock beyond its walls; the tunnel 60 m before it is still a tunnel. The chunk
    /// list covers the hall.
    #[test]
    fn a_cavern_is_carved_as_a_hall_on_the_track() {
        let seed = 5;
        let sp = first_span(seed, SpaceKind::Cavern, 3000.0).expect("a cavern within 3 km");
        let track = plan(seed, sp.s1 + 300.0);
        let layout = SpaceLayout::new(seed, SpaceParams::default());
        let field = DensityField::new(&track, seed, DensityParams::default());
        let mid = (sp.s0 + sp.s1) * 0.5;
        let sec = layout.section_at(mid);
        assert_eq!(sec.t, 1.0);
        let f = last_piece_at(&track, mid).expect("the track reaches the cavern");
        let (right, up) = level_basis(f.tangent);
        let c = f.pos + right * sec.x_off;
        let noise = DensityParams::default().cavern_noise + 1.0;
        // Beside the rails, well inside the hall and well outside it.
        assert!(field.density(c + right * (sec.half_width - noise)) < 0.0);
        assert!(field.density(c - right * (sec.half_width - noise)) < 0.0);
        assert!(field.density(c + right * (sec.half_width + noise + 2.0)) > 0.0);
        // Below the rails down to the floor, rock under it.
        assert!(field.density(c - up * (sec.depth - 1.5)) < 0.0);
        assert!(field.density(c - up * (sec.depth + noise + 2.0)) > 0.0);
        // Up to the crown, rock above it.
        assert!(field.density(c + up * (sec.height - noise - 1.0)) < 0.0);
        assert!(field.density(c + up * (sec.height + noise + 2.0)) > 0.0);
        // R10 item 17: the clear zone around the track in the hall, roughness or not: air 2.9 m
        // either side from 1.4 m under the rails to 2.9 m over them, along the middle of the hall.
        let mut s = sp.s0 + 25.0;
        while s < sp.s1 - 25.0 {
            let f = last_piece_at(&track, s).unwrap();
            let (r, u) = level_basis(f.tangent);
            for (x, y) in [
                (-2.9, -1.4),
                (2.9, -1.4),
                (-2.9, 2.9),
                (2.9, 2.9),
                (0.0, -1.4),
                (1.5, 0.5),
            ] {
                assert!(
                    field.density(f.pos + r * x + u * y) < 0.0,
                    "rock in the hall's clear zone at s = {s:.0} ({x}, {y})"
                );
            }
            s += 2.0;
        }
        // The tunnel before the mouth is unchanged: rock 5 m beside the rails.
        let f2 = track.eval(sp.s0 - 60.0).unwrap();
        let (right2, _) = level_basis(f2.tangent);
        assert!(field.density(f2.pos + right2 * 5.0) > 0.0);
        assert!(field.density(f2.pos + right2 * 2.0) < 0.0);
        // The chunk list covers the hall's far wall.
        let far = c + right * sec.half_width;
        let g = field.to_grid(far);
        let cell = field.params.cell_size;
        let coord = ChunkCoord(
            (g.x / (cell * crate::mesh::CHUNK_CELLS as f64)).floor() as i32,
            (g.y / (cell * crate::mesh::CHUNK_CELLS as f64)).floor() as i32,
            (g.z / (cell * crate::mesh::CHUNK_CELLS as f64)).floor() as i32,
        );
        let chunks = field.chunks(&leaf_ends(&track));
        assert!(
            chunks.contains(&coord),
            "the hall's far wall chunk is not listed"
        );
        // The block classifier never calls a block solid that holds the hall's surface.
        let half = 8.0 * cell * 0.5 * 3f64.sqrt();
        for k in 0..6 {
            let x = sec.half_width + 2.0 * k as f64 - 5.0;
            let centre = c + right * x;
            let class = field.classify_among(&field.carve.candidates(centre, centre), centre, half);
            if class == BlockClass::Solid {
                assert!(
                    field.density(centre + right * (-half * 0.9)) > 0.0,
                    "solid block holding air at x = {x}"
                );
            }
        }
    }

    /// R10 fix (user, 2026-12-17): a timbered stretch is carved to `timber_radius`, so the
    /// sets' cap (its top at 3.6 m over the rails, 1.9 m out) stands in air, where the plain
    /// tunnel's crown over the posts (3.44 m) would have cut it.
    #[test]
    fn a_timbered_stretch_is_carved_bigger() {
        let seed = 7;
        let params = DensityParams::default();
        let sky = SpaceParams::default();
        let layout = SpaceLayout::new(seed, sky);
        let mut s = 300.0;
        let st = loop {
            assert!(s < 6000.0, "no timbered stretch");
            match layout.timbered_at(s) {
                Some(st) if st.s1 - st.s0 > 100.0 && layout.open_spans(st.s0, st.s1).is_empty() => {
                    break st
                }
                Some(st) => s = st.s1 + 1.0,
                None => s += 10.0,
            }
        };
        let track = plan(seed, st.s1 + 100.0);
        let field = DensityField::new_with_space(&track, seed, params, sky);
        let swell = sky.timber_radius - params.tunnel_radius;
        assert!(swell > 0.4);
        let mut probed = 0;
        let mut s = st.s0 + 20.0;
        while s < st.s1 - 20.0 {
            if let Some(f) = last_piece_at(&track, s) {
                let (right, up) = level_basis(f.tangent);
                for side in [-1.0, 1.0] {
                    let p = f.pos + up * 3.6 + right * (1.9 * side);
                    assert!(
                        field.density_smooth(p) < 0.0,
                        "seed {seed}: rock at the cap, s = {s:.0}, side {side}"
                    );
                }
                // The crown is the swollen one: air at the plain crown plus most of the swell.
                let crown = f.pos + up * (params.axis_height + params.tunnel_radius + swell * 0.6);
                assert!(
                    field.density_smooth(crown) < 0.0,
                    "s = {s:.0}: no swell at the crown"
                );
                probed += 1;
            }
            s += 25.0;
        }
        assert!(probed >= 3, "{probed} probes");
        // Well outside the stretch and its ramp the crown is the plain one.
        let s_out = st.s0 - sky.timber_ramp - 30.0;
        if layout.timber_blend(s_out) == 0.0 && layout.open_at(s_out).is_none() {
            let f = track.eval(s_out).unwrap();
            let (_, up) = level_basis(f.tangent);
            let over = f.pos
                + up * (params.axis_height
                    + params.tunnel_radius
                    + swell
                    + params.wall_noise
                    + 0.3);
            assert!(
                field.density_smooth(over) > 0.0,
                "the plain tunnel is swollen at {s_out:.0}"
            );
        }
    }

    /// The melt between a hall and a tunnel beside it: never above the plain minimum, equal
    /// to it once the two are [`MELT`] apart, a quarter of the width under it where they are
    /// equal, and no steeper than its arguments (the block classifier's bound).
    #[test]
    fn the_smooth_minimum_melts_at_most_a_quarter_of_its_width() {
        let k = MELT;
        assert_eq!(smooth_min(1.0, 1.0 + k, k), 1.0);
        assert_eq!(smooth_min(-2.0, 7.0, k), -2.0);
        assert!((smooth_min(0.5, 0.5, k) - (0.5 - k * 0.25)).abs() < 1e-12);
        let mut a = -3.0;
        while a < 3.0 {
            let mut b = -3.0;
            while b < 3.0 {
                let m = smooth_min(a, b, k);
                assert!(m <= a.min(b) + 1e-12 && m >= a.min(b) - k * 0.25 - 1e-12);
                let da = (smooth_min(a + 1e-4, b, k) - m).abs();
                let db = (smooth_min(a, b + 1e-4, k) - m).abs();
                assert!(da <= 1e-4 + 1e-9 && db <= 1e-4 + 1e-9 && da + db <= 1e-4 + 1e-7);
                b += 0.37;
            }
            a += 0.37;
        }
    }

    /// R10: a sky cut is open to the sky above the rails, the canyon flares out with height,
    /// and the walls stand where the flare says. The listed chunks stop at the wall height.
    #[test]
    fn a_sky_cut_has_no_ceiling() {
        let seed = 2;
        let sp = first_span(seed, SpaceKind::Sky, 5000.0).expect("a sky cut within 5 km");
        let track = plan(seed, sp.s1 + 300.0);
        let params = DensityParams::default();
        let field = DensityField::new(&track, seed, params);
        let sky = SpaceParams::default();
        let mid = (sp.s0 + sp.s1) * 0.5;
        let f = last_piece_at(&track, mid).expect("the track reaches the sky cut");
        let (right, up) = level_basis(f.tangent);
        let noise = params.cavern_noise + 1.0;
        for h in [5.0, 15.0, 30.0, 44.0] {
            assert!(
                field.density(f.pos + up * h) < 0.0,
                "rock {h} m over the rails"
            );
            let w = sky.sky_half_width + sky.sky_flare * h;
            assert!(field.density(f.pos + up * h + right * (w - noise - 1.0)) < 0.0);
            assert!(field.density(f.pos + up * h + right * (w + noise + 2.0)) > 0.0);
        }
        // The floor is the tunnel's.
        assert!(field.density(f.pos - up * (-(params.floor) + 0.6)) > 0.0);
        // Nothing is listed far above the wall height.
        let cell = params.cell_size;
        let size = cell * crate::mesh::CHUNK_CELLS as f64;
        let g = field.to_grid(f.pos + up * (sky.sky_wall_height + 3.0 * size));
        let coord = ChunkCoord(
            (g.x / size).floor() as i32,
            (g.y / size).floor() as i32,
            (g.z / size).floor() as i32,
        );
        assert!(!field.chunks(&leaf_ends(&track)).contains(&coord));
    }

    /// R10 fix (user, 2026-12-17): the cut is a canyon in a plateau at the wall height, so
    /// the walls end in a rim inside the listed chunks, not in the open edge of the last one.
    #[test]
    fn a_sky_cut_has_a_rim() {
        let seed = 2;
        let sp = first_span(seed, SpaceKind::Sky, 5000.0).expect("a sky cut within 5 km");
        let track = plan(seed, sp.s1 + 300.0);
        let params = DensityParams::default();
        let field = DensityField::new(&track, seed, params);
        let sky = SpaceParams::default();
        let top = sky.sky_wall_height;
        let slack = params.cavern_noise + params.wall_noise + params.dither + 0.5;
        for s in [(sp.s0 + sp.s1) * 0.5, sp.s0 + 20.0, sp.s1 - 20.0] {
            let f = track.eval(s).expect("the track reaches the sky cut");
            let (right, up) = level_basis(f.tangent);
            // Air above the plateau: over the canyon, over the rim, far out over the rock.
            for x in [0.0, 10.0, 30.0, 50.0] {
                assert!(
                    field.density(f.pos + up * (top + slack) + right * x) < 0.0,
                    "rock {x} m out over the plateau at s = {s:.0}"
                );
                assert!(field.density(f.pos + up * (top + 30.0) + right * x) < 0.0);
            }
            // Rock in the wall under the rim, outside the canyon.
            let w = sky.sky_half_width + sky.sky_flare * (top - slack);
            assert!(
                field.density(f.pos + up * (top - slack) + right * (w + slack + 2.0)) > 0.0,
                "air in the wall under the rim at s = {s:.0}"
            );
        }
        // The plateau surface lies in a listed chunk.
        let f = track.eval((sp.s0 + sp.s1) * 0.5).unwrap();
        let (_, up) = level_basis(f.tangent);
        let size = params.cell_size * crate::mesh::CHUNK_CELLS as f64;
        let g = field.to_grid(f.pos + up * (top + params.cavern_noise));
        let coord = ChunkCoord(
            (g.x / size).floor() as i32,
            (g.y / size).floor() as i32,
            (g.z / size).floor() as i32,
        );
        assert!(field.chunks(&leaf_ends(&track)).contains(&coord));
    }
}
