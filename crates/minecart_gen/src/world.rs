//! The world comes first (R10.5, user 2026-12-18): halls are fixed, level rooms at places that
//! depend on the seed and the place alone, whether or not a track ever reaches them. The planner
//! aims the track at them; the density field carves them; the dressing asks the world what is
//! around each metre of track.
//!
//! **Hall sites** sit on a jittered lattice: space is cut into cells (`cell` metres square seen
//! from above, `layer` metres tall), each cell draws at most one candidate hall from
//! `hash(seed, cell)`, and a candidate that would stand within `pad` of a candidate of higher
//! rank in a neighbouring cell is dropped. So any region can be asked for its halls without
//! planning a metre of track, and the answer never depends on the order of asking.
//!
//! Bevy-free (SPEC §14).

use glam::DVec3;

use crate::rng::{fnv1a, mix64, Rng};

const PURPOSE_SITE: u64 = fnv1a("hall site");

/// Roofed (a cavern) or open to the sky (the same room with the roof off).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HallKind {
    Roofed,
    Open,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldParams {
    /// Off: no halls anywhere (plain tunnel).
    pub enabled: bool,
    /// Cell size seen from above, and the height of a layer of cells, metres.
    pub cell: f64,
    pub layer: f64,
    /// The chance that a cell draws a candidate hall.
    pub fill: f64,
    /// Shares of halls that are open to the sky, and that are great halls.
    pub open_share: f64,
    pub great_share: f64,
    /// A large candidate is crowded out by its neighbours more often than a small one (and an
    /// open one by whatever stands in its column of sky), so candidates are drawn great or
    /// open this many times as often as the shares say; a test holds the shares of the halls
    /// that stay to the decided ones.
    pub open_boost: f64,
    pub great_boost: f64,
    /// Length, width and inside height of an ordinary hall, metres.
    pub len: (f64, f64),
    pub width: (f64, f64),
    pub height: (f64, f64),
    /// The same for a great hall.
    pub great_len: (f64, f64),
    pub great_width: (f64, f64),
    pub great_height: (f64, f64),
    /// Rock kept between two halls, metres.
    pub pad: f64,
    /// An open hall's walls reach this far over its floor, and nothing but sky is above it
    /// for `sky_column` metres.
    pub rim: f64,
    pub sky_column: f64,
    /// No hall stands within this distance (seen from above) of the start of the run.
    pub start_clear: f64,
}

impl Default for WorldParams {
    fn default() -> Self {
        Self {
            enabled: true,
            cell: 400.0,
            layer: 90.0,
            fill: 0.8,
            open_share: 1.0 / 8.0,
            great_share: 1.0 / 6.0,
            open_boost: 1.33,
            great_boost: 1.12,
            len: (80.0, 160.0),
            width: (20.0, 40.0),
            height: (15.0, 40.0),
            great_len: (150.0, 250.0),
            great_width: (60.0, 100.0),
            great_height: (30.0, 50.0),
            pad: 12.0,
            rim: 45.0,
            sky_column: 200.0,
            start_clear: 350.0,
        }
    }
}

/// A hall: a level room. `centre` is the middle of its floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hall {
    pub id: u64,
    pub cell: [i64; 3],
    pub kind: HallKind,
    pub great: bool,
    pub centre: DVec3,
    pub half_len: f64,
    pub half_width: f64,
    /// Floor to roof (roofed), floor to rim (open).
    pub height: f64,
    /// Heading of the long axis seen from above, radians (0 = +X, towards +Z positive).
    pub yaw: f64,
    /// Rank among overlapping candidates: the higher stays.
    rank: u64,
}

impl Hall {
    pub fn floor(&self) -> f64 {
        self.centre.y
    }

    pub fn roof(&self) -> f64 {
        self.centre.y + self.height
    }

    /// Unit vectors of the long axis and across it, level.
    pub fn axes(&self) -> (DVec3, DVec3) {
        let (s, c) = self.yaw.sin_cos();
        (DVec3::new(c, 0.0, s), DVec3::new(-s, 0.0, c))
    }

    /// `p` in the hall's frame: along the long axis, up from the floor, across.
    pub fn local(&self, p: DVec3) -> DVec3 {
        let (a, b) = self.axes();
        let d = p - self.centre;
        DVec3::new(d.dot(a), d.y, d.dot(b))
    }

    /// The four floor corners, in order round the hall.
    pub fn corners(&self) -> [DVec3; 4] {
        let (a, b) = self.axes();
        let (l, w) = (a * self.half_len, b * self.half_width);
        [
            self.centre + l + w,
            self.centre - l + w,
            self.centre - l - w,
            self.centre + l - w,
        ]
    }

