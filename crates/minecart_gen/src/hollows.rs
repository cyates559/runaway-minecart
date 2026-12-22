//! The hollows of the one world (round W2, user 2026-12-20): rock or air at any point from the
//! seed and the place alone, with no track and no history.
//!
//! **One formula** (the user: "a formula where a cave could turn into a chasm following rules
//! that allow tracks to be placed (mostly?) everywhere"). Every hollow is a **ribbon** of air:
//! it lies along a surface that winds and tilts through the rock (where one noise is zero), it
//! has a thin dimension across that surface and a wide dimension along it (a band of a second,
//! slower noise), and both change as it goes. The Field Guide's words describe one thing:
//!
//! - narrow both ways: a **cave**;
//! - wide and lying flat: a **cavern**;
//! - wide and standing on edge: a **chasm**.
//!
//! **Tame by one rule**: the thin dimension is capped by the ribbon's own tilt, so that
//! wherever a track is in it, a floor is within a trestle's reach or a wall within a
//! bracket's (DECISIONS 2026-12-20: 16 m and 6.5 m). Lying flat it is at most
//! [`HollowParams::tall`] floor to roof, on edge at most [`HollowParams::wide`] wall to wall.
//!
//! The exception is the **sited caverns**: rare big irregular rooms at places picked by the
//! seed on a jittered lattice, whose middle is out of every support's reach; the track layout
//! knows where they are and routes through them on purpose.
//!
//! How hollow the world is changes slowly from region to region round
//! [`HollowParams::amount`], the one dial.
//!
//! [`Region::sd`] is in metres, positive in rock and negative in air, and is at most a rough
//! distance: good enough to skip deep rock when a chunk is sampled, not a true distance field.
//! `examples/hollows.rs` draws and measures all of this.
//!
//! Bevy-free (SPEC §14). Nothing in the game reads this yet.

use glam::DVec3;

use crate::noise::gradient_noise;
use crate::rng::{fnv1a, hash3, mix64, Rng};

const P_SHEET: u64 = fnv1a("ribbon sheet");
const P_BAND: u64 = fnv1a("ribbon band");
const P_WIDTH: u64 = fnv1a("ribbon width");
const P_THIN: u64 = fnv1a("ribbon thin");
const P_PLACE: u64 = fnv1a("ribbon place");
const P_AMOUNT: u64 = fnv1a("hollow amount");
const P_PILLAR: u64 = fnv1a("ribbon pillar");
const P_SITE: u64 = fnv1a("cavern site");
const P_SITE_WARP: u64 = fnv1a("cavern site warp");

/// "No hollow anywhere near": a distance no reach asks past.
const FAR: f64 = 60.0;

/// The wavelength of the band a ribbon spreads in, metres.
const BAND_WAVE: f64 = 330.0;

/// What a point of air is called, by the shape of the ribbon there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Cave,
    Cavern,
    Chasm,
    Sited,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Cave, Kind::Cavern, Kind::Chasm, Kind::Sited];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Cave => "cave",
            Kind::Cavern => "cavern",
            Kind::Chasm => "chasm",
            Kind::Sited => "sited cavern",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HollowParams {
    /// The dial: how hollow the world is, 0 solid rock, 1 hollow nearly everywhere. The
    /// middle of what the regions vary round.
    pub amount: f64,
    /// How far a region's amount strays from the dial, and the size of a region, metres.
    pub amount_spread: f64,
    pub amount_wave: f64,
    /// The size of one system of hollows within a region, metres.
    pub place_wave: f64,
    /// The wavelength of the surface a ribbon lies along, metres: how tightly it winds.
    pub sheet_wave: f64,
    /// Over 1 the surfaces lie flatter (more caverns), under 1 they stand up (more chasms).
    pub flatness: f64,
    /// The same for the line a cave follows along its surface: over 1 the caves run flatter.
    pub cave_flatness: f64,
    /// The thin dimension's cap: floor to roof where the ribbon lies flat, wall to wall where
    /// it stands on edge. From the reaches: a trestle's 16 m and the cart's headroom; twice a
    /// bracket's 6.5 m.
    pub tall: f64,
    pub wide: f64,
    /// The least the thin dimension is (a cave's bore), metres.
    pub thin_least: f64,
    /// The widest a ribbon spreads along its surface, metres, and how much of the ribbons'
    /// length is spread wide rather than a cave (0 all caves, 1 all wide).
    pub spread: f64,
    pub spread_share: f64,
    /// A ribbon pinches shut where its surface's noise is flatter than this (in units of one
    /// per wavelength; a typical slope is 1.2). Lower joins more, but lets a ribbon swell
    /// past its cap near a flat spot.
    pub pinch: f64,
    /// How far past a system's edge its caves run on, as a share of the world like `amount`:
    /// 0 none (every system on its own), 0.3 joins most neighbours.
    pub link: f64,
    /// The spacing of the rock pillars left standing in a wide ribbon, about.
    pub pillars: f64,
    /// Sited caverns: the lattice's cell seen from above and its layer height, the chance a
    /// cell holds one, and a lobe's radii (across least and most, up least and most).
    pub site_cell: f64,
    pub site_layer: f64,
    pub site_fill: f64,
    pub site_across: (f64, f64),
    pub site_up: (f64, f64),
    /// The ribbons lean: metres they fall for a metre along x and along z (0, 0: none, as
    /// approved). A trial of W2's second look: with the lean set to the fall of the track's
    /// levels, a ribbon that lies flat lies along a level.
    pub lean: (f64, f64),
}

