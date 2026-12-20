//! The hollows of the one world (round W2, user 2026-12-20): rock or air at any point from the
//! seed and the place alone, with no track and no history.
//!
//! Four kinds, in the Field Guide's words:
//!
//! - **Caves**: winding passages a few metres across, in regions (labyrinths that need not
//!   all connect). Where two noise surfaces cross is a curve; the passage is the tube round it.
//! - **Caverns**: low wide rooms, one sheet of them per layer of the world. Floor to roof is
//!   never more than [`HollowParams::cavern_height`], so a floor is always within a trestle's
//!   reach of any track in one.
//! - **Chasms**: deep cracks, narrow and tall, along the zero line of a noise seen from above.
//!   Never wider than [`HollowParams::chasm_width`], so a wall is always within a bracket's
//!   reach.
//! - **Sited caverns**: the rare big irregular rooms, at places picked by the seed on a
//!   jittered lattice (the pattern of `world.rs`). These are the "wild" part: their middle is
//!   out of every support's reach, and the track layout routes through them on purpose.
//!
//! The first three are **tame**: any straight track through them is within some support's
//! reach (DECISIONS 2026-12-20: a floor within 16 m, a wall within 6.5 m, or a gap of 36 m at
//! most). `examples/hollows.rs` measures that.
//!
//! [`Region::sd`] is in metres, positive in rock and negative in air, and is at most a rough
//! distance: good enough to skip deep rock when a chunk is sampled, not a true distance field.
//!
//! Bevy-free (SPEC §14). Nothing in the game reads this yet.

use glam::DVec3;

use crate::noise::gradient_noise;
use crate::rng::{fnv1a, hash3, mix64, Rng};

const P_CAVE_A: u64 = fnv1a("cave a");
const P_CAVE_B: u64 = fnv1a("cave b");
const P_CAVE_R: u64 = fnv1a("cave radius");
const P_CAVE_M: u64 = fnv1a("cave region");
const P_CAVERN_Y: u64 = fnv1a("cavern height");
const P_CAVERN_T: u64 = fnv1a("cavern room");
const P_CAVERN_ROOF: u64 = fnv1a("cavern roof");
const P_CHASM_LINE: u64 = fnv1a("chasm line");
const P_CHASM_M: u64 = fnv1a("chasm place");
const P_CHASM_D: u64 = fnv1a("chasm depth");
const P_SITE: u64 = fnv1a("cavern site");
const P_SITE_WARP: u64 = fnv1a("cavern site warp");

/// "No hollow of this kind anywhere near": a distance no reach asks past.
const FAR: f64 = 60.0;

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
    /// How much of the world has caves, caverns and chasms: 0 none, 1 nearly everywhere. Each
    /// is the share of a slow noise that lets the kind exist.
    pub caves: f64,
    pub caverns: f64,
    pub chasms: f64,
    /// A cave's radius, metres (least, most), and the wavelength of its winding.
    pub cave_radius: (f64, f64),
    pub cave_wave: f64,
    /// The size of a region of caves, metres.
    pub cave_region: f64,
    /// The tallest a cavern is, floor to roof, and the size of a room seen from above.
    pub cavern_height: f64,
    pub cavern_wave: f64,
    /// The spacing of the rock pillars left standing in a cavern, about.
    pub cavern_pillars: f64,
    /// One sheet of caverns per layer this tall.
    pub cavern_layer: f64,
    /// The widest a chasm is, the wavelength of its line, its depth (least, most), and the
    /// height of the band of the world each set of chasms lives in.
    pub chasm_width: f64,
    pub chasm_wave: f64,
    pub chasm_depth: (f64, f64),
    pub chasm_band: f64,
    /// Sited caverns: the lattice's cell seen from above and its layer height, the chance a
    /// cell holds one, and a lobe's radii (across least and most, up least and most).
    pub site_cell: f64,
    pub site_layer: f64,
    pub site_fill: f64,
    pub site_across: (f64, f64),
    pub site_up: (f64, f64),
}

impl Default for HollowParams {
    fn default() -> Self {
        Self::some()
    }
}

