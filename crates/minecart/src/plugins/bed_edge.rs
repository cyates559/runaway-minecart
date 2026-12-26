//! How the gravel ends beside the track (the user, 2026-12-25: "I also want to at some point fix
//! the gravel ballast in the game, it has a very distinct and sharp left and right edge"). The
//! bed's foot was a ruled line 1.45 m out on both sides, grey on one side of it and brown on the
//! other. The user chose `heaps` of four ways to end it ([`WAYS`]; `--gravel <name>` still
//! shows the others, `today` the ruled line). `notes/rounds/gravel.md`, `gravel-d.md`.
//!
//! Asking the ground takes some milliseconds a chunk, so the game lays today's plain bed at
//! once and has the real one laid on another thread ([`Beds`]).
//!
//! Everything beyond the foot lies on the ground as it is drawn ([`Ground`]) or is left out, so
//! no gravel hangs in the air over the dirt's steps. All of it is hashed by the ring of the bed
//! it belongs to, and the foot wanders by where it is in the world, so neither a chunk's end
//! nor a piece's shows.

use std::collections::VecDeque;
use std::sync::OnceLock;

use bevy::prelude::*;
use bevy::tasks::{block_on, poll_once, AsyncComputeTaskPool, Task};
use glam::DVec3;
use minecart_gen::density::{level_basis, BedJoints, DensityField, DensityParams, BED_CLEAR_TOP};
use minecart_gen::ground::{Drawn, Ground, Spot};
use minecart_gen::halls::Opens;
use minecart_gen::noise::fbm;
use minecart_gen::space::SpaceLayout;
use minecart_gen::track::{Sample, Segment};

use super::ballast::{build_ballast_on, FOOT_SINK};
use super::meshes::{jitter, FlatMesh};
use super::terrain::BallastLook;
use super::track::{at_crossing, Chunk, Siblings};
use super::world::WorldOffset;

/// How the bed ends. All 0: the ruled line of old. The ways can be put together
/// (`--gravel frayed+sunk`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BedEdge {
    /// The foot wanders in and out by up to this, metres.
    pub wander: f64,
    /// Loose stones a metre of track beyond the foot, both sides together, fewer the farther out.
    pub scatter: f64,
    /// Beyond the foot single facets of gravel lie on the dirt, fewer the farther out, over this
    /// width, metres; and single facets of dirt on the shoulder.
    pub patches: f64,
    /// Heaps of bigger stones along the foot, a metre of track, both sides together.
    pub heaps: f64,
    /// Dirt lies up against the shoulder, about this much of its height.
    pub sunk: f64,
}

/// The ways there are: a name, what it is, and its numbers.
pub const WAYS: &[(&str, &str, BedEdge)] = &[
    ("today", "a straight line", BedEdge::TODAY),
    (
        "frayed",
        "the edge wanders and thins out into loose stones",
        BedEdge {
            wander: 0.26,
            scatter: 16.0,
            ..BedEdge::TODAY
        },
    ),
    (
        "mixed",
        "gravel and dirt mixed, facet by facet, over the last strip",
        BedEdge {
            wander: 0.14,
            patches: 0.65,
            ..BedEdge::TODAY
        },
    ),
    (
        "heaps",
        "low heaps of bigger stones along the edge",
        BedEdge {
            wander: 0.16,
            heaps: 2.4,
            ..BedEdge::TODAY
        },
    ),
    (
        "sunk",
        "the bed sinks into the dirt, which lies up against its side",
        BedEdge {
            wander: 0.12,
            sunk: 0.45,
            ..BedEdge::TODAY
        },
    ),
];

/// The way asked for on the command line.
static CHOSEN: OnceLock<BedEdge> = OnceLock::new();

/// Take the way of that name, or several put together with `+`, for this run. `false` where one
/// has no such name.
pub fn choose(names: &str) -> bool {
    BedEdge::named(names).is_some_and(|edge| CHOSEN.set(edge).is_ok())
}

/// The way this run ends its gravel. (The headless pictures, `pictures.rs`, are tests and take
/// it from `MINECART_GRAVEL`.)
pub fn chosen() -> BedEdge {
    #[cfg(test)]
    if let Ok(names) = std::env::var("MINECART_GRAVEL") {
        return BedEdge::named(&names).expect("a way to end the gravel");
    }
    let heaps = || BedEdge::named("heaps").expect("the way the user chose");
    CHOSEN.get().copied().unwrap_or_else(heaps)
}

impl BedEdge {
    pub const TODAY: BedEdge = BedEdge {
        wander: 0.0,
        scatter: 0.0,
        patches: 0.0,
        heaps: 0.0,
        sunk: 0.0,
    };

    pub fn named(names: &str) -> Option<BedEdge> {
        let mut out = BedEdge::TODAY;
        for name in names.split('+') {
            let (_, _, e) = WAYS.iter().find(|w| w.0 == name.trim())?;
            out = BedEdge {
                wander: out.wander.max(e.wander),
                scatter: out.scatter.max(e.scatter),
                patches: out.patches.max(e.patches),
                heaps: out.heaps.max(e.heaps),
                sunk: out.sunk.max(e.sunk),
            };
        }
        Some(out)
    }

    pub fn is_today(&self) -> bool {
        *self == BedEdge::TODAY
    }
}

/// The ground where nothing is known of it (the greybox, the tests): the plane beside the bed.
pub struct Plane(pub [f32; 3]);

impl Ground for Plane {
    fn at(&self, _p: DVec3, _up: DVec3) -> Option<Spot> {
        Some(Spot {
            over: 0.0,
            normal: DVec3::Y,
        })
    }
    fn colour(&self, _p: DVec3, _normal: DVec3) -> [f32; 3] {
        self.0
    }
}

/// The box in the world a chunk's bed may ask the ground in.
fn around(samples: &[Sample]) -> (DVec3, DVec3) {
    let at = samples.iter().map(|s| s.frame.pos);
    let (lo, hi) = at.fold((DVec3::INFINITY, DVec3::NEG_INFINITY), |(lo, hi), p| {
        (lo.min(p), hi.max(p))
    });
    let wide = DVec3::splat(3.5);
    (lo - wide, hi + wide)
}

/// The bed of one chunk of today's track, on the ground of `field`.
#[allow(clippy::too_many_arguments)]
pub fn bed(
    seg: &Segment,
    samples: &[Sample],
    siblings: Option<&Siblings>,
    field: Option<&DensityField>,
    space: &Opens,
    look: &BallastLook,
    density: &DensityParams,
    joints: BedJoints,
    offset: &WorldOffset,
) -> Mesh {
    #[cfg(test)]
    if !look.edge.is_today() {
        LAID_HERE.set(LAID_HERE.get() + 1);
    }
    // (Only a bed that asks for it looks at the ground.)
    let ground = field.filter(|_| !look.edge.is_today()).map(|field| {
        let (lo, hi) = around(samples);
        let near = field.field_between(lo, hi);
        Drawn::new(near, field.params.cell_size, |p| field.to_grid(p))
    });
    let plane = Plane(density.dirt);
    let ground: &dyn Ground = match &ground {
        Some(g) => g,
        None => &plane,
    };
    build_ballast_on(
        seg, samples, siblings, look, space, density, joints, ground, offset,
    )
}

