//! Whether a way is free: inside the place, out of its middle, and clear of itself, of the
//! doors and of every line laid.

use super::*;

/// How far inside a shaft's ring a line may come, metres.
const SHY: f64 = 5.0;
/// How wide the strip along a chasm's wall is that track may run in, metres.
const SHELF: f64 = 10.0;
/// How much of a line's heading may point along the chasm where it goes over (a cosine), and
/// how much must where it runs by the wall.
const OVER_IT: f64 = 0.5;
const BY_WALL: f64 = 0.9;
/// The lines laid so far, found by where they are seen from above.
pub(super) struct Net {
    o: [f64; 2],
    grid: Vec<Vec<(u16, u32)>>,
}

const CELLS: usize = 96;
const CELL: f64 = 6.0;
impl Net {
    pub(super) fn new(c: DVec3) -> Self {
        let half = 0.5 * CELLS as f64 * CELL;
        Net {
            o: [c.x - half, c.z - half],
            grid: vec![Vec::new(); CELLS * CELLS],
        }
    }
    fn cell(&self, p: DVec3) -> Option<(usize, usize)> {
        let (a, b) = ((p.x - self.o[0]) / CELL, (p.z - self.o[1]) / CELL);
        let ok = |v: f64| v >= 1.0 && v < CELLS as f64 - 1.0;
        (ok(a) && ok(b)).then_some((a as usize, b as usize))
    }
    pub(super) fn add(&mut self, line: usize, way: &[Laid]) {
        for (i, w) in way.iter().enumerate() {
            if let Some((a, b)) = self.cell(w.at) {
                self.grid[b * CELLS + a].push((line as u16, i as u32));
            }
        }
    }
    /// Whether anything laid near `p` satisfies `f`.
    pub(super) fn any(&self, p: DVec3, mut f: impl FnMut(usize, usize) -> bool) -> bool {
        let Some((a, b)) = self.cell(p) else {
            return false;
        };
        (b - 1..=b + 1).any(|b| {
            (a - 1..=a + 1).any(|a| {
                self.grid[b * CELLS + a]
                    .iter()
                    .any(|&(l, i)| f(l as usize, i as usize))
            })
        })
    }
}

impl Work<'_> {
    /// Whether a spot of a line of this length keeps inside the place, nearer to its wall by the
    /// line's own doors.
    pub(super) fn within(&self, w: &Spot, len: f64, from: End, to: End, ease: f64) -> bool {
        let near_wall = |end: End, along: f64| match end {
            End::Door(d) => along < if self.doors[d].graze { 140.0 } else { 60.0 },
            _ => false,
        };
        if near_wall(from, w.s) || near_wall(to, len - w.s) {
            self.places.inside(self.cell, w.p) > -0.8
        } else {
            self.places.room(self.cell, w.p) > -ease
        }
    }

    /// Whether a way keeps inside the place and clear of itself, of the doors' own metres and
    /// of every line laid. `ease` is taken off what it must keep.
    pub(super) fn clear(
        &self,
        spots: &[Spot],
        len: f64,
        from: &Pose,
        to: &Pose,
        ease: f64,
    ) -> bool {
        if self.strict && !self.open_middle(spots) {
            return false;
        }
        if !spots
            .iter()
            .all(|w| self.within(w, len, from.end, to.end, ease))
        {
            return false;
        }
        // Itself: over or under with room.
        let skip = (25.0 / STEP) as usize;
        let near = NEAR - ease;
        for i in 0..spots.len() {
            let mut j = i + skip;
            while j < spots.len() {
                let d = len2(spots[i].p.x - spots[j].p.x, spots[i].p.z - spots[j].p.z);
                if d < near {
                    if spots[i].p.y - spots[j].p.y < OVER - ease {
                        return false;
                    }
                    j += 1;
                } else {
                    j += (((d - near) / STEP) as usize).max(1);
                }
            }
        }
        let own = |end: &Pose, l: usize, s: f64| matches!(end.end, End::On(m, t) if m == l && (t - s).abs() < PARTING);
        for w in spots {
            let near = self.bed.map_or(near, |b| b.near(w.p, near));
            let hit = self.net.any(w.p, |l, i| {
                let o = &self.lines[l].way[i];
                len2(w.p.x - o.at.x, w.p.z - o.at.z) < near
                    && (w.p.y - o.at.y).abs() < OVER - ease
                    && !(w.s < PARTING && own(from, l, o.s))
                    && !(len - w.s < PARTING && own(to, l, o.s))
            });
            if hit {
                return false;
            }
        }
        // The first metres behind the other doors.
        for (i, d) in self.doors.iter().enumerate() {
            if from.end == End::Door(i) || to.end == End::Door(i) {
                continue;
            }
            let side = if d.lower == self.cell.id { 1.0 } else { -1.0 };
            let (a, b) = (d.at, d.along(side * STUB));
            let ab = [b.x - a.x, b.z - a.z];
            let l2 = ab[0] * ab[0] + ab[1] * ab[1];
            for w in spots {
                let t = (((w.p.x - a.x) * ab[0] + (w.p.z - a.z) * ab[1]) / l2).clamp(0.0, 1.0);
                let q = a + (b - a) * t;
                if len2(w.p.x - q.x, w.p.z - q.z) < near && (w.p.y - q.y).abs() < OVER - ease {
                    return false;
                }
            }
        }
        true
    }

    /// Whether a way leaves the middle of the hole free, which is what makes it a shaft or a
    /// chasm to look at: everything in a shaft winds along its wall; in a chasm a line runs
    /// along one of the walls, or straight over from one to the other.
    pub(super) fn open_middle(&self, spots: &[Spot]) -> bool {
        let h = &self.heart;
        let (d, ring) = (dir(h.psi), self.ring().1.wide * self.flat);
        spots.windows(2).all(|w| {
            let (p, q) = (w[0].p, w[1].p);
            if (p.y - h.c.y).abs() > h.h {
                return true;
            }
            let (x, z) = (p.x - h.c.x, p.z - h.c.z);
            match self.kind {
                Kind::Shaft => len2(x, z) > ring - SHY,
                Kind::Chasm => {
                    let (u, v) = (x * d[0] + z * d[1], (z * d[0] - x * d[1]).abs());
                    if u.abs() > h.a || v > h.b {
                        return true;
                    }
                    let (x, z) = (q.x - p.x, q.z - p.z);
                    let along = (x * d[0] + z * d[1]).abs() / len2(x, z).max(1e-9);
                    along < OVER_IT || (v > h.b - SHELF && along > BY_WALL)
                }
                _ => true,
            }
        })
    }
}
