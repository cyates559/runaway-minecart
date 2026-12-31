//! What a round of the digging takes over from the round before. A place is dug up to six times
//! ([`Rock::new`]), and the supports are looked for each time; much of the rock is the same
//! again. Nothing here says what the rock is like, only what need not be asked twice: with it and
//! without it every corner, every support is the same.

use std::cell::{OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex};

use glam::DVec3;

use super::{bin, choose, dig, mix64, pass, Around, Built, Held, Lie, Pill, Plain, Rock};
use super::{ALONG, BIN, CELL, FINE, GONE, LUMP};
use crate::camera::par_rows;
use crate::hands::by_parts;
use crate::supports::Holding;
use crate::timber::Beam;

/// How far about its own cell of that grid [`Rock::hollow`] reads, in cells: aside, and up or
/// down (a layer's wall reads the grid up to 1.8 m higher or lower).
const READS: (usize, usize) = (1, 2);

/// What the next round takes over from a round, to ask only what may have changed.
pub(super) struct Before {
    pub(super) fine: Vec<f32>,
    pub(super) left: Vec<AtomicU8>,
    /// Where the tracks are.
    pub(super) lie: Arc<Lie>,
    /// Both times that every corner was asked ([`Rock::ask`]).
    pub(super) asked: [Answers; 2],
}

/// What every corner of the drawn grid was, and the pills it was asked with.
pub(super) struct Answers {
    pub(super) pills: Vec<Pill>,
    /// As [`Rock::known`]; 0 where it was not asked by itself.
    pub(super) known: Vec<u8>,
}

/// The pills of a bin that a lump's corners lie in.
pub(super) struct Beside<'a> {
    pub(super) bin: [i32; 3],
    /// Whether they are all as they were in the round before.
    pub(super) same: bool,
    all: &'a [u32],
    /// Those that reach the lump.
    near: OnceCell<Vec<u32>>,
}

/// In [`Rock::left`]: not asked yet; since the round before as it was, rock or air (1 and 2);
/// to be asked again, and what it was (3 and 4); asked again and no longer what it was, what it
/// is now (5 and 6).
const AGAIN: u8 = 2;
const OTHER: u8 = 4;

impl Rock {
    /// Where the hollows leave rock, as far as it is known from the round before: where their
    /// grid has not changed as far about as a corner reads it ([`READS`]), or only to the side
    /// that it was on already (the more rock in the grid, the more there is at a corner).
    pub(super) fn still_left(
        (was, mut left): (&[f32], Vec<AtomicU8>),
        o: DVec3,
        fine: &[f32],
        n: [usize; 3],
        m: [usize; 3],
    ) -> Vec<AtomicU8> {
        // 1: more rock near there than there was, 2: less, 3: both.
        let change = |(a, b): (&f32, &f32)| u8::from(b > a) | u8::from(b < a) << 1;
        let mut other = vec![0u8; fine.len()];
        let layer = n[0] * n[2];
        by_parts(&mut other, layer, |y, part| {
            let both = was[y * layer..].iter().zip(&fine[y * layer..]);
            part.iter_mut().zip(both).for_each(|(v, b)| *v = change(b));
        });
        let steps = [
            (1, n[0], READS.0),
            (n[0], n[2], READS.0),
            (n[0] * n[2], n[1], READS.1),
        ];
        for (step, len, reads) in steps {
            let was = other.clone();
            by_parts(&mut other, layer, |y, part| {
                for (k, v) in part.iter_mut().enumerate() {
                    let i = y * layer + k;
                    let c = i / step % len;
                    let first = i - c * step;
                    let mut near = c.saturating_sub(reads)..(c + reads + 1).min(len);
                    *v = near
                        .try_fold(0, |all, c| match all | was[first + c * step] {
                            3 => Err(3),
                            all => Ok(all),
                        })
                        .unwrap_or_else(|both: u8| both);
                }
            });
        }
        // The cell that a corner lies in, along each axis.
        let base = (o / CELL).floor();
        let cells = [0, 1, 2].map(|a| {
            let one = |k: usize| ((base[a] + k as f64) * CELL - o[a]) / FINE;
            (0..m[a])
                .map(|k| (one(k).max(0.0) as usize).min(n[a] - 1))
                .collect::<Vec<_>>()
        });
        by_parts(&mut left, m[0] * m[2], |y, left| {
            for (z, left) in left.chunks_mut(m[0]).enumerate() {
                let (y, z) = (cells[1][y], cells[2][z]);
                let other = &other[(y * n[2] + z) * n[0]..][..n[0]];
                for (k, x) in left.iter_mut().zip(&cells[0]) {
                    let k = k.get_mut();
                    if *k > OTHER {
                        *k -= OTHER;
                    }
                    // (Rock stays rock where there is only more of it.)
                    if (*k == 1 || *k == 2) && other[*x] & !*k != 0 {
                        *k += AGAIN;
                    }
                }
            }
        });
        left
    }