#[cfg(test)]
thread_local! {
    /// How many beds that ask the ground were laid on this thread.
    pub static LAID_HERE: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// All that [`bed`] needs for one chunk, to take to another thread.
pub struct Order {
    seg: Segment,
    /// The chunk's first and last sample.
    chunk: (usize, usize),
    /// The neighbours near the chunk, of a switch and of a sheet, and the rest of [`Siblings`].
    segs: Vec<Segment>,
    sheet: Vec<Segment>,
    siblings: Option<(f64, bool, bool)>,
    /// The rock round the chunk ([`DensityField::part`]).
    field: Option<DensityField>,
    space: SpaceLayout,
    look: BallastLook,
    density: DensityParams,
    joints: BedJoints,
    offset: DVec3,
}

impl Order {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        seg: &Segment,
        chunk: (usize, usize),
        siblings: Option<&Siblings>,
        field: Option<&DensityField>,
        space: &SpaceLayout,
        look: &BallastLook,
        density: &DensityParams,
        joints: BedJoints,
        offset: &WorldOffset,
    ) -> Order {
        // (Nothing of a bed lies as far as this past its chunk's ends.)
        let (lo, hi) = (seg.samples[chunk.0].s - 4.0, seg.samples[chunk.1].s + 4.0);
        let (box_lo, box_hi) = around(&seg.samples[chunk.0..=chunk.1]);
        let near = |all: &[&Segment]| all.iter().map(|o| o.between(lo, hi)).collect();
        Order {
            seg: seg.clone(),
            chunk,
            segs: siblings.map_or(Vec::new(), |s| near(&s.segs)),
            sheet: siblings.map_or(Vec::new(), |s| near(&s.sheet)),
            siblings: siblings.map(|s| (s.side, s.is_default, s.sheet_voids.is_some())),
            field: field.map(|f| f.part(box_lo, box_hi)),
            space: *space,
            look: *look,
            density: *density,
            joints,
            offset: offset.0,
        }
    }

    pub fn lay(&self) -> Mesh {
        let siblings = self.siblings.map(|(side, is_default, sheet)| Siblings {
            segs: self.segs.iter().collect(),
            side,
            is_default,
            // (The bed asks only whether it is a sheet; the voids are the rails'.)
            sheet_voids: sheet.then(Default::default),
            sheet: self.sheet.iter().collect(),
        });
        let field = self.field.as_ref();
        bed(
            &self.seg,
            &self.seg.samples[self.chunk.0..=self.chunk.1],
            siblings.as_ref(),
            field,
            &Opens::new(&self.space, field.map(|f| &f.carve.halls)),
            &self.look,
            &self.density,
            self.joints,
            &WorldOffset(self.offset),
        )
    }
}

/// The beds that are to take the place of plain ones, each with that one's mesh.
#[derive(Default)]
pub struct Beds {
    wanted: VecDeque<(AssetId<Mesh>, Chunk)>,
    laying: Vec<(AssetId<Mesh>, Task<Mesh>)>,
}

impl Beds {
    pub(super) fn want(&mut self, plain: AssetId<Mesh>, chunk: Chunk) {
        self.wanted.push_back((plain, chunk));
    }

    /// One step, for a frame that has no chunk to build: put a bed that is laid in the place of
    /// its plain one, or else have the next one laid on another thread. (Where the track a bed
    /// was for is gone, so is its plain mesh, and it is forgotten.)
    pub(super) fn step(
        &mut self,
        meshes: &mut Assets<Mesh>,
        order: impl Fn(Chunk) -> Option<Order>,
    ) {
        self.wanted.retain(|(plain, _)| meshes.contains(*plain));
        self.laying.retain(|(plain, _)| meshes.contains(*plain));
        for i in 0..self.laying.len() {
            if let Some(mesh) = block_on(poll_once(&mut self.laying[i].1)) {
                let (plain, _) = self.laying.remove(i);
                let _ = meshes.insert(plain, mesh);
                return;
            }
        }
        if let Some((plain, chunk)) = self.wanted.pop_front() {
            if let Some(order) = order(chunk) {
                let task = AsyncComputeTaskPool::get().spawn(async move { order.lay() });
                self.laying.push((plain, task));
            }
        }
    }

    pub fn clear(&mut self) {
        *self = Beds::default();
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.wanted.is_empty() && self.laying.is_empty()
    }
}

/// Ground this much over or under the plane beside the bed belongs to a step of the rock: no
/// gravel is laid on it.
const STEP: f64 = 0.16;
/// Facets of gravel lie this far over the dirt.
const LAID: f64 = 0.014;
/// Of a bed that runs out, its top goes under the dirt where this much of it is left.
pub const UNDER: f64 = 0.42;
/// Nothing beyond the foot this near to the middle of another track (its own bed is there), nor
/// to the middle of a level crossing.
const OTHER_BED: f64 = 1.65;
const CROSSING: f64 = 3.4;
/// Rows of the mixed strip along the track, and its facets' width, metres.
const ROW: f64 = 1.0 / 6.0;
const COLUMN: f64 = 0.15;

/// The side of the bed at one ring: the corner of its top and its foot, in the world.
#[derive(Clone, Copy, Debug)]
pub struct Shoulder {
    pub top: DVec3,
    pub foot: DVec3,
    /// How far out the foot is, metres from the middle, and the top's edge.
    pub out: f64,
    pub wide: f64,
}

/// What the edge of one piece's bed is built from.
pub struct Edge<'a> {
    pub seg: &'a Segment,
    pub look: &'a BallastLook,
    pub siblings: Option<&'a Siblings<'a>>,
    pub ground: &'a dyn Ground,
    /// The bed lies this much lower than another's (at a switch).
    pub drop: f64,
    pub offset: &'a WorldOffset,
}

/// A number between 0 and 1 from a hash.
fn unit(a: u64, b: u64, c: u64) -> f64 {
    (jitter(a, b, c) as f64 + 1.0) * 0.5
}

fn linear(c: [f32; 3]) -> LinearRgba {
    Color::srgb(c[0], c[1], c[2]).to_linear()
}

fn mix(a: LinearRgba, b: LinearRgba, t: f32) -> LinearRgba {
    a * (1.0 - t) + b * t
}

/// Uneven along the track without a rhythm to it, about -1 to 1; the same for whichever piece
/// or chunk asks at that spot.
fn uneven(kind: u64, p: DVec3, scale: f64) -> f64 {
    (fbm(0x6EA7 ^ kind, p, scale, 3, 0.6) * 2.0).clamp(-1.0, 1.0)
}