impl HollowParams {
    /// The middle setting.
    pub fn some() -> Self {
        Self {
            caves: 0.40,
            caverns: 0.20,
            chasms: 0.30,
            cave_radius: (2.2, 4.5),
            cave_wave: 85.0,
            cave_region: 380.0,
            cavern_height: 14.0,
            cavern_wave: 115.0,
            cavern_pillars: 36.0,
            cavern_layer: 70.0,
            chasm_width: 12.0,
            chasm_wave: 320.0,
            chasm_depth: (45.0, 110.0),
            chasm_band: 180.0,
            site_cell: 520.0,
            site_layer: 160.0,
            site_fill: 0.5,
            site_across: (30.0, 60.0),
            site_up: (18.0, 32.0),
        }
    }

    /// Mostly rock: a hollow is an event.
    pub fn few() -> Self {
        Self {
            caves: 0.22,
            caverns: 0.10,
            chasms: 0.18,
            site_fill: 0.3,
            ..Self::some()
        }
    }

    /// A labyrinth: rarely far from a hollow.
    pub fn many() -> Self {
        Self {
            caves: 0.62,
            caverns: 0.34,
            chasms: 0.44,
            cave_wave: 70.0,
            site_fill: 0.7,
            ..Self::some()
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        match name {
            "few" => Some(Self::few()),
            "some" => Some(Self::some()),
            "many" => Some(Self::many()),
            _ => None,
        }
    }
}

/// A slow noise in about [-0.6, 0.6] lets a kind exist where it is over this.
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

    /// Caves: the tube round the curve where two noises are both zero.
    pub fn cave_sd(&self, p: DVec3) -> f64 {
        let h = &self.params;
        let thr = gate(h.caves);
        let m = gradient_noise(self.key(P_CAVE_M), p / h.cave_region);
        if m < thr - 0.08 {
            // The gate's slope is under 2 per region, so no cave is nearer than this.
            return ((thr - m) * h.cave_region * 0.5).min(FAR);
        }
        let q = DVec3::new(p.x, p.y * 1.3, p.z) / h.cave_wave;
        let a = gradient_noise(self.key(P_CAVE_A), q);
        let b = gradient_noise(self.key(P_CAVE_B), q + DVec3::splat(31.7));
        // A noise of wavelength L changes by about 1.2 per L near its zero.
        let d = (a * a + b * b).sqrt() * h.cave_wave / 1.2;
        let t = 0.5 + 0.9 * gradient_noise(self.key(P_CAVE_R), p / 70.0);
        let r = h.cave_radius.0 + (h.cave_radius.1 - h.cave_radius.0) * t.clamp(0.0, 1.0);
        // A region's caves pinch shut toward its edge.
        let open = smooth(thr - 0.08, thr + 0.06, m);
        (d - r * open + (1.0 - open) * 2.0).min(FAR)
    }

    /// Caverns: per layer one sheet, air between a floor and a roof at most `cavern_height`
    /// apart.
    pub fn cavern_sd(&self, p: DVec3) -> f64 {
        let h = &self.params;
        let layer = (p.y / h.cavern_layer).floor();
        let l = layer as i64 as u64;
        let lift = h.cavern_layer * 0.5 - h.cavern_height - 2.0;
        let flat = DVec3::new(p.x, 0.0, p.z);
        let ky = hash3(self.seed, l, P_CAVERN_Y);
        let kt = hash3(self.seed, l, P_CAVERN_T);
        let thr = gate(h.caverns);
        let m = gradient_noise(kt, flat / h.cavern_wave + DVec3::new(0.0, 0.37, 0.0));
        if m <= thr {
            return ((thr - m) * h.cavern_wave * 0.5 + 1.0).min(FAR);
        }
        let mid = (layer + 0.5) * h.cavern_layer
            + lift * 1.6 * gradient_noise(ky, flat / 330.0 + DVec3::new(0.0, 0.61, 0.0));
        // The walls are steep (full height a little way in), the roof rolls between 60 % and
        // all of the height, the floor is nearly level.
        let tall = h.cavern_height * smooth(thr, thr + 0.07, m);
        let kr = self.key(P_CAVERN_ROOF);
        // The floor rolls a metre or so; the roof between 60 % and all of the height.
        let roll = gradient_noise(kr ^ 1, flat / 21.0 + DVec3::new(0.0, 0.17, 0.0));
        let floor = mid - 0.4 * tall + 1.3 * roll * (tall / h.cavern_height);
        let bump = 0.8 + 0.33 * gradient_noise(kr, p / 34.0);
        let roof = mid + 0.6 * tall * bump.clamp(0.4, 1.0);
        let room = (floor - p.y).max(p.y - roof);
        // Pillars of rock left standing, floor to roof, thicker at both ends than at the waist.
        let pil = gradient_noise(kr ^ l, flat / h.cavern_pillars + DVec3::new(0.0, 0.71, 0.0));
        let u = ((p.y - floor) / (roof - floor).max(1.0)).clamp(0.0, 1.0) * 2.0 - 1.0;
        room.max((pil - 0.44 + 0.13 * u * u) * h.cavern_pillars * 0.6)
    }