    /// What a corner is by what it was in the round before, if its pills are as they were then
    /// and so is what the hollows leave there.
    pub(super) fn as_before(&self, i: usize, p: DVec3, was: Option<u8>) -> Option<bool> {
        let (was, left) = (was?, &self.left[i]);
        if left.load(Ordering::Relaxed) > AGAIN {
            self.hollow_leaves(i, p);
            if left.load(Ordering::Relaxed) > AGAIN {
                return None;
            }
        }
        let gone = self.known[i].load(Ordering::Relaxed) == GONE;
        match was {
            // (Rock that is taken away comes back only round a passage: that is asked.)
            1 if !gone => self.known[i].store(1, Ordering::Relaxed),
            2 if !gone => self.known[i].store(2, Ordering::Relaxed),
            2 | GONE if gone => {}
            _ => return None,
        }
        Some(was == 1)
    }

    /// The same for a whole lump, all of whose pills are as they were: `None` where one of its
    /// corners has to be asked by itself.
    pub(super) fn lump_as_before(&self, lump: usize, was: &[u8]) -> Option<Plain> {
        if was.is_empty() {
            return None;
        }
        let as_it_was = |i: usize| {
            (was[i] == 1 || was[i] == 2)
                && self.left[i].load(Ordering::Relaxed) <= AGAIN
                && self.known[i].load(Ordering::Relaxed) == 0
        };
        if !self.corners(lump).all(as_it_was) {
            return None;
        }
        let (mut rock, mut air) = (false, false);
        for i in self.corners(lump) {
            self.known[i].store(was[i], Ordering::Relaxed);
            rock |= was[i] == 1;
            air |= was[i] == 2;
        }
        Some(match (rock, air) {
            (true, false) => Plain::Rock,
            (false, true) => Plain::Air,
            _ => Plain::Mixed,
        })
    }

    /// Whether the hollows leave rock at a corner of the drawn grid: the same for as long as
    /// their grid is, so it is asked once.
    pub(super) fn hollow_leaves(&self, i: usize, p: DVec3) -> bool {
        let Some(known) = self.left.get(i) else {
            return self.hollow(p) > 0.0;
        };
        match known.load(Ordering::Relaxed) {
            k @ (1 | 2) => k == 1,
            k if k > OTHER => k - OTHER == 1,
            k => {
                let rock = self.hollow(p) > 0.0;
                let now = 2 - rock as u8;
                let other = k > AGAIN && k - AGAIN != now;
                known.store(now + if other { OTHER } else { 0 }, Ordering::Relaxed);
                rock
            }
        }
    }

    /// The bins that the corners of a lump lie in. `other`: those with a pill that has changed
    /// since the round before.
    pub(super) fn near_lump(&self, lump: usize, other: &HashSet<[i32; 3]>) -> Vec<Beside<'_>> {
        let (low, most) = self.lump_corners(lump);
        let (a, b) = (bin(low - 1e-6), bin(low + most + 1e-6));
        let mut out = Vec::new();
        for x in a[0]..=b[0] {
            for y in a[1]..=b[1] {
                for z in a[2]..=b[2] {
                    let bin = [x, y, z];
                    out.extend(self.lie.bins.get(&bin).map(|all| Beside {
                        bin,
                        same: !other.contains(&bin),
                        all,
                        near: OnceCell::new(),
                    }));
                }
            }
        }
        out
    }

    /// The first corner of a lump, and how far it is to its last one each way.
    pub(super) fn lump_corners(&self, lump: usize) -> (DVec3, f64) {
        let base = (self.lumps.o / CELL).floor();
        let (x, y, z) = dig::at(lump);
        let low = (base + DVec3::new(x as f64, y as f64, z as f64) * ALONG as f64) * CELL;
        (low, (ALONG - 1) as f64 * CELL)
    }

    /// The pills of a bin that reach a lump.
    pub(super) fn reaching<'a>(&self, lump: usize, bin: &'a Beside) -> &'a [u32] {
        bin.near.get_or_init(|| {
            let (low, most) = self.lump_corners(lump);
            let (mid, round) = (low + 0.5 * most, 0.5 * most * 3f64.sqrt());
            let all = bin.all.iter().copied();
            all.filter(|&i| self.pills[i as usize].reaches(mid, round))
                .collect()
        })
    }
}