impl Edge<'_> {
    /// A spot `out` metres to `side` (-1 left, 1 right) of the rails on the plane beside the
    /// bed, and the way up there.
    fn beside(&self, s: f64, side: f64, out: f64) -> (DVec3, DVec3) {
        let f = self.seg.eval(s);
        let (right, up) = level_basis(f.tangent);
        (f.pos + right * (side * out) + up * BED_CLEAR_TOP, up)
    }

    /// How wide the bed still is on one side where `t` of it is left: it goes on nearly whole
    /// and ends round, the one side sooner than the other. (Its top is under the dirt from
    /// [`UNDER`] on.)
    pub fn narrow(&self, s: f64, side: f64, t: f64) -> f64 {
        if t >= 1.0 {
            return 1.0;
        }
        let u = ((t - 0.35) / 0.65).clamp(0.0, 1.0);
        let round = (1.0 - (1.0 - u) * (1.0 - u)).sqrt();
        let (p, _) = self.beside(s, side, 1.0);
        ((0.5 + 0.5 * round) * (1.0 + 0.25 * (1.0 - u) * uneven(7, p, 1.2))).min(1.0)
    }

    /// How much higher or lower the top lies at a spot where the bed runs out, so that it does
    /// not go under the dirt in one straight line.
    pub fn rough(&self, p: DVec3, t: f64) -> f64 {
        0.18 * (1.0 - t) * uneven(8, p, 0.6)
    }

    /// The colour of a facet of the top where the bed runs out.
    pub fn top(&self, gravel: LinearRgba, dirt: LinearRgba, t: f64, no: (u64, u64)) -> LinearRgba {
        let u = ((t - UNDER) / (1.0 - UNDER)).clamp(0.0, 1.0);
        if self.look.edge.patches > 0.0 && unit(self.seg.id.0, no.0, 980 + no.1) < 0.7 * (1.0 - u) {
            let some = 0.3 * unit(self.seg.id.0, no.0, 1020 + no.1) as f32;
            return mix(dirt, gravel, some);
        }
        gravel
    }

    /// Where the foot of the bed lies, `t` of it being left where it tapers out: `out` metres
    /// from the middle, and how far under the rails (negative).
    pub fn foot(&self, s: f64, side: f64, t: f64) -> (f64, f64) {
        let look = self.look;
        let usual = look.foot_half_width;
        let (p, up) = self.beside(s, side, usual);
        let mut out = usual + look.edge.wander * uneven(1, p, 1.5);
        let mut spot = self.ground.at(self.beside(s, side, out).0, up);
        if out > usual && spot.is_none_or(|g| g.over.abs() > STEP) {
            out = usual;
            spot = self.ground.at(p, up);
        }
        // It goes down to the ground there is, so that no edge of it hangs over a step.
        let low = spot.map_or(0.0, |g| g.over.min(0.0));
        let out = out * self.narrow(s, side, t);
        (out, low - look.foot_below_rail - FOOT_SINK - self.drop)
    }

    /// Whether another track's bed lies there, or a level crossing.
    fn taken(&self, s: f64, side: f64, out: f64) -> bool {
        if at_crossing(self.seg, s, CROSSING) {
            return true;
        }
        let f = self.seg.eval(s);
        let p = f.pos + f.right * (side * out);
        self.siblings.is_some_and(|sib| {
            (sib.sheet.iter().chain(&sib.segs))
                .any(|o| o.contains(s) && o.eval(s).pos.distance(p) < OTHER_BED)
        })
    }

    /// The drawn ground there, if gravel can lie on it, and the way up.
    fn lie(&self, s: f64, side: f64, out: f64) -> Option<(DVec3, DVec3, Spot)> {
        let (p, up) = self.beside(s, side, out);
        let g = self.ground.at(p, up).filter(|g| g.over.abs() < STEP)?;
        Some((p + up * g.over, up, g))
    }

    fn dirt(&self, p: DVec3, g: &Spot) -> LinearRgba {
        linear(self.ground.colour(p, g.normal))
    }

    /// A spot `past` metres beyond the foot, or on the shoulder where that is less than 0.
    fn on(&self, s: f64, side: f64, sh: &Shoulder, past: f64) -> Option<(DVec3, DVec3)> {
        if past >= 0.0 {
            return self.lie(s, side, sh.out + past).map(|l| (l.0, l.1));
        }
        let (_, up) = self.beside(s, side, sh.out);
        let run = (sh.out - sh.wide).max(0.05);
        Some((sh.foot.lerp(sh.top, (-past / run).min(1.0)), up))
    }

    /// Where a stone `wide` metres across its half can lie: on the lowest of the ground under it.
    /// `None` where that is not even.
    fn seat(
        &self,
        s: f64,
        side: f64,
        sh: &Shoulder,
        past: f64,
        wide: f64,
    ) -> Option<(DVec3, DVec3)> {
        let (p, up) = self.on(s, side, sh, past)?;
        let mut low = 0.0f64;
        for (along, out) in [(0.0, -wide), (0.0, wide), (-wide, 0.0), (wide, 0.0)] {
            let s = s + along;
            if !self.seg.contains(s) {
                return None;
            }
            // (The shoulder is taken as level along the track: it is, within so little.)
            let (q, _) = if past + out < 0.0 {
                self.on(s - along, side, sh, past + out)?
            } else {
                self.on(s, side, sh, past + out)?
            };
            low = low.min((q - p).dot(up) - along * self.seg.eval(s).tangent.dot(up));
        }
        (low > -0.09).then_some((p + up * low, up))
    }

    /// The colour of a facet on the shoulder, `down` the way from the top (0) to the foot (1).
    pub fn shoulder(
        &self,
        gravel: LinearRgba,
        dirt: LinearRgba,
        down: f64,
        no: (u64, u64),
    ) -> LinearRgba {
        let e = &self.look.edge;
        if e.patches <= 0.0 {
            return gravel;
        }
        let chance = 0.5 * (down - 0.25).max(0.0);
        if unit(self.seg.id.0, no.0, 900 + no.1) < chance {
            mix(
                dirt,
                gravel,
                0.3 * unit(self.seg.id.0, no.0, 940 + no.1) as f32,
            )
        } else {
            gravel
        }
    }

    /// Everything beyond the bed itself between two of its rings, `a` and `b`: where each is,
    /// how much of the bed is left there, and its two shoulders, left and right.
    pub fn lay(
        &self,
        m: &mut FlatMesh,
        a: (f64, f64, [Shoulder; 2]),
        b: (f64, f64, [Shoulder; 2]),
    ) {
        let e = self.look.edge;
        // Where the bed has gone under the dirt, what lies on the dirt there.
        let left = a.1.min(b.1);
        if left < UNDER {
            self.spill(m, a.0, b.0, 0.5 * (a.1 + b.1), a.1.max(b.1) >= UNDER);
        }
        for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
            let ends = ((a.0, a.1, a.2[i]), (b.0, b.1, b.2[i]));
            if e.sunk > 0.0 {
                self.drift(m, side, ends);
            }
            if left < UNDER {
                continue;
            }
            if e.patches > 0.0 {
                self.patches(m, side, ends);
            }
            self.scatter(m, side, ends, 0, self.look.stones_per_m, (-0.5, 0.0, 1.0));
            if e.scatter > 0.0 {
                self.scatter(m, side, ends, 1, e.scatter, (-0.14, 0.75, 1.7));
            }
            if e.heaps > 0.0 {
                self.heaps(m, side, ends);
            }
        }
    }

    /// Loose stones, `many` a metre of track, from `near` metres past the foot (less than 0: on
    /// the shoulder) to `far`, thinning out with `thin` over 1.
    fn scatter(
        &self,
        m: &mut FlatMesh,
        side: f64,
        (a, b): (Ring, Ring),
        lot: u64,
        many: f64,
        (near, far, thin): (f64, f64, f64),
    ) {
        let ds = b.0 - a.0;
        let (id, r) = (self.seg.id.0, ring_no(a.0, b.0));
        let own = 1000 + 400 * u64::from(side > 0.0) + 5000 * lot;
        let (p, _) = self.beside(a.0, side, 1.6);
        let want = many * 0.5 * ds * (1.0 + 0.7 * uneven(2, p, 2.5));
        let n = want.floor() as u64 + u64::from(unit(id, r, own) < want.fract());
        for k in 0..n {
            let u = |j: u64| unit(id, r, own + 1 + k * 8 + j);
            let t = u(0);
            let (s, sh) = (a.0 + ds * t, between(&a.2, &b.2, t));
            let past = near + (far - near) * u(1).powf(thin);
            let size = (0.035 + 0.075 * u(2) * u(2)) * (1.0 - 0.35 * past.max(0.0));
            if self.taken(s, side, sh.out + past) {
                continue;
            }
            let Some((p, up)) = self.seat(s, side, &sh, past, 0.8 * size) else {
                continue;
            };
            self.stone(
                m,
                s,
                p - up * (0.12 * size),
                up,
                size,
                (r, own + 1 + k * 8 + 3),
            );
        }
    }

    /// What has run out past the end of the bed, on the ground under the rails and beside them,
    /// `t` of the bed being left (its top is under the dirt); `end`: here it goes under.
    fn spill(&self, m: &mut FlatMesh, a: f64, b: f64, t: f64, end: bool) {
        let e = self.look.edge;
        let (id, r, own) = (self.seg.id.0, ring_no(a, b), 6000);
        // Nothing of the bed is there to lie on: all of it is measured from the middle.
        let (p, _) = self.beside(a, 1.0, 0.0);
        let middle = Shoulder {
            top: p,
            foot: p,
            out: 0.0,
            wide: 0.0,
        };
        let want = 2.6 * (b - a) * (3.0 + e.scatter) * (t / UNDER).min(1.0);
        let n = want.floor() as u64 + u64::from(unit(id, r, own) < want.fract());
        for k in 0..n {
            let u = |j: u64| unit(id, r, own + 1 + k * 8 + j);
            let (s, x) = (a + (b - a) * u(0), 2.6 * u(1) - 1.3);
            let (side, out) = (x.signum(), x.abs().max(0.12));
            let size = 0.035 + 0.075 * u(2) * u(2);
            if self.taken(s, side, out) {
                continue;
            }
            if let Some((p, up)) = self.seat(s, side, &middle, out, 0.8 * size) {
                let p = p - up * (0.12 * size);
                self.stone(m, s, p, up, size, (r, own + 1 + k * 8 + 3));
            }
        }
        if e.heaps <= 0.0 || !end {
            return;
        }
        // (Beside the beams under the rails, not under them.)
        for k in 0..6 {
            let u = |j: u64| unit(id, r, own + 1000 + k * 20 + j);
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            let (s, out) = (a + (b - a) * u(0), 1.0 + 0.45 * u(1));
            let size = 0.035 + 0.05 * u(2);
            if self.taken(s, side, out) {
                continue;
            }
            if let Some((p, up)) = self.seat(s, side, &middle, out, 1.2 * size) {
                self.lump(m, s, p, up, size, (r, own + 1000 + k * 20 + 3));
            }
        }
    }

    /// A small loose stone: a tetrahedron, as on the shoulders.
    fn stone(&self, m: &mut FlatMesh, s: f64, p: DVec3, up: DVec3, size: f64, no: (u64, u64)) {
        let u = |j: u64| unit(self.seg.id.0, no.0, no.1 + j);
        let (sin, cos) = (std::f64::consts::TAU * u(0)).sin_cos();
        let ahead = self.seg.eval(s).tangent;
        let right = ahead.cross(up).normalize_or_zero();
        let ahead = up.cross(right);
        let (x, z) = (right * cos + ahead * sin, ahead * cos - right * sin);
        let long = 0.7 + 0.6 * u(1);
        let at = [
            p + x * size + z * (0.3 * size),
            p - x * (0.5 * size) + z * (0.85 * size * long),
            p - x * (0.45 * size) - z * (0.7 * size * long),
            p + up * (0.9 * size) + x * (0.25 * size * (u(2) - 0.5)),
        ];
        let shade = 1.0 + 0.25 * jitter(self.seg.id.0, no.0, no.1 + 3);
        let c = linear(self.look.color) * shade;
        m.tetra(at.map(|p| self.offset.render(p)), c.into());
    }

    /// Single facets of gravel on the dirt past the foot, fewer the farther out.
    fn patches(&self, m: &mut FlatMesh, side: f64, (a, b): (Ring, Ring)) {
        let width = self.look.edge.patches;
        let id = self.seg.id.0;
        let gravel = linear(self.look.color);
        let cols = (width / COLUMN).ceil() as u64;
        let own = 2000 + 400 * u64::from(side > 0.0);
        // The corner in a row and a column, shifted a little; the first column is the bed.
        let corner = |row: i64, col: u64| -> Option<(DVec3, Option<Spot>)> {
            let s = row as f64 * ROW;
            let sh = between(&a.2, &b.2, (s - a.0) / (b.0 - a.0));
            let j = |n: u64| jitter(id, row as u64, own + col * 2 + n) as f64;
            if col == 0 {
                // (Where the shoulder comes out of the dirt: its foot lies some way under it.)
                let (_, up) = self.beside(s, side, sh.out);
                let under = self.look.foot_below_rail + FOOT_SINK + self.drop + BED_CLEAR_TOP;
                let tall = (sh.top - sh.foot).dot(up).max(0.05);
                let out_of = ((under + LAID) / tall).clamp(0.0, 1.0);
                return Some((sh.foot.lerp(sh.top, out_of), None));
            }
            let s = s + 0.36 * ROW * j(0);
            let past = COLUMN * (col as f64 + 0.36 * j(1));
            if self.taken(s, side, sh.out + past) {
                return None;
            }
            let (p, up, g) = self.lie(s, side, sh.out + past)?;
            Some((p + up * LAID, Some(g)))
        };
        // The dirt's colour, asked for once: it costs more than all the rest.
        let mut dirt: Option<LinearRgba> = None;
        // (Each row belongs to the ring it begins in, and none goes past the next ring.)
        let first = (a.0 / ROW - 1e-6).ceil() as i64;
        let mut row = first;
        let line = |row: i64| (0..=cols).map(|c| corner(row, c)).collect::<Vec<_>>();
        let mut next = line(row);
        while (row + 1) as f64 * ROW <= b.0 + 1e-6 {
            let these = std::mem::replace(&mut next, line(row + 1));
            for col in 0..cols {
                let c = col as usize;
                let q = [these[c], these[c + 1], next[c + 1], next[c]];
                // Cut along the one or the other diagonal.
                let turn = usize::from(unit(id, row as u64, own + 100 + col) < 0.5);
                for (n, t) in [[0, 1, 2], [0, 2, 3]].into_iter().enumerate() {
                    let [Some(p), Some(q), Some(r)] = t.map(|k| q[(k + turn) % 4]) else {
                        continue;
                    };
                    let mid = (p.0 + q.0 + r.0) / 3.0;
                    let no = own + 140 + col * 4 + n as u64;
                    let far = (col as f64 + 0.5) / cols as f64;
                    let there = 1.12 - 1.1 * far + 0.35 * uneven(3, mid, 0.9);
                    if unit(id, row as u64, no) > there {
                        continue;
                    }
                    // It lies on the dirt all over, not from step to step.
                    let up = level_basis(self.seg.eval(row as f64 * ROW).tangent).1;
                    if col > 0 {
                        let under = self.ground.at(mid, up);
                        if under.is_none_or(|g| (g.over + LAID).abs() > 0.03) {
                            continue;
                        }
                    }
                    let known = [p, q, r].into_iter().find_map(|c| Some((c.0, c.1?)));
                    let dirt = *dirt
                        .get_or_insert_with(|| known.map_or(gravel, |(p, g)| self.dirt(p, &g)));
                    let some = (0.5 * far + 0.3 * unit(id, row as u64, no + 60)) as f32;
                    let shade = 1.0 + 1.3 * self.look.jitter * jitter(id, row as u64, no + 120);
                    let c = mix(gravel, dirt, some) * shade;
                    let toward = self.offset.render(mid + up * 3.0);
                    let at = [p.0, q.0, r.0].map(|p| self.offset.render(p));
                    m.tri(at[0], at[1], at[2], c.into(), toward);
                }
            }
            row += 1;
        }
    }

    /// Low heaps of bigger stones on the line where the gravel ends, near each other in places.
    fn heaps(&self, m: &mut FlatMesh, side: f64, (a, b): (Ring, Ring)) {
        let ds = b.0 - a.0;
        let (id, r) = (self.seg.id.0, ring_no(a.0, b.0));
        let own = 3000 + 400 * u64::from(side > 0.0);
        let (p, _) = self.beside(a.0, side, 1.6);
        let chance = self.look.edge.heaps * 0.5 * ds * (1.0 + 0.8 * uneven(4, p, 3.0));
        if unit(id, r, own) > chance {
            return;
        }
        let t = unit(id, r, own + 1);
        let (s, sh) = (a.0 + ds * t, between(&a.2, &b.2, t));
        // (Until 2026-12-26 0.02 ± 0.16; the first 0.12 to 0.20, the others 0.05 to 0.12 and 0.17 to
        // 0.34 away. The user: "too big", "closer inward", "a tad less spread"; their pick C.)
        let past = -0.12 + 0.09 * jitter(id, r, own + 2) as f64;
        let n = 3 + (3.0 * unit(id, r, own + 3)) as u64;
        for k in 0..n {
            let u = |j: u64| unit(id, r, own + 10 + k * 20 + j);
            let size = if k == 0 {
                0.08 + 0.035 * u(0)
            } else {
                0.045 + 0.035 * u(0)
            };
            let round = std::f64::consts::TAU * (k as f64 / n as f64 + 0.15 * u(1));
            let away = if k == 0 { 0.0 } else { 0.10 + 0.10 * u(2) };
            let (s, past) = (s + away * 1.5 * round.sin(), past + away * round.cos());
            if !self.seg.contains(s) || self.taken(s, side, sh.out + past) {
                continue;
            }
            let Some((p, up)) = self.seat(s, side, &sh, past, 1.2 * size) else {
                continue;
            };
            self.lump(m, s, p, up, size, (r, own + 10 + k * 20 + 3));
        }
    }

    /// A bigger stone, set a little into the ground: five sides and a crooked flat top.
    fn lump(&self, m: &mut FlatMesh, s: f64, p: DVec3, up: DVec3, size: f64, no: (u64, u64)) {
        let u = |j: u64| unit(self.seg.id.0, no.0, no.1 + j);
        let ahead = self.seg.eval(s).tangent;
        let right = ahead.cross(up).normalize_or_zero();
        let ahead = up.cross(right);
        let turn = std::f64::consts::TAU * u(0);
        let long = 1.0 + 0.45 * u(1);
        let tall = size * (0.75 + 0.45 * u(2));
        let ring = |high: f64, wide: f64, first: u64| -> [DVec3; 5] {
            std::array::from_fn(|i| {
                let a = turn + std::f64::consts::TAU * i as f64 / 5.0;
                let w = size * wide * (0.82 + 0.36 * u(first + i as u64));
                let (x, z) = (a.cos() * w * long, a.sin() * w);
                p + right * (x * turn.cos() - z * turn.sin())
                    + ahead * (x * turn.sin() + z * turn.cos())
                    + up * (high + 0.2 * size * (u(first + i as u64) - 0.5))
            })
        };
        let (low, top) = (ring(-0.3 * size, 1.0, 3), ring(tall, 0.62, 8));
        let shade = 0.95 + 0.2 * jitter(self.seg.id.0, no.0, no.1 + 13);
        let c = linear(self.look.color) * shade;
        let r = |p: DVec3| self.offset.render(p);
        let middle = r(p + up * (0.3 * tall));
        let mut face = |a: Vec3, b: Vec3, d: Vec3, n: u64| {
            let mid = (a + b + d) / 3.0;
            let c = c * (1.0 + 0.1 * jitter(self.seg.id.0, no.0, no.1 + 14 + n));
            m.tri(a, b, d, c.into(), mid + (mid - middle) * 100.0);
        };
        for i in 0..5 {
            let j = (i + 1) % 5;
            face(r(low[i]), r(low[j]), r(top[j]), 0);
            face(r(low[i]), r(top[j]), r(top[i]), 1);
        }
        for i in 1..4 {
            face(r(top[0]), r(top[i]), r(top[i + 1]), 2);
        }
    }

    /// Dirt that lies up against the shoulder, higher here and lower there.
    fn drift(&self, m: &mut FlatMesh, side: f64, (a, b): (Ring, Ring)) {
        // Four points across: in the gravel, where the dirt meets it, its back, and its end.
        let ring = |(s, t, sh): &Ring| -> Option<([DVec3; 4], LinearRgba)> {
            let (p, up) = self.beside(*s, side, sh.out);
            let high = self.look.edge.sunk * (1.0 + 0.85 * uneven(5, p, 1.7));
            let far = sh.out + 0.42 + 0.2 * uneven(6, p, 1.2);
            let left = ((t - 0.35) / 0.65).clamp(0.0, 1.0);
            if self.taken(*s, side, far) {
                return None;
            }
            let (end, _, g) = self
                .lie(*s, side, far)
                .or_else(|| self.lie(*s, side, sh.out + 0.12))?;
            let c = self.dirt(end, &g);
            let on = |up_it: f64| sh.foot.lerp(sh.top, up_it.clamp(0.0, 0.9));
            let end = end - up * 0.02;
            let back = on(high * 0.45).lerp(end, 0.45) + up * 0.03;
            let whole = [
                on(high + 0.15) - up * 0.05,
                on(high) + up * 0.005,
                back,
                end,
            ];
            let gone = up * (0.25 * (1.0 - left));
            Some((whole.map(|p| p - gone), c))
        };
        let (Some((p, c0)), Some((q, c1))) = (ring(&a), ring(&b)) else {
            return;
        };
        let (id, r) = (self.seg.id.0, ring_no(a.0, b.0));
        let own = 4000 + 40 * u64::from(side > 0.0);
        let up = level_basis(self.seg.eval(a.0).tangent).1;
        let gravel = linear(self.look.color);
        for k in 0..3usize {
            let at = [p[k], p[k + 1], q[k + 1], q[k]].map(|p| self.offset.render(p));
            let toward = (at[0] + at[1] + at[2] + at[3]) / 4.0 + up.as_vec3() * 3.0;
            for (n, t) in [[0, 1, 2], [0, 2, 3]].into_iter().enumerate() {
                let no = own + (k * 2 + n) as u64;
                // Some of the gravel's grey where the two meet, the ground's own colour below.
                let grey = [0.35, 0.18, 0.0][k] * unit(id, r, no + 10) as f32;
                let c = mix(mix(c0, c1, 0.5), gravel, grey);
                let c = c * (1.0 + 0.07 * jitter(id, r, no + 20));
                m.tri(at[t[0]], at[t[1]], at[t[2]], c.into(), toward);
            }
        }
    }
}