impl Default for HollowParams {
    fn default() -> Self {
        Self::some()
    }
}

impl HollowParams {
    /// The middle setting, varying by region from nearly solid to a labyrinth.
    pub fn some() -> Self {
        Self {
            amount: 0.55,
            amount_spread: 0.30,
            amount_wave: 1300.0,
            place_wave: 380.0,
            sheet_wave: 95.0,
            flatness: 1.5,
            cave_flatness: 1.0,
            tall: 18.0,
            wide: 12.0,
            thin_least: 4.5,
            spread: 150.0,
            spread_share: 0.45,
            link: 0.3,
            pinch: 0.45,
            pillars: 36.0,
            site_cell: 520.0,
            site_layer: 160.0,
            site_fill: 0.32,
            site_across: (30.0, 60.0),
            site_up: (18.0, 32.0),
            lean: (0.0, 0.0),
        }
    }

    /// The dial turned down: mostly rock.
    pub fn few() -> Self {
        Self {
            amount: 0.35,
            site_fill: 0.2,
            ..Self::some()
        }
    }

    /// The dial turned up: rarely far from a hollow.
    pub fn many() -> Self {
        Self {
            amount: 0.75,
            site_fill: 0.45,
            ..Self::some()
        }
    }

    /// The same amount everywhere (no regions), for comparing settings.
    pub fn even(self) -> Self {
        Self {
            amount_spread: 0.0,
            ..self
        }
    }

    /// The same with the ribbons spread wide along most of their length: fewer caves, more
    /// and longer caverns and chasms (W2's second look: more air for the track to find).
    pub fn wide(self) -> Self {
        Self {
            spread_share: 0.8,
            ..self
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        match name {
            "few" => Some(Self::few()),
            "some" => Some(Self::some()),
            "many" => Some(Self::many()),
            "some-wide" => Some(Self::some().wide()),
            "many-wide" => Some(Self::many().wide()),
            _ => None,
        }
    }
}

/// A slow noise in about [-0.6, 0.6] lets hollows exist where it is over this.
fn gate(share: f64) -> f64 {
    0.42 - 0.84 * share.clamp(0.0, 1.0)
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// One lobe of a sited cavern: an ellipsoid with a level floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lobe {
    pub centre: DVec3,
    /// Radii along x, up, along z.
    pub radii: DVec3,
}

/// A sited cavern: two to four lobes run together, with one level floor.
#[derive(Clone, Debug, PartialEq)]
pub struct Site {
    pub id: u64,
    pub cell: [i64; 3],
    pub lobes: Vec<Lobe>,
    pub floor: f64,
    /// A box that holds all of it.
    pub lo: DVec3,
    pub hi: DVec3,
}

impl Site {
    pub fn centre(&self) -> DVec3 {
        (self.lo + self.hi) * 0.5
    }
}

/// The hollows of a seed. Cheap to make; ask a [`Region`] for points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hollows {
    pub seed: u64,
    pub params: HollowParams,
}