/// Rays into the rock (from where, which way, how far) and where they hit.
type Hits = HashMap<[u64; 7], Option<DVec3>>;

/// What was told about one line, asked for its supports.
#[derive(Default)]
struct Line {
    hits: Hits,
    /// Whether a timber (its ends, its up, its size, the stretch it is for) is out of every
    /// cart's way: the tracks do not move from round to round.
    free: HashMap<[[u64; 3]; 5], bool>,
}

/// The rock as it is drawn: a bit for every corner of a lump, and the pills.
struct Picture {
    rock: Vec<u128>,
    pills: Vec<Pill>,
}

impl Picture {
    fn of(rock: &Rock) -> Self {
        let bits = |l: usize| {
            let all = rock.corners(l).enumerate();
            all.fold(0, |bits, (k, i)| {
                bits | u128::from(rock.known[i].load(Ordering::Relaxed) == 1) << k
            })
        };
        let mut all = vec![0u128; rock.plain.len()];
        by_parts(&mut all, dig::NX, |row, part| {
            let first = row * dig::NX;
            let part = part.iter_mut().enumerate();
            part.for_each(|(k, v)| *v = bits(first + k));
        });
        Self {
            rock: all,
            pills: rock.pills.clone(),
        }
    }
}

impl Rock {
    /// What holds a line. `told`: what the rounds before were told about it and is still so.
    fn hold(&self, line: usize, told: &mut Line) -> Vec<Held> {
        let w = &self.ways[line];
        let eval = |s: f64| w.at(s);
        let free = RefCell::new(&mut told.free);
        let clear = |built: &Built, a: f64, b: f64| {
            built.beams.iter().all(|m| {
                let ask = || self.free(m, line, (a, b));
                let v = [m.a, m.b, m.up].map(|v| v.to_array());
                let k = [v[0], v[1], v[2], [m.w, m.h, 0.0], [a, b, 0.0]];
                let k = k.map(|v| v.map(f64::to_bits));
                *free.borrow_mut().entry(k).or_insert_with(ask)
            })
        };
        let seed = mix64(self.seed ^ line as u64);
        let how = choose::Chain::default();
        let asked = Asked {
            rock: self,
            hits: RefCell::new(&mut told.hits),
            lately: RefCell::new(pass::Lately::long()),
        };
        if !Holding::mine().astride || w.gaps.is_empty() {
            return choose::along(&asked, &eval, 0.0, w.len(), seed, &clear, how);
        }
        // (Round `rock-support`.) The rails end at a jump: each side of it is held for itself,
        // up to its edge, and nothing stands where the cart flies.
        let (mut out, mut from) = (Vec::new(), 0.0);
        for &(a, b) in &w.gaps {
            if a - from > 1.0 {
                let edges = (from > 0.0, true);
                let how = choose::Chain { edges, ..how };
                out.extend(choose::along(&asked, &eval, from, a, seed, &clear, how));
            }
            out.push(Held {
                s0: a,
                s1: b,
                by: choose::By::Nothing,
                timber: 0.0,
            });
            from = b;
        }
        if w.len() - from > 1.0 {
            let edges = (true, false);
            let how = choose::Chain { edges, ..how };
            out.extend(choose::along(
                &asked,
                &eval,
                from,
                w.len(),
                seed,
                &clear,
                how,
            ));
        }
        out
    }

    /// The lumps within a lump of which the drawn rock is not as it was: a corner, or a pill
    /// that says where its surface is. Those at the edge of the box count too.
    fn drawn_other(&self, was: &Picture, now: &Picture) -> Vec<bool> {
        let mut other: Vec<bool> = now
            .rock
            .iter()
            .zip(&was.rock)
            .map(|(a, b)| a != b)
            .collect();
        let size = [dig::NX, dig::NY, dig::NX];
        let same: Vec<bool> = now
            .pills
            .iter()
            .zip(&was.pills)
            .map(|(a, b)| a == b)
            .collect();
        for (k, _) in (self.lie.bins.iter()).filter(|(_, l)| l.iter().any(|&i| !same[i as usize])) {
            let low = DVec3::new(k[0] as f64, k[1] as f64, k[2] as f64) * BIN - self.lumps.o;
            let span = |a: usize| {
                let to = |v: f64| (v / LUMP).floor().clamp(0.0, size[a] as f64 - 1.0) as usize;
                to(low[a])..=to(low[a] + BIN)
            };
            for y in span(1) {
                for z in span(2) {
                    span(0).for_each(|x| other[dig::id(x, y, z)] = true);
                }
            }
        }
        for (step, len) in [
            (1, size[0]),
            (size[0], size[2]),
            (size[0] * size[2], size[1]),
        ] {
            let was = other.clone();
            for (i, v) in other.iter_mut().enumerate() {
                let c = i / step % len;
                *v = c == 0 || c + 1 == len || was[i - step] || was[i] || was[i + step];
            }
        }
        other
    }