    /// Signed distance to the hall's box (negative inside), metres. An open hall has no roof:
    /// its box runs up `sky` metres over the floor.
    pub fn sd_box(&self, p: DVec3, sky: f64) -> f64 {
        let q = self.local(p);
        let top = match self.kind {
            HallKind::Roofed => self.height,
            HallKind::Open => sky,
        };
        let dx = q.x.abs() - self.half_len;
        let dz = q.z.abs() - self.half_width;
        let dy = (q.y - top).max(-q.y);
        let outside = DVec3::new(dx.max(0.0), dy.max(0.0), dz.max(0.0)).length();
        outside + dx.max(dy).max(dz).min(0.0)
    }

    /// Radius of the circle round the hall seen from above.
    pub fn radius(&self) -> f64 {
        self.half_len.hypot(self.half_width)
    }
}

/// The halls of a seed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct World {
    seed: u64,
    pub params: WorldParams,
}

fn cell_id(c: [i64; 3]) -> u64 {
    let mut h = 0x057A_B1E5_u64;
    for v in c {
        h = mix64(h ^ (v as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    }
    h
}

impl World {
    pub fn new(seed: u64, params: WorldParams) -> Self {
        Self { seed, params }
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn cell_of(&self, p: DVec3) -> [i64; 3] {
        let pr = &self.params;
        [
            (p.x / pr.cell).floor() as i64,
            (p.y / pr.layer).floor() as i64,
            (p.z / pr.cell).floor() as i64,
        ]
    }

    /// The cell's candidate, before the neighbours have their say.
    fn candidate(&self, c: [i64; 3]) -> Option<Hall> {
        let pr = &self.params;
        if !pr.enabled {
            return None;
        }
        let id = cell_id(c);
        let mut rng = Rng::new(self.seed, id, PURPOSE_SITE);
        if !rng.chance(pr.fill) {
            return None;
        }
        let great = rng.chance(pr.great_share * pr.great_boost);
        let kind = if rng.chance(pr.open_share * pr.open_boost) {
            HallKind::Open
        } else {
            HallKind::Roofed
        };
        let (len, width, height) = if great {
            (pr.great_len, pr.great_width, pr.great_height)
        } else {
            (pr.len, pr.width, pr.height)
        };
        let half_len = 0.5 * rng.range(len.0, len.1);
        let half_width = 0.5 * rng.range(width.0, width.1);
        let height = match kind {
            HallKind::Roofed => rng.range(height.0, height.1),
            HallKind::Open => pr.rim,
        };
        let centre = DVec3::new(
            (c[0] as f64 + rng.unit()) * pr.cell,
            (c[1] as f64 + rng.unit()) * pr.layer,
            (c[2] as f64 + rng.unit()) * pr.cell,
        );
        let yaw = rng.range(0.0, std::f64::consts::PI);
        let rank = rng.next_u64();
        if centre.x.hypot(centre.z) < pr.start_clear + half_len.hypot(half_width)
            && centre.y > -pr.sky_column
            && centre.y < pr.sky_column
        {
            return None;
        }
        Some(Hall {
            id: mix64(self.seed ^ id),
            cell: c,
            kind,
            great,
            centre,
            half_len,
            half_width,
            height,
            yaw,
            rank,
        })
    }

    /// Would the two stand within `pad` of each other? Circles seen from above, intervals in
    /// height; an open hall's interval includes its column of sky.
    fn crowd(&self, a: &Hall, b: &Hall) -> bool {
        let pr = &self.params;
        let top = |h: &Hall| match h.kind {
            HallKind::Roofed => h.roof(),
            HallKind::Open => h.floor() + pr.sky_column,
        };
        let d = (a.centre - b.centre) * DVec3::new(1.0, 0.0, 1.0);
        d.length() < a.radius() + b.radius() + pr.pad
            && a.floor() < top(b) + pr.pad
            && b.floor() < top(a) + pr.pad
    }

    /// How many cells away a crowding candidate can be: sideways, below and above.
    fn reach(&self) -> (i64, i64, i64) {
        let pr = &self.params;
        let r = 0.5 * pr.great_len.1.hypot(pr.great_width.1);
        let side = ((2.0 * r + pr.pad) / pr.cell).ceil() as i64 + 1;
        let tall = pr.great_height.1.max(pr.height.1).max(pr.rim) + pr.pad;
        let up = (tall / pr.layer).ceil() as i64 + 1;
        let sky = ((pr.sky_column + pr.pad) / pr.layer).ceil() as i64 + 1;
        (side, sky.max(up), sky.max(up))
    }

    /// The hall of a cell, if it has one.
    pub fn hall_in_cell(&self, c: [i64; 3]) -> Option<Hall> {
        let a = self.candidate(c)?;
        let (side, down, up) = self.reach();
        for dx in -side..=side {
            for dy in -down..=up {
                for dz in -side..=side {
                    if dx == 0 && dy == 0 && dz == 0 {
                        continue;
                    }
                    let Some(b) = self.candidate([c[0] + dx, c[1] + dy, c[2] + dz]) else {
                        continue;
                    };
                    if b.rank > a.rank && self.crowd(&a, &b) {
                        return None;
                    }
                }
            }
        }
        Some(a)
    }

    /// Every hall whose cell lies in the box `lo..hi` (grown by the largest hall, so a hall
    /// reaching into the box from a cell outside it is included), in cell order.
    pub fn halls_in(&self, lo: DVec3, hi: DVec3) -> Vec<Hall> {
        let pr = &self.params;
        let r = 0.5 * pr.great_len.1.hypot(pr.great_width.1);
        let tall = pr.great_height.1.max(pr.height.1).max(pr.rim);
        let c0 = self.cell_of(lo - DVec3::new(r, tall, r));
        let c1 = self.cell_of(hi + DVec3::new(r, 0.0, r));
        let mut out = Vec::new();
        for x in c0[0]..=c1[0] {
            for y in c0[1]..=c1[1] {
                for z in c0[2]..=c1[2] {
                    if let Some(h) = self.hall_in_cell([x, y, z]) {
                        out.push(h);
                    }
                }
            }
        }
        out
    }

    /// A hash of the halls in a box (the same for every route through the seed).
    pub fn hash_in(&self, lo: DVec3, hi: DVec3) -> u64 {
        self.halls_in(lo, hi).iter().fold(0x4A11u64, |h, hall| {
            let mut h = mix64(h ^ hall.id);
            for v in [
                hall.centre.x,
                hall.centre.y,
                hall.centre.z,
                hall.half_len,
                hall.half_width,
                hall.height,
                hall.yaw,
            ] {
                h = mix64(h ^ v.to_bits());
            }
            h
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halls_come_from_the_seed_and_the_place_alone() {
        let w = World::new(7, WorldParams::default());
        let (lo, hi) = (
            DVec3::new(-900.0, -1200.0, -900.0),
            DVec3::new(900.0, 0.0, 900.0),
        );
        let all = w.halls_in(lo, hi);
        assert!(all.len() > 20, "only {} halls", all.len());
        // Asked cell by cell, in another order, from a smaller box: the same halls.
        for h in all.iter().rev() {
            assert_eq!(w.hall_in_cell(h.cell), Some(*h));
        }
        let part = w.halls_in(
            DVec3::new(0.0, -600.0, 0.0),
            DVec3::new(300.0, -300.0, 300.0),
        );
        for h in &part {
            assert!(all.contains(h));
        }
        assert_eq!(w.hash_in(lo, hi), World::new(7, w.params).hash_in(lo, hi));
        assert_ne!(w.hash_in(lo, hi), World::new(8, w.params).hash_in(lo, hi));
    }

    #[test]
    fn no_two_halls_crowd_each_other() {
        for seed in 1..=6 {
            let w = World::new(seed, WorldParams::default());
            let halls = w.halls_in(
                DVec3::new(-1200.0, -1500.0, -1200.0),
                DVec3::new(1200.0, 0.0, 1200.0),
            );
            for (i, a) in halls.iter().enumerate() {
                for b in &halls[i + 1..] {
                    assert!(!w.crowd(a, b), "seed {seed}: {a:?} crowds {b:?}");
                }
            }
        }
    }

    #[test]
    fn sizes_and_shares_are_the_decided_ones() {
        let w = World::new(3, WorldParams::default());
        let halls = w.halls_in(
            DVec3::new(-3000.0, -3000.0, -3000.0),
            DVec3::new(3000.0, 0.0, 3000.0),
        );
        let n = halls.len() as f64;
        let open = halls.iter().filter(|h| h.kind == HallKind::Open).count() as f64;
        let great = halls.iter().filter(|h| h.great).count() as f64;
        println!("{n} halls, open {:.3}, great {:.3}", open / n, great / n);
        assert!(n > 500.0);
        assert!(
            (open / n - 1.0 / 8.0).abs() < 0.015,
            "open share {:.3}",
            open / n
        );
        assert!(
            (great / n - 1.0 / 6.0).abs() < 0.015,
            "great share {:.3}",
            great / n
        );
        for h in &halls {
            let (l, wd) = (2.0 * h.half_len, 2.0 * h.half_width);
            if h.great {
                assert!((150.0..=250.0).contains(&l) && (60.0..=100.0).contains(&wd));
            } else {
                assert!((80.0..=160.0).contains(&l) && (20.0..=40.0).contains(&wd));
            }
        }
    }
}