/// A ring of the bed on one side: its arc length, how much of the bed is left, the shoulder.
type Ring = (f64, f64, Shoulder);

/// The number everything between two rings is drawn by lot from (where the bed runs out they
/// are nearer each other).
fn ring_no(a: f64, b: f64) -> u64 {
    if b - a > 0.3 {
        (a * 2.0).round() as u64
    } else {
        (1 << 32) + (a * 8.0).round() as u64
    }
}

fn between(a: &Shoulder, b: &Shoulder, t: f64) -> Shoulder {
    Shoulder {
        top: a.top.lerp(b.top, t),
        foot: a.foot.lerp(b.foot, t),
        out: a.out + (b.out - a.out) * t,
        wide: a.wide + (b.wide - a.wide) * t,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use bevy::mesh::VertexAttributeValues;
    use minecart_gen::density::segment_timbered;
    use minecart_gen::track::{PlanParams, Planner, Track};

    use super::super::ballast::{bed_factor, build_ballast};
    use super::*;

    /// How far over the ground the lowest corner of anything loose may be, metres.
    const IN_THE_AIR: f64 = 0.025;

    /// Every way, and the two that are shown together.
    fn tried() -> Vec<(&'static str, BedEdge)> {
        let both = "frayed+sunk";
        let ways = WAYS.iter().map(|w| (w.0, w.2));
        ways.chain([(both, BedEdge::named(both).unwrap())])
            .collect()
    }

    #[derive(Default)]
    struct Count {
        metres: f64,
        triangles: usize,
        loose: usize,
        /// Of them where the bed runs out.
        at_ends: usize,
        /// The worst: how far over the ground, and where.
        air: (f64, f64, f64),
        /// The highest corner beyond the foot, under the rails.
        high: f64,
    }

    impl Count {
        fn say(&self) -> String {
            format!(
                "{:3.0} triangles a metre over {:.0} m, {} things loose ({} at the ends), the worst {:.3} m over \
                 the ground ({:.1} m, {:.2} out), highest {:.2}",
                self.triangles as f64 / self.metres,
                self.metres,
                self.loose,
                self.at_ends,
                self.air.0,
                self.air.1,
                self.air.2,
                self.high
            )
        }
    }

    /// What lies beyond the bed's own shoulder: each thing by itself (triangles that share a
    /// corner), its lowest corner against the ground as it is drawn.
    /// `left`: how much of the bed there is at a metre (1 but where it runs out).
    fn look_at(
        mesh: &Mesh,
        edge: &Edge,
        (lo, hi): (f64, f64),
        left: &dyn Fn(f64) -> f64,
        c: &mut Count,
    ) {
        let (seg, g) = (edge.seg, edge.ground);
        let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            return;
        };
        c.metres += hi - lo;
        c.triangles += pos.len() / 3;
        let key = |p: &[f32; 3]| p.map(|v| (v * 1e4).round() as i64);
        let mut names: HashMap<[i64; 3], usize> = HashMap::new();
        let mut root: Vec<usize> = Vec::new();
        fn top(root: &mut [usize], mut i: usize) -> usize {
            while root[i] != i {
                root[i] = root[root[i]];
                i = root[i];
            }
            i
        }
        for t in pos.as_chunks::<3>().0 {
            let ids = t.each_ref().map(|p| {
                *names.entry(key(p)).or_insert_with(|| {
                    root.push(root.len());
                    root.len() - 1
                })
            });
            for id in &ids[1..] {
                let (a, b) = (top(&mut root, ids[0]), top(&mut root, *id));
                root[a] = b;
            }
        }
        // The bed itself is the biggest thing there is.
        let mut sizes: HashMap<usize, usize> = HashMap::new();
        for id in names.values() {
            *sizes.entry(top(&mut root, *id)).or_default() += 1;
        }
        let bed = sizes.iter().max_by_key(|s| *s.1).map(|s| *s.0);
        // (Metre along, out, over the ground, under the rails) of the lowest corner of each.
        let mut lowest: HashMap<usize, (f64, f64, f64, f64)> = HashMap::new();
        for (k, id) in &names {
            let p = DVec3::from(k.map(|v| v as f64 * 1e-4));
            let near = (seg.samples.iter())
                .min_by(|a, b| {
                    let d = |s: &&minecart_gen::track::Sample| s.frame.pos.distance_squared(p);
                    d(a).total_cmp(&d(b))
                })
                .unwrap();
            let (right, up) = level_basis(near.frame.tangent);
            let rel = p - near.frame.pos;
            let (x, y) = (rel.dot(right), rel.dot(up));
            if x.abs() > 1.3 {
                c.high = c.high.max(y);
            }
            // On the ground, or on the bed's own side.
            let side = x.signum();
            let look = edge.look;
            // (The bed is drawn straight from ring to ring, half a metre apart from `lo` on.)
            let s = near.s + rel.dot(near.frame.tangent);
            let a = lo + ((s - lo).max(0.0) / 0.5).floor() * 0.5;
            let b = (a + 0.5).min(hi).max(a + 1e-3);
            let t = ((s - a) / (b - a)).clamp(0.0, 1.0);
            let (foot_a, foot_b) = (edge.foot(a, side, 1.0), edge.foot(b.min(hi), side, 1.0));
            let out = foot_a.0 + (foot_b.0 - foot_a.0) * t;
            let deep = foot_a.1 + (foot_b.1 - foot_a.1) * t;
            let f = &near.frame;
            let corner = f.right * (side * look.top_half_width) - f.up * look.top_below_rail;
            let foot = right * (side * out) + up * deep;
            let down = (x.abs() - look.top_half_width) / (out - look.top_half_width);
            let t = left(s.clamp(lo, hi));
            let over = if t < 1.0 {
                // Where it runs out: the ground, or the bed where that is higher.
                let ground = g.at(p, up).map_or(f64::NEG_INFINITY, |s| y + s.over);
                let wide = look.top_half_width * edge.narrow(s, side, t);
                let (out, deep) = edge.foot(s, side, t);
                let high = -look.top_below_rail - (1.0 - t) * look.taper_drop;
                let down = ((x.abs() - wide) / (out - wide)).max(0.0);
                let bed = high + edge.rough(p, t) + (deep - high) * down;
                y - if down < 1.0 { ground.max(bed) } else { ground }
            } else if down < 1.0 {
                y - corner.lerp(foot, down.max(0.0)).dot(up)
            } else {
                g.at(p, up).map_or(f64::INFINITY, |s| -s.over)
            };
            let e = lowest
                .entry(top(&mut root, *id))
                .or_insert((near.s, x, over, y));
            if over < e.2 {
                *e = (near.s, x, over, y);
            }
        }
        for (id, (s, x, over, _)) in lowest {
            let end = left(s.clamp(lo, hi)) < 1.0 && Some(id) != bed;
            if x.abs() <= 1.35 && !end {
                continue;
            }
            c.loose += 1;
            c.at_ends += usize::from(end);
            if over > c.air.0 {
                c.air = (over, s, x);
            }
        }
    }

    /// What laying the bed of each real chunk of 1.5 km of track takes, on one thread:
    /// `cargo test -p minecart --bin minecart bench_beds -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn bench_beds() {
        let seed = 3;
        let mut track = Track::new();
        let mut planner = Planner::new(seed, PlanParams::default());
        planner.plan_to(&mut track, 1500.0);
        let space = *planner.space();
        let density = DensityParams::default();
        let field = DensityField::new_with_space(&track, seed, density, space.params);
        let opens = Opens::new(&space, Some(&field.carve.halls));
        let offset = WorldOffset(DVec3::ZERO);
        // What the game pays where the rock changes while another thread still reads it.
        let t = std::time::Instant::now();
        std::hint::black_box(field.clone());
        println!(
            "a copy of the rock's field: {:.3} ms",
            t.elapsed().as_secs_f64() * 1e3
        );
        for (name, edge) in &tried() {
            let look = BallastLook {
                edge: *edge,
                ..BallastLook::default()
            };
            let (mut all, mut handed) = (Vec::new(), Vec::new());
            let mut parts = 0.0;
            for seg in track.segments().filter(|g| !segment_timbered(g)) {
                let joints = BedJoints::of(&track, seg);
                for chunk in super::super::track::chunks_of(seg) {
                    let samples = &seg.samples[chunk.first..=chunk.last];
                    let ends = (samples[0].s, samples[samples.len() - 1].s);
                    let sibs = Siblings::around(&track, seg, ends.0, ends.1);
                    // The best of three: what the work takes, not what the PC does beside it.
                    let best = (0..3).map(|_| {
                        let t = std::time::Instant::now();
                        std::hint::black_box(bed(
                            seg,
                            samples,
                            sibs.as_ref(),
                            Some(&field),
                            &opens,
                            &look,
                            &density,
                            joints,
                            &offset,
                        ));
                        t.elapsed().as_secs_f64() * 1e3
                    });
                    all.push(best.fold(f64::INFINITY, f64::min));
                    let t = std::time::Instant::now();
                    std::hint::black_box(Order::new(
                        seg,
                        (chunk.first, chunk.last),
                        sibs.as_ref(),
                        Some(&field),
                        &space,
                        &look,
                        &density,
                        joints,
                        &offset,
                    ));
                    handed.push(t.elapsed().as_secs_f64() * 1e3);
                    let (lo, hi) = around(samples);
                    let t = std::time::Instant::now();
                    std::hint::black_box(field.part(lo, hi));
                    parts += t.elapsed().as_secs_f64() * 1e3;
                }
            }
            handed.sort_by(f64::total_cmp);
            all.sort_by(f64::total_cmp);
            let n = all.len();
            println!(
                "{name:<11}: {n} chunks, {:.2} ms on average, half under {:.2}, the worst {:.2}; \
                 handed over in {:.2} on average ({:.2} of it the rock), {:.2} at the worst",
                all.iter().sum::<f64>() / n as f64,
                all[n / 2],
                all[n - 1],
                handed.iter().sum::<f64>() / n as f64,
                parts / n as f64,
                handed[n - 1]
            );
        }
    }

    /// Every way to end the gravel, beside the bedded pieces of a mine: nothing loose hangs in
    /// the air over the dirt as it is drawn, nothing beyond the foot stands as high as the ties;
    /// and what each costs.
    fn ways_lie_on_the_ground(seed: u64) {
        let mut track = Track::new();
        let mut planner = Planner::new(seed, PlanParams::default());
        planner.plan_to(&mut track, 500.0);
        let space = *planner.space();
        let density = DensityParams::default();
        let field = DensityField::new_with_space(&track, seed, density, space.params);
        let opens = Opens::new(&space, Some(&field.carve.halls));
        let offset = WorldOffset(DVec3::ZERO);
        let mut wrong = Vec::new();
        for (name, edge) in &tried() {
            let look = BallastLook {
                edge: *edge,
                ..BallastLook::default()
            };
            let mut c = Count {
                high: f64::NEG_INFINITY,
                ..Default::default()
            };
            let mut took = 0.0;
            for seg in track.segments().filter(|g| !segment_timbered(g)).take(6) {
                let joints = BedJoints::of(&track, seg);
                let sibs = Siblings::of(&track, seg);
                for samples in seg.samples.chunks(65).filter(|s| s.len() > 4) {
                    let t = std::time::Instant::now();
                    let wide = DVec3::splat(3.5);
                    let (a, b) = (samples[0].frame.pos, samples[samples.len() - 1].frame.pos);
                    let near = field.field_between(a.min(b) - wide, a.max(b) + wide);
                    let g = Drawn::new(near, density.cell_size, |p| field.to_grid(p));
                    let mesh = build_ballast_on(
                        seg,
                        samples,
                        sibs.as_ref(),
                        &look,
                        &opens,
                        &density,
                        joints,
                        &g,
                        &offset,
                    );
                    took += t.elapsed().as_secs_f64() * 1e3;
                    let ends = (samples[0].s, samples[samples.len() - 1].s);
                    let edge = Edge {
                        seg,
                        look: &look,
                        siblings: None,
                        ground: &g,
                        drop: 0.0,
                        offset: &offset,
                    };
                    let left = |s: f64| bed_factor(seg, s, &opens, joints).unwrap_or(0.0);
                    look_at(&mesh, &edge, ends, &left, &mut c);
                }
            }
            println!(
                "seed {seed}, {name:<7}: {:.2} ms a metre, {}",
                took / c.metres,
                c.say()
            );
            assert!(c.metres > 100.0);
            if !edge.is_today() && (c.air.0 > IN_THE_AIR || c.high > -0.1) {
                wrong.push(*name);
            }
        }
        assert!(
            wrong.is_empty(),
            "in the air, or higher than the ties: {wrong:?}"
        );
    }

    #[test]
    fn ways_lie_on_the_ground_3() {
        ways_lie_on_the_ground(3);
    }

    #[test]
    fn ways_lie_on_the_ground_18() {
        ways_lie_on_the_ground(18);
    }

    /// The same on the rock of a place of the new mine (digging it takes a while, so by hand:
    /// `cargo test -p minecart --bin minecart new_mine_too -- --ignored --nocapture`).
    #[test]
    #[ignore]
    fn ways_lie_on_the_ground_of_the_new_mine_too() {
        use minecart_gen::mine::rock::{Digging, Look, Rock, CELL};
        use minecart_gen::mine::{Places, Ride, Settings, NAMED};
        let n = NAMED.iter().find(|n| n.name == "chasm").unwrap();
        let places = Places::new(n.seed);
        let dug = places.dig(n.id, &Settings::default());
        let routes = dug.routes(n.over).unwrap();
        let ride = Ride::new(dug, &routes).unwrap();
        let look = Look::of(n.seed, n.id);
        let rock = Rock::new(&places, &ride.dug, &Digging::default(), look);
        let space = Planner::new(1, PlanParams::default());
        let (space, density) = (*space.space(), DensityParams::default());
        let offset = WorldOffset(DVec3::ZERO);
        let dress = ride.dress(&rock);
        let mut wrong = Vec::new();
        for (name, edge) in &tried() {
            let look = BallastLook {
                edge: *edge,
                ..BallastLook::default()
            };
            let mut c = Count {
                high: f64::NEG_INFINITY,
                ..Default::default()
            };
            let runs = dress.iter().enumerate();
            for (line, (a, b)) in runs.flat_map(|(n, d)| d.gravel.iter().map(move |g| (n, *g))) {
                let samples = rock.ways[line].even(a, b, 0.0);
                let seg = super::super::place::segment(line as u64, samples, &[], false);
                let g = Drawn::new(&rock, CELL, |p| p);
                let joints = BedJoints {
                    start: a > 0.0,
                    end: b < rock.ways[line].len(),
                };
                let opens = Opens::plain(&space);
                let ends = (seg.samples[0].s, seg.samples[seg.samples.len() - 1].s);
                let mesh = build_ballast_on(
                    &seg,
                    &seg.samples,
                    None,
                    &look,
                    &opens,
                    &density,
                    joints,
                    &g,
                    &offset,
                );
                let edge = Edge {
                    seg: &seg,
                    look: &look,
                    siblings: None,
                    ground: &g,
                    drop: 0.0,
                    offset: &offset,
                };
                let left = |s: f64| bed_factor(&seg, s, &opens, joints).unwrap_or(0.0);
                look_at(&mesh, &edge, ends, &left, &mut c);
            }
            println!("the chasm, {name:<7}: {}", c.say());
            if !edge.is_today() && (c.air.0 > IN_THE_AIR || c.high > -0.1) {
                wrong.push(*name);
            }
        }
        assert!(
            wrong.is_empty(),
            "in the air, or higher than the ties: {wrong:?}"
        );
    }

    /// How far the ruled foot of `today` hangs over the dirt as it is drawn (a count, not a
    /// limit: it is the bed the user has until they choose).
    #[test]
    #[ignore]
    fn how_far_todays_foot_hangs() {
        for seed in [3u64, 7, 18] {
            let mut track = Track::new();
            let mut planner = Planner::new(seed, PlanParams::default());
            planner.plan_to(&mut track, 1500.0);
            let density = DensityParams::default();
            let field = DensityField::new_with_space(&track, seed, density, planner.space().params);
            let look = BallastLook::default();
            let (mut n, mut over, mut worst) = (0, 0, (0.0f64, 0.0));
            for seg in track
                .segments()
                .filter(|g| !segment_timbered(g) && g.len() > 12.0)
            {
                let mut s = seg.s_start() + 4.0;
                while s < seg.s_end() - 4.0 {
                    let f = seg.eval(s);
                    let (right, up) = level_basis(f.tangent);
                    for side in [-1.0, 1.0] {
                        let deep = -look.foot_below_rail - FOOT_SINK;
                        let p = f.pos + right * (side * look.foot_half_width) + up * deep;
                        let near = field.field_between(p, p);
                        let g = Drawn::new(near, density.cell_size, |p| field.to_grid(p));
                        let hangs = g.at(p, up).map_or(f64::NAN, |g| -g.over);
                        n += 1;
                        over += usize::from(hangs > 0.02);
                        if hangs > worst.0 {
                            worst = (hangs, s);
                        }
                    }
                    s += 0.5;
                }
            }
            println!(
                "seed {seed}: {over} of {n} spots hang, the worst {:.2} m at {:.1} m",
                worst.0, worst.1
            );
        }
    }

    /// The foot wanders on over a joint: the pieces on both sides put it in the same place.
    #[test]
    fn the_foot_goes_on_over_a_joint() {
        let mut track = Track::new();
        Planner::new(18, PlanParams::default()).plan_to(&mut track, 600.0);
        let look = BallastLook {
            edge: BedEdge::named("frayed").unwrap(),
            ..BallastLook::default()
        };
        let (offset, ground) = (WorldOffset(DVec3::ZERO), Plane([0.4; 3]));
        let mut feet = Vec::new();
        for seg in track.segments() {
            let Some(parent) = seg.parent.and_then(|p| track.segment_by_id(p)) else {
                continue;
            };
            let foot = |seg: &Segment, s: f64, side: f64| {
                let edge = Edge {
                    seg,
                    look: &look,
                    siblings: None,
                    ground: &ground,
                    drop: 0.0,
                    offset: &offset,
                };
                edge.foot(s, side, 1.0).0
            };
            for side in [-1.0, 1.0] {
                let a = foot(parent, parent.s_end(), side);
                let b = foot(seg, seg.s_start(), side);
                assert!((a - b).abs() < 1e-3, "{a} and {b} at {:.1}", seg.s_start());
                feet.push(a);
            }
        }
        let (lo, hi) = (feet.iter()).fold((9.0f64, 0.0f64), |f, x| (f.0.min(*x), f.1.max(*x)));
        assert!(hi - lo > 0.15, "it does not wander: {lo:.2} to {hi:.2}");
    }

    /// `today` is the bed as it was, to the last corner, whatever the ground.
    #[test]
    fn today_is_untouched() {
        assert_eq!(BedEdge::named("today"), Some(BedEdge::TODAY));
        assert_eq!(BedEdge::named("nonsense"), None);
        let both = BedEdge::named("frayed+sunk").unwrap();
        assert!(both.scatter > 0.0 && both.sunk > 0.0 && both.heaps == 0.0);
        struct Never;
        impl Ground for Never {
            fn at(&self, _: DVec3, _: DVec3) -> Option<Spot> {
                panic!("today's bed does not ask")
            }
            fn colour(&self, _: DVec3, _: DVec3) -> [f32; 3] {
                panic!("today's bed does not ask")
            }
        }
        let mut track = Track::new();
        let mut planner = Planner::new(18, PlanParams::default());
        planner.plan_to(&mut track, 200.0);
        let space = *planner.space();
        let seg = track.segments().find(|g| !segment_timbered(g)).unwrap();
        let look = BallastLook {
            edge: BedEdge::TODAY,
            ..BallastLook::default()
        };
        let offset = WorldOffset(DVec3::ZERO);
        let (opens, density) = (Opens::plain(&space), DensityParams::default());
        let joints = BedJoints::of(&track, seg);
        let all = &seg.samples;
        let a = build_ballast(seg, all, None, &look, &opens, &density, joints, &offset);
        let b = build_ballast_on(
            seg, all, None, &look, &opens, &density, joints, &Never, &offset,
        );
        assert_eq!(a.count_vertices(), b.count_vertices());
        assert!(a.count_vertices() > 1000);
    }
}