    /// Whether a ray goes through nothing but rock and air that is as it was. `other`:
    /// [`Rock::drawn_other`].
    fn same_ray(&self, other: &[bool], ray: &[u64; 7], hit: Option<DVec3>) -> bool {
        let [x, y, z, a, b, c, max] = ray.map(f64::from_bits);
        let from = DVec3::new(x, y, z);
        let way = hit.map_or(DVec3::new(a, b, c) * max, |h| h - from);
        // (A look every 4 m: what the ray asks between two looks, the corners of its cells
        // too, lies less than a lump from the nearer one.)
        let n = (way.length() / LUMP).ceil().max(1.0) as usize;
        (0..=n).all(|k| {
            let at = (from + way * (k as f64 / n as f64) - self.lumps.o) / LUMP;
            let at = at.floor().as_i64vec3();
            let inside = [(at.x, dig::NX), (at.y, dig::NY), (at.z, dig::NX)];
            inside.iter().all(|(v, n)| (0..*n as i64).contains(v))
                && !other[dig::id(at.x as usize, at.y as usize, at.z as usize)]
        })
    }
}

/// What was told about every line, and the rock it was told of.
#[derive(Default)]
pub(super) struct Told {
    lines: Vec<Mutex<Line>>,
    drawn: Option<Picture>,
}

impl Told {
    /// What holds every line in the rock as it is dug this round.
    pub(super) fn held(&mut self, rock: &Rock) -> Vec<Vec<Held>> {
        self.forget(rock);
        par_rows(rock.ways.len(), |n| {
            rock.hold(n, &mut self.lines[n].lock().expect("nobody panicked"))
        })
    }

    /// Forgets the rays that may hit elsewhere by now.
    fn forget(&mut self, rock: &Rock) {
        self.lines.resize_with(rock.ways.len(), Mutex::default);
        let now = Picture::of(rock);
        if let Some(was) = &self.drawn {
            let other = rock.drawn_other(was, &now);
            for line in &mut self.lines {
                let line = line.get_mut().expect("nobody panicked");
                (line.hits).retain(|ray, hit| rock.same_ray(&other, ray, *hit));
            }
        }
        self.drawn = Some(now);
    }
}

/// The rock, asked for the supports of one line: they send the same rays again and again, for
/// every kind of support and every stretch that is tried.
struct Asked<'a> {
    rock: &'a Rock,
    hits: RefCell<&'a mut Hits>,
    lately: RefCell<pass::Lately>,
}