    /// Chasms: a crack along the zero line of a noise seen from above, in bands of the world.
    pub fn chasm_sd(&self, p: DVec3) -> f64 {
        let h = &self.params;
        let band = (p.y / h.chasm_band).floor();
        let b = band as i64 as u64;
        let km = hash3(self.seed, b, P_CHASM_M);
        let flat = DVec3::new(p.x, 0.0, p.z);
        let thr = gate(h.chasms);
        let m = gradient_noise(km, flat / 520.0 + DVec3::new(0.0, 0.43, 0.0));
        if m <= thr {
            return ((thr - m) * 260.0 + 1.0).min(FAR);
        }
        let kd = hash3(self.seed, b, P_CHASM_D);
        let t = 0.5 + 0.9 * gradient_noise(kd, flat / 410.0 + DVec3::new(0.0, 0.29, 0.0));
        let depth = h.chasm_depth.0 + (h.chasm_depth.1 - h.chasm_depth.0) * t.clamp(0.0, 1.0);
        let mid = (band + 0.5) * h.chasm_band;
        let up = (p.y - mid) / (depth * 0.5);
        if up.abs() >= 1.0 {
            return ((up.abs() - 1.0) * depth * 0.5 + 0.5).min(FAR);
        }
        // The crack leans a little: the line is read further over the lower the point.
        let kl = hash3(self.seed, b, P_CHASM_LINE);
        let lean = DVec3::new(0.12, 0.0, 0.05) * (p.y - mid);
        let q = (flat + lean) / h.chasm_wave + DVec3::new(0.0, 0.53, 0.0);
        let e = 1.5 / h.chasm_wave;
        let c = gradient_noise(kl, q);
        let gx = gradient_noise(kl, q + DVec3::new(e, 0.0, 0.0)) - c;
        let gz = gradient_noise(kl, q + DVec3::new(0.0, 0.0, e)) - c;
        let slope = (gx * gx + gz * gz).sqrt() / 1.5;
        // Where the noise is nearly flat the line is not a crack but a blob (or two lines
        // crossing): the chasm pinches shut there.
        let least = 0.9 / h.chasm_wave;
        let d = c.abs() / slope.max(least) + (least - slope).max(0.0) * h.chasm_wave * 14.0;
        // Widest in the middle of its depth, a crack at top and bottom; shut toward its ends.
        let open = smooth(thr, thr + 0.1, m);
        let half = 0.5 * h.chasm_width * (0.35 + 0.65 * (1.0 - up * up).sqrt()) * open;
        (d - half + (1.0 - open)).min(FAR)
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
            let warp = 5.0 * gradient_noise(self.hollows.key(P_SITE_WARP) ^ s.id, p / 24.0)
                + 2.0 * gradient_noise(self.hollows.key(P_SITE_WARP) ^ s.id, p / 9.0);
            let mut d = FAR;
            for l in &s.lobes {
                let q = (p - l.centre) / l.radii;
                let least = l.radii.x.min(l.radii.y).min(l.radii.z);
                d = d.min((q.length() - 1.0) * least);
            }
            // The level floor: a little uneven, never warped.
            let d = (d + warp).max(s.floor - p.y);
            best = best.min(d);
        }
        best
    }

    /// Metres to the nearest air (positive, in rock) or into it (negative), roughly, and the
    /// kind of hollow that is nearest.
    pub fn sd(&self, p: DVec3) -> (f64, Kind) {
        let h = &self.hollows;
        let mut best = (h.cave_sd(p), Kind::Cave);
        for (d, k) in [
            (h.cavern_sd(p), Kind::Cavern),
            (h.chasm_sd(p), Kind::Chasm),
            (self.sited_sd(p), Kind::Sited),
        ] {
            if d < best.0 {
                best = (d, k);
            }
        }
        best
    }

    /// The same without the sited caverns: the tame hollows alone.
    pub fn tame_sd(&self, p: DVec3) -> (f64, Kind) {
        let h = &self.hollows;
        let mut best = (h.cave_sd(p), Kind::Cave);
        for (d, k) in [(h.cavern_sd(p), Kind::Cavern), (h.chasm_sd(p), Kind::Chasm)] {
            if d < best.0 {
                best = (d, k);
            }
        }
        best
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

    /// Every setting has every kind, and more of each from few to many.
    #[test]
    fn the_settings_differ_and_hold_every_kind() {
        let pts = points(60_000);
        let mut last = [0usize; 4];
        for params in [
            HollowParams::few(),
            HollowParams::some(),
            HollowParams::many(),
        ] {
            let h = Hollows::new(3, params);
            let r = h.region(DVec3::new(-1000.0, -1600.0, -1000.0), DVec3::splat(1000.0));
            let mut count = [0usize; 4];
            for &p in &pts {
                if let Some(k) = r.at(p) {
                    count[Kind::ALL.iter().position(|x| *x == k).unwrap()] += 1;
                }
            }
            for (i, k) in Kind::ALL.iter().enumerate() {
                assert!(count[i] > 0, "no {} in {params:?}", k.name());
                assert!(
                    count[i] >= last[i],
                    "{} shrank: {count:?} after {last:?}",
                    k.name()
                );
            }
            let air: usize = count.iter().sum();
            assert!(
                air * 4 < pts.len(),
                "more than a quarter of the world is air"
            );
            last = count;
        }
    }

    /// A cavern is never taller than its limit and a chasm never wider, which is what makes
    /// them tame.
    #[test]
    fn caverns_are_low_and_chasms_narrow() {
        let params = HollowParams::many();
        let h = Hollows::new(11, params);
        let mut seen = (0, 0);
        let mut worst = 0;
        for p in points(200_000) {
            if h.cavern_sd(p) < 0.0 {
                seen.0 += 1;
                let up = (1..40).find(|i| h.cavern_sd(p + DVec3::Y * *i as f64) >= 0.0);
                let down = (1..40).find(|i| h.cavern_sd(p - DVec3::Y * *i as f64) >= 0.0);
                let tall = (up.unwrap() + down.unwrap()) as f64;
                assert!(
                    tall <= params.cavern_height + 2.0,
                    "a cavern {tall} m tall at {p}"
                );
            }
            if h.chasm_sd(p) < 0.0 {
                seen.1 += 1;
                // Some way across it, rock is within the width.
                let wall = (1..40)
                    .find(|i| {
                        (0..16).any(|a| {
                            let a = a as f64 * std::f64::consts::FRAC_PI_8;
                            let dir = DVec3::new(a.cos(), 0.0, a.sin());
                            h.chasm_sd(p + dir * *i as f64) >= 0.0
                        })
                    })
                    .unwrap_or(40);
                worst = worst.max(wall);
            }
        }
        assert!(seen.0 > 50 && seen.1 > 20, "too few to judge: {seen:?}");
        // A wall within a bracket's reach (6.5 m) of any point of a chasm.
        assert!(
            worst <= 6,
            "a point of a chasm {worst} m from its nearest wall ({seen:?})"
        );
    }
}