impl Hollows {
    pub fn new(seed: u64, params: HollowParams) -> Self {
        Self { seed, params }
    }

    fn key(&self, purpose: u64) -> u64 {
        hash3(self.seed, 0, purpose)
    }

    /// The sited cavern of a lattice cell, if the cell holds one. From the seed and the cell
    /// alone; a site stays inside its own cell, so no two overlap.
    pub fn site_in_cell(&self, cell: [i64; 3]) -> Option<Site> {
        let p = &self.params;
        let id = mix64(
            (cell[0] as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                ^ (cell[1] as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
                ^ (cell[2] as u64).wrapping_mul(0x1656_67B1_9E37_79F9),
        );
        let mut rng = Rng::new(self.seed, id, P_SITE);
        if !rng.chance(p.site_fill) {
            return None;
        }
        let n = 2 + rng.below(3) as usize;
        let reach = p.site_across.1 * 2.2;
        let origin = DVec3::new(
            cell[0] as f64 * p.site_cell,
            cell[1] as f64 * p.site_layer,
            cell[2] as f64 * p.site_cell,
        );
        let room = (p.site_cell - 2.0 * reach).max(0.0);
        let rise = (p.site_layer - 2.5 * p.site_up.1 - 10.0).max(0.0);
        let mid = origin
            + DVec3::new(
                reach + rng.unit() * room,
                1.5 * p.site_up.1 + 5.0 + rng.unit() * rise,
                reach + rng.unit() * room,
            );
        let mut lobes: Vec<Lobe> = Vec::with_capacity(n);
        let mut at = mid;
        let mut yaw = rng.range(0.0, std::f64::consts::TAU);
        for i in 0..n {
            let across = rng.range(p.site_across.0, p.site_across.1);
            let along = rng.range(p.site_across.0, p.site_across.1);
            let up = rng.range(p.site_up.0, p.site_up.1);
            if i > 0 {
                // The next lobe overlaps the last by about half, in a wandering line.
                yaw += rng.range(-1.1, 1.1);
                let step = 0.55 * (across + lobes[i - 1].radii.x);
                at += DVec3::new(yaw.cos(), 0.0, yaw.sin()) * step;
                at.x = at.x.clamp(mid.x - reach * 0.5, mid.x + reach * 0.5);
                at.z = at.z.clamp(mid.z - reach * 0.5, mid.z + reach * 0.5);
            }
            lobes.push(Lobe {
                centre: at,
                radii: DVec3::new(across, up, along),
            });
        }
        let floor = mid.y - 0.45 * p.site_up.0;
        let mut lo = DVec3::splat(f64::INFINITY);
        let mut hi = DVec3::splat(f64::NEG_INFINITY);
        for l in &lobes {
            lo = lo.min(l.centre - l.radii - DVec3::splat(8.0));
            hi = hi.max(l.centre + l.radii + DVec3::splat(8.0));
        }
        lo.y = lo.y.max(floor - 2.0);
        Some(Site {
            id,
            cell,
            lobes,
            floor,
            lo,
            hi,
        })
    }

    /// Every sited cavern that reaches into the box.
    pub fn sites_in(&self, lo: DVec3, hi: DVec3) -> Vec<Site> {
        let p = &self.params;
        let c = |v: f64, size: f64| (v / size).floor() as i64;
        // A site may poke a little past its own cell.
        let (a, b) = (lo - DVec3::splat(40.0), hi + DVec3::splat(40.0));
        let mut out = Vec::new();
        for i in c(a.x, p.site_cell)..=c(b.x, p.site_cell) {
            for j in c(a.y, p.site_layer)..=c(b.y, p.site_layer) {
                for k in c(a.z, p.site_cell)..=c(b.z, p.site_cell) {
                    if let Some(s) = self.site_in_cell([i, j, k]) {
                        if s.lo.cmple(hi).all() && s.hi.cmpge(lo).all() {
                            out.push(s);
                        }
                    }
                }
            }
        }
        out
    }

    /// The hollows of a box of the world, ready to be asked point by point.
    pub fn region(&self, lo: DVec3, hi: DVec3) -> Region {
        Region {
            hollows: *self,
            // Every site a point of the box can feel (`Region::sited_sd` looks `FAR` past a
            // site's box), so a point's answer does not depend on the box it was asked through.
            sites: self.sites_in(lo - DVec3::splat(FAR + 1.0), hi + DVec3::splat(FAR + 1.0)),
            lo,
            hi,
        }
    }

    /// How hollow the world is round `p`: the dial, moved by the region.
    pub fn amount_at(&self, p: DVec3) -> f64 {
        let h = &self.params;
        if h.amount_spread == 0.0 {
            return h.amount;
        }
        let n = gradient_noise(self.key(P_AMOUNT), p / h.amount_wave);
        (h.amount + h.amount_spread * (n / 0.5).clamp(-1.0, 1.0)).clamp(0.0, 1.0)
    }

    /// How far inside a system of hollows `p` is, 0 outside and 1 well inside: the gate the
    /// ribbons open by, moved `deeper` into the system (0 its very edge; the gate's noise
    /// is in about -0.6 to 0.6). The third layer opens the tracks' caves by it, so that a
    /// region's amount is one dial for both (`crate::grown`).
    pub fn system_at(&self, p: DVec3, deeper: f64) -> f64 {
        let h = &self.params;
        let p = DVec3::new(p.x, p.y + h.lean.0 * p.x + h.lean.1 * p.z, p.z);
        let thr = gate(self.amount_at(p)) + deeper;
        let m = gradient_noise(self.key(P_PLACE), p / h.place_wave);
        smooth(thr - 0.08, thr + 0.06, m)
    }

    /// The slow noise whose zero surface a ribbon spreads along; a cave runs where this and
    /// the sheet's noise are both zero.
    fn band(&self, p: DVec3) -> f64 {
        let q = DVec3::new(p.x, p.y * self.params.cave_flatness, p.z);
        gradient_noise(self.key(P_BAND), q / BAND_WAVE + DVec3::splat(31.7))
    }

    fn sheet(&self, p: DVec3) -> f64 {
        let h = &self.params;
        gradient_noise(
            self.key(P_SHEET),
            p * DVec3::new(1.0, h.flatness, 1.0) / h.sheet_wave,
        )
    }

    /// The way a cave runs at `p` (a unit vector, pointing down or level): along the line
    /// where the sheet's noise and the band's keep their values.
    pub fn cave_way(&self, p: DVec3) -> DVec3 {
        let e = 1.0;
        let grad = |f: &dyn Fn(DVec3) -> f64| {
            DVec3::new(
                f(p + DVec3::X * e) - f(p - DVec3::X * e),
                f(p + DVec3::Y * e) - f(p - DVec3::Y * e),
                f(p + DVec3::Z * e) - f(p - DVec3::Z * e),
            )
        };
        let t = grad(&|q| self.sheet(q)).cross(grad(&|q| self.band(q)));
        let t = t.normalize_or_zero();
        if t.y > 0.0 {
            -t
        } else {
            t
        }
    }

    /// The ribbons: metres into the rock (positive) or the air (negative), roughly, and what
    /// the ribbon is called there.
    pub fn ribbon_sd(&self, p: DVec3) -> (f64, Kind) {
        let h = &self.params;
        let p = DVec3::new(p.x, p.y + h.lean.0 * p.x + h.lean.1 * p.z, p.z);
        let thr = gate(self.amount_at(p));
        let m = gradient_noise(self.key(P_PLACE), p / h.place_wave);
        // The caves run on past the edge of a system of hollows, as far as this lower gate:
        // they are what joins one system to the next.
        let thr_link = thr - h.link;
        if m < thr_link - 0.08 {
            // The gate's slope is under 2 per wavelength, so no hollow is nearer than this.
            return (((thr_link - m) * h.place_wave * 0.4).min(FAR), Kind::Cave);
        }
        // The surface the ribbon lies along, and how far `p` is from it: the noise over its
        // own slope.
        let ks = self.key(P_SHEET);
        let stretch = DVec3::new(1.0, h.flatness, 1.0);
        let q = p * stretch / h.sheet_wave;
        let e = 1.2;
        let a = gradient_noise(ks, q);
        let g = DVec3::new(
            gradient_noise(ks, q + DVec3::X * (e / h.sheet_wave)) - a,
            gradient_noise(ks, q + DVec3::Y * (e * h.flatness / h.sheet_wave)) - a,
            gradient_noise(ks, q + DVec3::Z * (e / h.sheet_wave)) - a,
        ) / e;
        let slope = g.length();
        // Where the noise is nearly flat the surface is a blob, not a sheet: pinched shut.
        let least = h.pinch / h.sheet_wave;
        let across = a.abs() / slope.max(least) + (least - slope).max(0.0) * h.sheet_wave * 14.0;
        if across > FAR {
            return (FAR, Kind::Cave);
        }
        // The tilt: 1 lying flat, 0 on edge. The cap on the thin dimension follows it, so a
        // floor or a wall is always in reach: `tall` up and down or `wide` across, whichever
        // lets the ribbon be thicker, with a tenth to spare.
        let flat = if slope > 1e-9 {
            (g.y / slope).abs()
        } else {
            1.0
        };
        let edge = (1.0 - flat * flat).sqrt();
        let cap = 0.9 * (h.tall * flat).max(h.wide * edge);
        let t = 0.5 + 0.9 * gradient_noise(self.key(P_THIN), p / 75.0);
        let full = h.thin_least + (cap - h.thin_least).max(0.0) * t.clamp(0.0, 1.0);
        // Inside a system the ribbon is as thick and spreads as wide as it likes; outside,
        // only a cave of the least bore is left, and that pinches shut at the lower gate.
        let open = smooth(thr - 0.08, thr + 0.06, m);
        let link = smooth(thr_link - 0.08, thr_link + 0.04, m);
        let thin = (h.thin_least + (full - h.thin_least) * open) * link;
        // The band along the surface: a cave where it is as narrow as the ribbon is thin,
        // a cavern or a chasm where it spreads.
        let w = 0.5 + gradient_noise(self.key(P_WIDTH), p / 240.0);
        let wide = smooth(1.0 - h.spread_share - 0.15, 1.0 - h.spread_share + 0.2, w);
        let half_band = 0.5 * (thin + (h.spread - thin).max(0.0) * wide * wide * open);
        let band_wave = BAND_WAVE;
        let b = self.band(p);
        let along = b.abs() * band_wave / 1.2 - half_band;
        let ex = across - 0.5 * thin + (1.0 - link) * 2.0;
        let mut d = if ex > 0.0 && along > 0.0 {
            ex.hypot(along)
        } else {
            ex.max(along)
        };
        let kind = if half_band < thin * 0.9 {
            Kind::Cave
        } else if flat >= std::f64::consts::FRAC_1_SQRT_2 {
            Kind::Cavern
        } else {
            Kind::Chasm
        };
        // Pillars of rock left standing where the ribbon is spread wide.
        if kind != Kind::Cave && d < 0.0 {
            let pil = gradient_noise(
                self.key(P_PILLAR),
                DVec3::new(p.x, p.y * 0.25, p.z) / h.pillars,
            );
            d = d.max((pil - 0.46) * h.pillars * 0.6);
        }
        (d.min(FAR), kind)
    }
}

/// The hollows of one box of the world.
#[derive(Clone, Debug)]
pub struct Region {
    pub hollows: Hollows,
    pub sites: Vec<Site>,
    pub lo: DVec3,
    pub hi: DVec3,
}

impl Region {
    /// The sited caverns' part of the field.
    pub fn sited_sd(&self, p: DVec3) -> f64 {
        let mut best = FAR;
        for s in &self.sites {
            if p.cmplt(s.lo - DVec3::splat(FAR)).any() || p.cmpgt(s.hi + DVec3::splat(FAR)).any() {
                continue;
            }
            let key = self.hollows.key(P_SITE_WARP) ^ s.id;
            let warp = 5.0 * gradient_noise(key, p / 24.0) + 2.0 * gradient_noise(key, p / 9.0);
            let mut d = FAR;
            for l in &s.lobes {
                let q = (p - l.centre) / l.radii;
                let least = l.radii.x.min(l.radii.y).min(l.radii.z);
                d = d.min((q.length() - 1.0) * least);
            }
            // The level floor: never warped.
            let d = (d + warp).max(s.floor - p.y);
            best = best.min(d);
        }
        best
    }

    /// Metres to the nearest air (positive, in rock) or into it (negative), roughly, and the
    /// kind of hollow that is nearest.
    pub fn sd(&self, p: DVec3) -> (f64, Kind) {
        let ribbon = self.hollows.ribbon_sd(p);
        let sited = self.sited_sd(p);
        if sited < ribbon.0 {
            (sited, Kind::Sited)
        } else {
            ribbon
        }
    }

    /// The same without the sited caverns: the tame hollows alone.
    pub fn tame_sd(&self, p: DVec3) -> (f64, Kind) {
        self.hollows.ribbon_sd(p)
    }

    /// What is at a point: the kind of hollow, or `None` in rock.
    pub fn at(&self, p: DVec3) -> Option<Kind> {
        let (d, k) = self.sd(p);
        (d < 0.0).then_some(k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(n: usize) -> Vec<DVec3> {
        let mut rng = Rng::new(9, 9, 9);
        (0..n)
            .map(|_| {
                DVec3::new(
                    rng.range(-900.0, 900.0),
                    rng.range(-1500.0, 0.0),
                    rng.range(-900.0, 900.0),
                )
            })
            .collect()
    }

    /// The same point gives the same answer whatever box it was asked through.
    #[test]
    fn a_point_is_the_same_from_any_region() {
        let h = Hollows::new(5, HollowParams::many());
        let wide = h.region(DVec3::new(-1000.0, -1600.0, -1000.0), DVec3::splat(1000.0));
        for p in points(4000) {
            let near = h.region(p - DVec3::splat(FAR), p + DVec3::splat(FAR));
            assert_eq!(wide.sd(p), near.sd(p), "at {p}");
        }
    }

    /// Every setting has every kind, and more air the further the dial is turned.
    #[test]
    fn the_dial_turns_and_every_kind_is_there() {
        let pts = points(120_000);
        let mut last = 0usize;
        for params in [
            HollowParams::few(),
            HollowParams::some(),
            HollowParams::many(),
        ] {
            let h = Hollows::new(3, params.even());
            let r = h.region(DVec3::new(-1000.0, -1600.0, -1000.0), DVec3::splat(1000.0));
            let mut count = [0usize; 4];
            for &p in &pts {
                if let Some(k) = r.at(p) {
                    count[Kind::ALL.iter().position(|x| *x == k).unwrap()] += 1;
                }
            }
            for (i, k) in Kind::ALL.iter().enumerate() {
                assert!(count[i] > 0, "no {} at amount {}", k.name(), params.amount);
            }
            let air: usize = count.iter().sum();
            assert!(
                air > last,
                "no more air at amount {}: {air} after {last}",
                params.amount
            );
            assert!(air * 5 < pts.len(), "more than a fifth of the world is air");
            last = air;
        }
    }

    /// The one rule: wherever a cart fits in a ribbon (3 m of air over it), rock is within a
    /// trestle's 16 m under it or a bracket's 6.5 m beside it, but for a few spots in a
    /// hundred where two ribbons meet (the tool counts those as gaps a bridge spans).
    #[test]
    fn a_floor_or_a_wall_is_in_reach_in_a_ribbon() {
        let h = Hollows::new(11, HollowParams::many());
        let rock = |q: DVec3| h.ribbon_sd(q).0 >= 0.0;
        let (mut seen, mut held) = (0, 0);
        for p in points(150_000) {
            if rock(p) || (1..=3).any(|i| rock(p + DVec3::Y * i as f64)) {
                continue;
            }
            seen += 1;
            let floor = (1..=16).any(|i| rock(p - DVec3::Y * i as f64));
            let wall = (0..16).any(|a| {
                let a = a as f64 * std::f64::consts::FRAC_PI_8;
                let dir = DVec3::new(a.cos(), 0.0, a.sin());
                (1..=13).any(|i| rock(p + dir * i as f64 * 0.5))
            });
            if floor || wall {
                held += 1;
            }
        }
        assert!(seen > 500, "too few to judge: {seen}");
        assert!(held * 100 >= seen * 97, "held {held} of {seen}");
    }
}