impl Around for Asked<'_> {
    fn solid(&self, p: DVec3) -> bool {
        self.rock.drawn_solid_by(p, &mut self.lately.borrow_mut())
    }
    fn hit(&self, from: DVec3, dir: DVec3, max: f64) -> Option<DVec3> {
        let k = [from.x, from.y, from.z, dir.x, dir.y, dir.z, max].map(f64::to_bits);
        *(self.hits.borrow_mut().entry(k)).or_insert_with(|| {
            let lately = &mut self.lately.borrow_mut();
            self.rock.hit_by(from, dir, max, lately)
        })
    }
    fn clear(&self, timber: &Beam) -> bool {
        self.rock.well_clear(timber)
    }
    fn holding(&self) -> Holding {
        Holding::mine()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mine::rock::{Digging, Look, Stretches, Way};
    use crate::mine::{Places, Settings};
    use crate::rng::Rng;

    /// A place dug three times over, each time more or less of it and with other stretches held
    /// firmer: what a round takes over from the one before is what it would have found by
    /// itself. (Layered rock reads the farthest up and down.)
    #[test]
    fn what_a_round_takes_over_is_what_it_would_find() {
        let quick = Settings {
            tries: 4000,
            keep: 8,
            rounds: 2,
            split_every: 700.0,
            ..Settings::default()
        };
        let places = Places::new(5);
        let dug = places.dig((2, 1, 3), &quick);
        let digging = Digging::default();
        let ways: Vec<Way> = dug.lines.iter().map(Way::of).collect();
        let order = dig::Order::of(&places, &dug, &ways, &digging);
        let (mut before, mut told) = (None, Told::default());
        let (mut rays, mut corners) = (0, [0usize; 2]);
        for round in 0..3 {
            let none: Vec<Stretches> = vec![Vec::new(); ways.len()];
            let firm = |n: usize| match round {
                0 => Vec::new(),
                _ if n % 3 == round => vec![(20.0, 60.0)],
                _ => Vec::new(),
            };
            let kept: Vec<Stretches> = (0..ways.len()).map(firm).collect();
            let digging = Digging {
                face: [90_000.0, 200_000.0, 120_000.0][round],
                ..digging
            };
            let dig = || dig::dig(&places, &dug, &ways, &order, (&kept, &none), &digging);
            let of = |before| Rock::of(5, ways.clone(), dig(), Look::LAYERED, &digging, before);
            let (rock, this) = of(before);
            let (alone, by_itself) = of(None);
            for (a, b) in this.asked.iter().zip(&by_itself.asked) {
                assert!(a.pills == b.pills, "round {round}: other pills");
                assert!(a.known == b.known, "round {round}: other corners");
            }
            let (now, then) = (Picture::of(&rock), Picture::of(&alone));
            assert!(now.rock == then.rock, "round {round}: another rock");
            // The rays that are kept hit where they would hit now.
            told.forget(&rock);
            let lines: Vec<_> = (told.lines.iter()).map(|l| l.lock().unwrap()).collect();
            let kept: Vec<_> = lines.iter().flat_map(|l| &l.hits).collect();
            let wrong = par_rows(kept.len(), |i| {
                let [x, y, z, a, b, c, max] = kept[i].0.map(f64::from_bits);
                let hit = alone.hit(DVec3::new(x, y, z), DVec3::new(a, b, c), max);
                hit != *kept[i].1
            });
            assert_eq!(wrong.iter().filter(|w| **w).count(), 0, "round {round}");
            rays += kept.len();
            drop(kept);
            drop(lines);
            let held = told.held(&rock);
            assert!(held == Told::default().held(&alone), "round {round}");
            let left = this.left.iter().map(|k| k.load(Ordering::Relaxed));
            left.for_each(|k| corners[usize::from(k > AGAIN)] += usize::from(k > 0));
            before = Some(this);
        }
        println!("{rays} rays kept; corners as they were, and not: {corners:?}");
        assert!(rays > 1000 && corners[0] > 1_000_000 && corners[1] > 1000);
    }

    /// Whether a corner is rock is what the density says, though the noise and most pills are
    /// asked only where they may decide.
    #[test]
    fn rock_or_not_is_what_the_density_says() {
        let places = Places::new(3);
        let dug = places.dig((0, 1, 1), &Settings::default());
        let once = Digging {
            rounds: 1,
            ..Digging::default()
        };
        for look in Look::ALL {
            let rock = Rock::new(&places, &dug, &once, look);
            let mixed: Vec<usize> = (0..rock.plain.len())
                .filter(|&l| rock.plain[l] == Plain::Mixed)
                .filter(|&l| rock.lie.bins.contains_key(&bin(rock.lumps.mid(l))))
                .collect();
            let none = HashSet::new();
            let all = par_rows(3000, |i| {
                let mut r = Rng::from_key(mix64(i as u64));
                let l = mixed[(r.unit() * mixed.len() as f64) as usize];
                let (low, _) = rock.lump_corners(l);
                let near = rock.near_lump(l, &none);
                let mut met = [0usize; 3];
                for k in 0..ALONG * ALONG * ALONG {
                    let v = [k % ALONG, k / ALONG % ALONG, k / (ALONG * ALONG)];
                    let p = low + DVec3::from(v.map(|v| v as f64 * CELL));
                    let near = near.iter().find(|n| n.bin == bin(p));
                    let near = near.map_or(&[][..], |n| rock.reaching(l, n));
                    let says = rock.rocky(p, near.iter(), || rock.hollow(p) > 0.0);
                    let is = rock.density(p) > 0.0;
                    met[usize::from(is)] += 1;
                    met[2] += usize::from(says != is);
                }
                met
            });
            let sum = |k: usize| all.iter().map(|m| m[k]).sum::<usize>();
            println!("{} air, {} rock, {} wrong", sum(0), sum(1), sum(2));
            assert_eq!(sum(2), 0);
            assert!(sum(0).min(sum(1)) > 50_000);
        }
    }
}
