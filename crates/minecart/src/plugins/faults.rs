//! The fault hunt (`notes/rounds/faults.md`): what the user catches on a ride, looked for in
//! everything the game draws on a lap of the yard or in a mine (`drawn.rs`). Each kind of fault
//! is a function over a stretch as the game shows it: timbers as boxes, rock as the mesh and
//! as the field the mesh is made from.
//!
//! ```text
//! MINECART_HUNT=transitions cargo test -p minecart a_hunt -- --nocapture
//! ```
//!
//! lists every finding of a lap (or of `mine:<seed>`) with its place, writes them to
//! `screenshots/faults/hunt/<name>.tsv`, and shoots two pictures of the first few of each kind
//! that a rider can see, a ring round the place (`MINECART_HUNT_SHOTS`, how many of a kind: 6;
//! `MINECART_HUNT_KIND`, one kind only; `MINECART_HUNT_FROM` and `_TO`, a part of the track).

use std::collections::HashMap;

use glam::DVec3;
use minecart_gen::camera::par_rows;
use minecart_gen::chain::overlap;
use minecart_gen::density::{gap_pit_depth, scree_start};
use minecart_gen::supports::clearance;
use minecart_gen::timber::{Beam, STRINGER_W, TIE_UNDERSIDE};
use minecart_gen::track::{Frame, SegmentId};

use super::drawn::{Built, Seen, World};
use super::timber::drawn::BROKEN;

mod places;

/// What a check asks about the place where the timber stands: the game's mine or lap
/// ([`World`]), or a place of the new mine (`places.rs`).
trait Ground: Sync {
    fn solid(&self, p: DVec3) -> bool;
    /// Where a ray from the air enters rock.
    fn hit(&self, from: DVec3, dir: DVec3, max: f64) -> Option<DVec3>;
    /// Where along its own track a timber is, at `p`.
    fn s_of(&self, t: &Timber, p: DVec3) -> f64;
}

impl Ground for World {
    fn solid(&self, p: DVec3) -> bool {
        self.field.solid_at(p)
    }

    fn hit(&self, from: DVec3, dir: DVec3, max: f64) -> Option<DVec3> {
        self.field.wall_hit(from, dir, max)
    }

    fn s_of(&self, t: &Timber, p: DVec3) -> f64 {
        s_of(self, t, p)
    }
}

/// One thing found.
#[derive(Clone, Debug)]
pub struct Finding {
    pub kind: &'static str,
    pub s: f64,
    pub seg: SegmentId,
    pub at: DVec3,
    /// How bad, in the kind's own measure (metres, cubic metres).
    pub size: f64,
    pub how: String,
    /// From how near a rider's camera sees the place, if it does at all ([`seen_from`]).
    pub seen: Option<f64>,
}

/// A timber of a stretch: the box, the mesh it is in, and the chunk of track that drew it.
#[derive(Clone, Copy, Debug)]
struct Timber {
    b: Beam,
    part: &'static str,
    seg: SegmentId,
    s: (f64, f64),
}

/// How far `p` is from the box of `b` (0 inside it).
fn off(b: &Beam, p: DVec3) -> f64 {
    let d = (b.b - b.a).normalize_or_zero();
    let u = (b.up - d * b.up.dot(d)).normalize_or_zero();
    let u = if u == DVec3::ZERO {
        d.any_orthonormal_vector()
    } else {
        u
    };
    let v = d.cross(u);
    let r = p - (b.a + b.b) * 0.5;
    DVec3::new(
        (r.dot(d).abs() - b.len() * 0.5).max(0.0),
        (r.dot(u).abs() - b.h * 0.5).max(0.0),
        (r.dot(v).abs() - b.w * 0.5).max(0.0),
    )
    .length()
}

/// Points on a beam's skin: its edges, every 0.15 m.
fn skin(b: &Beam) -> Vec<DVec3> {
    let d = (b.b - b.a).normalize_or_zero();
    let u = (b.up - d * b.up.dot(d)).normalize_or_zero();
    let u = if u == DVec3::ZERO {
        d.any_orthonormal_vector()
    } else {
        u
    };
    let v = d.cross(u);
    let n = (b.len() / 0.15).ceil().max(1.0) as usize;
    let mut out = Vec::with_capacity((n + 1) * 5);
    for i in 0..=n {
        let c = b.a.lerp(b.b, i as f64 / n as f64);
        out.push(c);
        for (x, y) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            out.push(c + u * (y * b.h * 0.5) + v * (x * b.w * 0.5));
        }
    }
    out
}

/// How near two beams come to each other, roughly (0 when they touch or cross).
fn apart(a: &Beam, b: &Beam) -> f64 {
    let reach = (a.len() + b.len()) * 0.5 + 1.0;
    if ((a.a + a.b) * 0.5).distance((b.a + b.b) * 0.5) > reach {
        return f64::INFINITY;
    }
    let one = skin(a).into_iter().map(|p| off(b, p));
    let other = skin(b).into_iter().map(|p| off(a, p));
    one.chain(other).fold(f64::INFINITY, f64::min)
}

/// What `f` finds for each of `n`, on every core.
fn each<T: Send>(n: usize, f: impl Fn(usize) -> Vec<T> + Sync) -> Vec<T> {
    par_rows(n, f).into_iter().flatten().collect()
}

/// Beams by the cells of a grid they lie in, to find a beam's neighbours.
struct Near {
    cells: HashMap<[i32; 3], Vec<u32>>,
}

const CELL: f64 = 2.0;

fn cell(p: DVec3) -> [i32; 3] {
    [p.x, p.y, p.z].map(|v| (v / CELL).floor() as i32)
}

impl Near {
    fn of(all: &[Timber]) -> Near {
        let mut cells: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
        for (i, t) in all.iter().enumerate() {
            let n = (t.b.len() / (CELL * 0.5)).ceil().max(1.0) as usize;
            let mut last = None;
            for k in 0..=n {
                let c = cell(t.b.a.lerp(t.b.b, k as f64 / n as f64));
                if last != Some(c) {
                    cells.entry(c).or_default().push(i as u32);
                    last = Some(c);
                }
            }
        }
        Near { cells }
    }

    /// The beams with a part in the cells round `p`.
    fn round(&self, p: DVec3) -> Vec<usize> {
        let c = cell(p);
        let mut out = Vec::new();
        for d in 0..27 {
            let k = [c[0] + d % 3 - 1, c[1] + d / 3 % 3 - 1, c[2] + d / 9 - 1];
            out.extend(
                self.cells
                    .get(&k)
                    .into_iter()
                    .flatten()
                    .map(|i| *i as usize),
            );
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// The beams that may touch this one.
    fn beside(&self, b: &Beam) -> Vec<usize> {
        let n = (b.len() / CELL).ceil().max(1.0) as usize;
        let mut out = Vec::new();
        for k in 0..=n {
            out.extend(self.round(b.a.lerp(b.b, k as f64 / n as f64)));
        }
        out.sort_unstable();
        out.dedup();
        out
    }
}

/// The timbers of a stretch, and for each whether its chunk begins in `[a, b)` (a timber is
/// judged once, in the window its chunk begins in).
fn timbers(seen: &Seen, a: f64, b: f64) -> (Vec<Timber>, Vec<bool>) {
    let mut all = Vec::new();
    let mut own = Vec::new();
    for chunk in &seen.parts {
        for part in chunk.iter().filter(|p| p.name != LAMPS && p.name != BROKEN) {
            for beam in &part.beams {
                all.push(Timber {
                    b: *beam,
                    part: part.name,
                    seg: part.seg,
                    s: part.s,
                });
                own.push(part.s.0 >= a && part.s.0 < b);
            }
        }
    }
    (all, own)
}

/// The mesh a wall lamp's housing is listed with (`track::build_lamps`).
const LAMP_POSTS: &str = "lamp posts";
const BRACES: &str = "braces";
const LAMPS: &str = "lamps";
/// How far in front of a wall lamp the look for its wall begins, metres.
const LAMP_EYE: f64 = 0.8;

/// Wall lamps against the rock as it is drawn: "lamp sunk in the rock" where rock covers the
/// housing's front or all but a few centimetres of it (the housing stands 0.22 m out of its
/// wall), "lamp off the wall" where there is air behind it. Measured down the middle of the
/// housing and along its four long edges, from its front back toward the wall.
fn lamps(seen: &Seen, a: f64, b: f64) -> Vec<Finding> {
    let mut out = Vec::new();
    // (The nearest and the middle line of each, for a look at how they lie: `MINECART_LAMPS`.)
    let tell = std::env::var("MINECART_LAMPS").is_ok();
    for chunk in &seen.parts {
        for part in chunk.iter().filter(|p| p.name == LAMPS) {
            if part.s.0 < a || part.s.0 >= b {
                continue;
            }
            for box_ in &part.beams {
                let (front, back) = (box_.b, box_.a);
                let depth = front.distance(back);
                let to_wall = (back - front) / depth;
                let side = box_.up.cross(to_wall).normalize();
                // How far behind the front the rock begins on each line, looked for from out in
                // the tunnel (a ray that starts in the rock meets nothing): less than nothing
                // where the front itself is in the rock, 2 m where there is none.
                let reach: Vec<f64> = [
                    (0.0, 0.0),
                    (1.0, 1.0),
                    (1.0, -1.0),
                    (-1.0, 1.0),
                    (-1.0, -1.0),
                ]
                .into_iter()
                .map(|(u, v)| {
                    let p = front + side * (u * box_.w * 0.5) + box_.up * (v * box_.h * 0.5);
                    let hit = seen.scene.rock_along(p - to_wall * LAMP_EYE, to_wall);
                    hit.map_or(2.0, |(t, _)| (t - LAMP_EYE).min(2.0))
                })
                .collect();
                let nearest = reach.iter().copied().fold(f64::INFINITY, f64::min);
                let furthest = reach.iter().copied().fold(0.0, f64::max);
                let s = (part.s.0 + part.s.1) * 0.5;
                if tell {
                    println!("lamp {s:.0} {nearest:.2} {:.2} {furthest:.2}", reach[0]);
                }
                if nearest < 0.03 {
                    out.push(Finding {
                        kind: "lamp sunk in the rock",
                        s,
                        seg: part.seg,
                        at: front,
                        size: depth - nearest,
                        how: format!(
                            "a wall lamp, {depth:.2} m deep, with rock from {nearest:.2} m behind its front (less than nothing: over it); on its middle line from {:.2} m",
                            reach[0]
                        ),
                        seen: None,
                    });
                } else if nearest > depth + 0.12 {
                    out.push(Finding {
                        kind: "lamp off the wall",
                        s,
                        seg: part.seg,
                        at: front,
                        size: nearest - depth,
                        how: format!(
                            "a wall lamp with {:.2} m of air behind it at the nearest, {:.2} m at the furthest",
                            nearest - depth,
                            furthest - depth
                        ),
                        seen: None,
                    });
                }
            }
        }
    }
    out
}

/// The gravel bed of a stretch, as points a metre apart or nearer: what lies on gravel is
/// held, though gravel is no rock.
struct Gravel {
    cells: HashMap<[i32; 3], Vec<DVec3>>,
}

impl Gravel {
    fn of(seen: &Seen) -> Gravel {
        let mut cells: HashMap<[i32; 3], Vec<DVec3>> = HashMap::new();
        for part in seen.parts.iter().flat_map(|c| c.iter()) {
            if part.name != "ballast" {
                continue;
            }
            for t in &part.paint {
                let [a, b, c] = t.tri;
                for p in [a, b, c, (a + b + c) / 3.0, (a + b) * 0.5, (b + c) * 0.5] {
                    cells.entry(cell(p)).or_default().push(p);
                }
            }
        }
        Gravel { cells }
    }

    fn at(points: Vec<DVec3>) -> Gravel {
        let mut cells: HashMap<[i32; 3], Vec<DVec3>> = HashMap::new();
        for p in points {
            cells.entry(cell(p)).or_default().push(p);
        }
        Gravel { cells }
    }

    /// Whether gravel lies within `by` of the box of `b`.
    fn under(&self, b: &Beam, by: f64) -> bool {
        let n = (b.len() / CELL).ceil().max(1.0) as usize;
        (0..=n).any(|k| {
            let c = cell(b.a.lerp(b.b, k as f64 / n as f64));
            (0..27).any(|d| {
                let near = [c[0] + d % 3 - 1, c[1] + d / 3 % 3 - 1, c[2] + d / 9 - 1];
                (self.cells.get(&near).into_iter().flatten()).any(|p| off(b, *p) < by)
            })
        })
    }
}

/// Where along its own segment a timber is: the arc length of the sample nearest its middle.
fn s_of(w: &World, t: &Timber, p: DVec3) -> f64 {
    let Some(seg) = w.track.segment_by_id(t.seg) else {
        return t.s.0;
    };
    let mut best = (f64::INFINITY, t.s.0);
    for smp in &seg.samples {
        if smp.s < t.s.0 - 8.0 || smp.s > t.s.1 + 8.0 {
            continue;
        }
        let d = smp.frame.pos.distance_squared(p);
        if d < best.0 {
            best = (d, smp.s);
        }
    }
    best.1
}

/// Whether rock, as the mesh shows it, holds a timber's end at `p`: there or a hand under it.
fn in_rock(w: &dyn Ground, p: DVec3) -> bool {
    w.solid(p) || w.solid(p - DVec3::Y * 0.15)
}

/// The rock (`#`) down a plumb line, ten centimetres a sign, a metre and a half either way.
fn plumb_line(w: &dyn Ground, at: DVec3) -> String {
    (-15..=15)
        .map(|k| in_rock_at(w, at - DVec3::Y * (k as f64 * 0.1)))
        .collect()
}

fn in_rock_at(w: &dyn Ground, p: DVec3) -> char {
    if w.solid(p) {
        '#'
    } else {
        '.'
    }
}

/// Whether any of a beam is in rock.
fn grounded(w: &dyn Ground, b: &Beam) -> bool {
    skin(b).into_iter().any(|p| w.solid(p))
}

/// How far a straight beam under the rails may stray from the ties' undersides in its middle.
const BOW: f64 = 0.06;

/// Beams under the rails that run straight where the track bows up or down: the ties sink into
/// them in a dip and stand off them on a crest.
fn bowed(w: &World, all: &[Timber], own: &[bool]) -> Vec<Finding> {
    each(all.len(), |i| {
        let mut out = Vec::new();
        let t = &all[i];
        let b = &t.b;
        if !own[i] || b.len() < 1.0 || t.part != "bed timber" {
            return out;
        }
        let Some(seg) = w.track.segment_by_id(t.seg) else {
            return out;
        };
        // How high the middle line stands over the ties' undersides at an end and in the middle.
        let over = |p: DVec3| {
            let mut s = s_of(w, t, p).clamp(seg.s_start(), seg.s_end());
            for _ in 0..3 {
                let f = seg.eval(s);
                s = (s + (p - f.pos).dot(f.tangent)).clamp(seg.s_start(), seg.s_end());
            }
            let f = seg.eval(s);
            ((p - f.pos).dot(f.up) - TIE_UNDERSIDE + b.h * 0.5, f, s)
        };
        let ((e0, f, s0), (e1, _, s1)) = (over(b.a), over(b.b));
        let along = (b.b - b.a).normalize_or_zero().dot(f.tangent).abs();
        // One of the two right under this track's rails. (A beam low or high all along counts
        // as well as one that bows: review-faults, 2026-12-24.)
        let side = |p: DVec3, s: f64| {
            let f = seg.eval(s);
            ((p - f.pos).dot(f.right).abs() - minecart_gen::timber::GAUGE_HALF).abs()
        };
        let rail = side(b.a, s0) < 0.05 && side(b.b, s1) < 0.05;
        if along < 0.9 || !rail || b.w != STRINGER_W || e0.abs() > 0.25 || e1.abs() > 0.25 {
            return out;
        }
        let mid = (b.a + b.b) * 0.5;
        let (bow, _, s) = over(mid);
        let bow = [bow, e0, e1]
            .into_iter()
            .max_by(|a, b| a.abs().total_cmp(&b.abs()))
            .unwrap();
        if bow.abs() > BOW {
            out.push(Finding {
                kind: "beam off the ties",
                s,
                seg: t.seg,
                at: mid,
                size: bow.abs(),
                how: format!(
                    "a {} beam {:.1} m long, {:.2} m {} the ties' undersides",
                    t.part,
                    b.len(),
                    bow.abs(),
                    if bow > 0.0 { "over" } else { "under" }
                ),
                seen: None,
            });
        }
        out
    })
}

/// Where timbers were snapped on purpose, under a missing rail (`minecart_gen::bite`).
fn broken_ends(seen: &Seen) -> Vec<DVec3> {
    (seen.parts.iter().flat_map(|chunk| chunk.iter()))
        .filter(|p| p.name == BROKEN)
        .flat_map(|p| p.beams.iter().map(|b| b.a))
        .collect()
}

/// Posts "that aren't touching the ground" (user, 2026-12-17), and posts that hold nothing: a
/// timber that stands (within 30 degrees of plumb, 0.8 m or longer) ends at its foot in rock
/// or on another timber, and at its head on a timber or in rock.
fn posts(
    w: &dyn Ground,
    all: &[Timber],
    own: &[bool],
    near: &Near,
    broken: &[DVec3],
) -> Vec<Finding> {
    each(all.len(), |i| {
        let mut out = Vec::new();
        let t = &all[i];
        let b = &t.b;
        let dir = (b.b - b.a).normalize_or_zero();
        if !own[i] || b.len() < 0.8 || dir.y.abs() < 0.866 || t.part == "dressing" {
            return out;
        }
        let (foot, head) = if b.a.y < b.b.y {
            (b.a, b.b)
        } else {
            (b.b, b.a)
        };
        let up = (head - foot).normalize();
        let held = |p: DVec3, by: f64| {
            (near.round(p).into_iter())
                .any(|k| k != i && all[k].part != "rails" && off(&all[k].b, p) < by)
        };
        // (A post's foot stands on a level timber, on one square to it or on another post, not
        // on the brace nailed to it: review-faults, 2026-12-24. A brace is held by its nails.)
        // (On a steep bank a brace may stand upright, its foot on the leaning strut it is for.)
        // (A lamp's post is bolted to the end of a trestle's cap too, which leans with the track in
        // a bend: thicker than any brace.)
        let post = (up.y > 0.95 && t.part != BRACES) || t.part == LAMP_POSTS;
        let cap = |o: &Beam| t.part == LAMP_POSTS && o.w.min(o.h) > 0.28;
        let borne = |p: DVec3, by: f64| {
            (near.round(p).into_iter()).any(|k| {
                let o = &all[k];
                let along = (o.b.b - o.b.a).normalize_or_zero();
                let to_post = along.dot(up).abs();
                let brace =
                    post && !cap(&o.b) && along.y.abs() >= 0.3 && (0.3..0.95).contains(&to_post);
                k != i && o.part != "rails" && !brace && off(&o.b, p) < by
            })
        };
        // Its foot: the end itself, or a little up it (a foot sunk through a sill).
        let stands = in_rock(w, foot)
            || in_rock(w, foot + up * 0.1)
            || borne(foot, 0.25)
            || borne(foot + up * 0.15, 0.2);
        if !stands {
            let drop = w.hit(foot, -DVec3::Y, 40.0);
            let gap = drop.map_or(40.0, |p| p.distance(foot));
            out.push(Finding {
                kind: "foot in the air",
                s: w.s_of(t, foot),
                seg: t.seg,
                at: foot,
                size: gap,
                how: format!(
                    "a {} post {:.1} m long, its foot {gap:.2} m over the rock; down past it, 10 cm a sign: {} (timber {:?}, head {:.2?}, foot {:.2?})",
                    t.part,
                    b.len(),
                    plumb_line(w, foot), (b.key.1, b.key.2), head, foot
                ),
                seen: None,
            });
        }
        // Its head: a lamp sits on a lamp post, so those are not asked.
        if t.part != LAMP_POSTS
            && !broken.iter().any(|p| p.distance(head) < 0.02)
            && !in_rock(w, head)
            && !w.solid(head + DVec3::Y * 0.2)
            && !held(head, 0.3)
            && !held(head - up * 0.2, 0.25)
        {
            out.push(Finding {
                kind: "post holds nothing",
                s: w.s_of(t, head),
                seg: t.seg,
                at: head,
                size: b.len(),
                how: format!(
                    "a {} post {:.1} m long with nothing on its head",
                    t.part,
                    b.len()
                ),
                seen: None,
            });
        }
        out
    })
}

/// Anything that floats: timbers that touch each other form a group, and a group none of
/// whose timbers is in the rock hangs in the air. (The track's own ties and rails are not
/// timbers here, so stringers alone are a group too: they need a crib, a frame or the rock.)
fn afloat(
    w: &dyn Ground,
    all: &[Timber],
    own: &[bool],
    near: &Near,
    gravel: &Gravel,
) -> Vec<Finding> {
    let mut out = Vec::new();
    let n = all.len();
    let mut group: Vec<usize> = (0..n).collect();
    fn find(g: &mut [usize], mut i: usize) -> usize {
        while g[i] != i {
            g[i] = g[g[i]];
            i = g[i];
        }
        i
    }
    let touching = each(n, |i| {
        (near.beside(&all[i].b).into_iter())
            .filter(|k| *k > i && apart(&all[i].b, &all[*k].b) < 0.06)
            .map(|k| (i, k))
            .collect()
    });
    for (i, k) in touching {
        let (a, b) = (find(&mut group, i), find(&mut group, k));
        group[a] = b;
    }
    let in_rock = par_rows(n, |i| {
        grounded(w, &all[i].b) || gravel.under(&all[i].b, 0.12)
    });
    let mut held: HashMap<usize, bool> = HashMap::new();
    let mut members: HashMap<usize, Vec<usize>> = HashMap::new();
    for (i, in_rock) in in_rock.iter().enumerate() {
        let g = find(&mut group, i);
        *held.entry(g).or_default() |= *in_rock;
        members.entry(g).or_default().push(i);
    }
    let mut members: Vec<(usize, Vec<usize>)> = members.into_iter().collect();
    members.sort();
    for (g, list) in members {
        // (A group that reaches out of the window may be held beyond it.)
        if held[&g] || !list.iter().all(|i| own[*i]) {
            continue;
        }
        // (A lamp post alone is a post with its foot in the air: `posts`.)
        if list.iter().all(|i| all[*i].part == LAMP_POSTS) {
            continue;
        }
        let t = &all[list[0]];
        let at = (t.b.a + t.b.b) * 0.5;
        let len: f64 = list.iter().map(|i| all[*i].b.len()).sum();
        let lowest = (list.iter())
            .map(|i| all[*i].b.a.y.min(all[*i].b.b.y))
            .fold(f64::INFINITY, f64::min);
        let low = DVec3::new(at.x, lowest, at.z);
        let gap = (w.hit(low, -DVec3::Y, 40.0)).map_or(40.0, |p| p.distance(low));
        out.push(Finding {
            kind: "afloat",
            s: w.s_of(t, at),
            seg: t.seg,
            at,
            size: gap,
            how: format!(
                "{} timbers ({}), {len:.1} m in all, that touch no rock and no gravel; {gap:.2} m of air under the lowest",
                list.len(),
                t.part
            ),
            seen: None,
        });
    }
    out
}

/// "They clip": timber through timber. Two timbers share more wood than any joint of the
/// catalogue takes (`tests/transitions_lap.rs`, the deepest is 0.03 cubic metres), or one lies
/// mostly inside the other (the same timber drawn twice flickers).
fn through(w: &dyn Ground, all: &[Timber], own: &[bool], near: &Near) -> Vec<Finding> {
    each(all.len(), |i| {
        let mut out = Vec::new();
        let t = &all[i];
        for k in near.beside(&t.b) {
            // (Each pair once, if either timber's chunk is in the window.)
            if k <= i || !(own[i] || own[k]) {
                continue;
            }
            let o = &all[k];
            let v = overlap(&t.b, &o.b);
            if v <= 0.0 {
                continue;
            }
            let size = |q: &Beam| q.w * q.h * q.len();
            let small = size(&t.b).min(size(&o.b));
            let share = v / small;
            // (A stringer cut at the end of a chunk of track leaves a hand's breadth of itself
            // in the notch of a cap: the next chunk's goes on from there, and nothing shows.)
            if t.b.len().min(o.b.len()) < 0.3 {
                continue;
            }
            if v > 0.032 || (share > 0.6 && small > 0.004) {
                let at = ((t.b.a + t.b.b) * 0.5 + (o.b.a + o.b.b) * 0.5) * 0.5;
                out.push(Finding {
                    kind: if share > 0.9 {
                        "timber drawn twice"
                    } else {
                        "timber through timber"
                    },
                    s: w.s_of(t, at),
                    seg: t.seg,
                    at,
                    size: v,
                    how: format!(
                        "{v:.3} m3 shared, {:.0} % of the smaller: {} {:.2} x {:.2} x {:.1} in {} {:.2} x {:.2} x {:.1}",
                        share * 100.0,
                        t.part, t.b.w, t.b.h, t.b.len(),
                        o.part, o.b.w, o.b.h, o.b.len()
                    ),
                    seen: None,
                });
            }
        }
        out
    })
}

/// The frames of every track, to ask what is in a cart's way: by cells of the grid.
struct Ways {
    cells: HashMap<[i32; 3], Vec<(SegmentId, f64, Frame)>>,
}

impl Ways {
    fn of(w: &World, a: f64, b: f64) -> Ways {
        let mut cells: HashMap<[i32; 3], Vec<(SegmentId, f64, Frame)>> = HashMap::new();
        for seg in w.track.segments().filter(|g| !g.stub) {
            let mut s = seg.s_start().max(a);
            while s <= seg.s_end().min(b) {
                // No cart rides past a rockfall's face, and none over a pit's middle on rails.
                if scree_start(seg).is_none_or(|s0| s < s0) {
                    let f = seg.eval(s);
                    cells.entry(cell(f.pos)).or_default().push((seg.id, s, f));
                }
                s += 0.5;
            }
        }
        Ways { cells }
    }

    fn round(&self, p: DVec3) -> impl Iterator<Item = &(SegmentId, f64, Frame)> {
        let c = cell(p);
        (0..27).flat_map(move |d| {
            let k = [c[0] + d % 3 - 1, c[1] + d / 3 % 3 - 1, c[2] + d / 9 - 1];
            self.cells.get(&k).into_iter().flatten()
        })
    }
}

/// Timber in a cart's way: no timber reaches into the space a cart takes on any track
/// (`supports::clearance`: 1.1 m either side of the middle, from the ties' top to 1.3 m up).
fn in_the_way(all: &[Timber], own: &[bool], ways: &Ways) -> Vec<Finding> {
    each(all.len(), |i| {
        let mut out = Vec::new();
        let t = &all[i];
        if !own[i] || t.part == "dressing" {
            return out;
        }
        let n = (t.b.len() / 1.0).ceil().max(1.0) as usize;
        let mut worst: Option<(f64, f64, SegmentId)> = None;
        for k in 0..=n {
            for (seg, s, f) in ways.round(t.b.a.lerp(t.b.b, k as f64 / n as f64)) {
                let c = clearance(&t.b, f, 0.25);
                if c < -0.02 && worst.is_none_or(|w| c < w.0) {
                    worst = Some((c, *s, *seg));
                }
            }
        }
        if let Some((c, s, seg)) = worst {
            out.push(Finding {
                kind: "timber in the cart's way",
                s,
                seg,
                at: (t.b.a + t.b.b) * 0.5,
                size: -c,
                how: format!(
                    "a {} timber {:.2} x {:.2} x {:.1} reaches {:.2} m into the cart's space",
                    t.part,
                    t.b.w,
                    t.b.h,
                    t.b.len(),
                    -c
                ),
                seen: None,
            });
        }
        out
    })
}

/// Sets that "aren't supporting anything, there's no rock above them" (user, 2026-12-18): over
/// the cap of every set there is rock within 2.5 m, at its middle and at both quarters.
fn sets(w: &World, all: &[Timber], own: &[bool]) -> Vec<Finding> {
    each(all.len(), |i| {
        let mut out = Vec::new();
        let t = &all[i];
        let b = &t.b;
        let dir = (b.b - b.a).normalize_or_zero();
        // A cap: a timber of a set that lies across, 3 m or longer.
        if !own[i] || t.part != "frames" || b.len() < 3.0 || dir.y.abs() > 0.5 || b.w < 0.28 {
            return out;
        }
        let bare = [0.25, 0.5, 0.75]
            .into_iter()
            .filter(|k| {
                let p = b.a.lerp(b.b, *k) + DVec3::Y * (b.h * 0.5);
                w.field.wall_hit(p, DVec3::Y, 2.5).is_none() && !w.field.solid_at(p)
            })
            .count();
        if bare >= 2 {
            let at = (b.a + b.b) * 0.5;
            let p = at + DVec3::Y * (b.h * 0.5);
            let roof = w.field.wall_hit(p, DVec3::Y, 60.0);
            let gap = roof.map_or(60.0, |r| r.distance(p));
            out.push(Finding {
                kind: "set under no rock",
                s: s_of(w, t, at),
                seg: t.seg,
                at,
                size: gap,
                how: format!(
                    "a set's cap {:.1} m long with no rock within 2.5 m over {bare} of 3 places; the roof is {gap:.1} m up",
                    b.len()
                ),
                seen: None,
            });
        }
        out
    })
}

/// "Timbers/rails Clipping through dirt/rock" (user, 2026-12-24): a timber that goes into the
/// rock and comes out of it again, 0.3 m of rock or more with air on both sides.
fn through_rock(w: &World, all: &[Timber], own: &[bool]) -> Vec<Finding> {
    each(all.len(), |i| {
        let mut out = Vec::new();
        let t = &all[i];
        let b = &t.b;
        if !own[i] || b.len() < 1.0 {
            return out;
        }
        if let Some((len, at)) = super::frames::rock_across(&w.field, b.a, b.b) {
            out.push(Finding {
                // (The girts between a tunnel's sets are left out there, and gated.)
                kind: if t.part == "frames" {
                    "set timber through rock"
                } else {
                    "timber through rock"
                },
                s: s_of(w, t, at),
                seg: t.seg,
                at,
                size: len,
                how: format!(
                    "a {} timber {:.2} x {:.2} x {:.1} runs through {len:.1} m of rock and out again",
                    t.part, b.w, b.h, b.len()
                ),
                seen: None,
            });
        }
        out
    })
}

/// Rock in the track, as the mesh draws it. "Rock in the ties": rock over the underside of the
/// ties, as far out as a tie reaches (the user's "Timbers/rails Clipping through dirt/rock").
/// "Rock in the cart's way": rock over the rails' plane within a metre of the middle, up to
/// 1.3 m. One finding of a kind for every 4 m at most.
fn rock_in_the_way(w: &World, seen: &Seen, ways: &Ways, a: f64, b: f64, out: &mut Vec<Finding>) {
    const TIES: &str = "rock in the ties";
    const WAY: &str = "rock in the cart's way";
    let mut found: Vec<(&'static str, f64, f64, DVec3, SegmentId)> = Vec::new();
    for m in &seen.rock {
        for p in &m.positions {
            let p =
                (w.field).to_world(DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64) + m.origin);
            for (seg, s, f) in ways.round(p) {
                if *s < a || *s >= b {
                    continue;
                }
                let r = p - f.pos;
                let (x, y, z) = (r.dot(f.right), r.dot(f.up), r.dot(f.tangent));
                if z.abs() > 0.25 || x.abs() >= 1.0 || y <= TIE_UNDERSIDE + 0.03 || y >= 1.3 {
                    continue;
                }
                let kind = if y > 0.05 {
                    WAY
                } else if x.abs() < 0.7 {
                    TIES
                } else {
                    continue;
                };
                let Some(on) = w.track.segment_by_id(*seg) else {
                    continue;
                };
                if gap_pit_depth(on, *s) > 0.0 {
                    continue;
                }
                match found
                    .iter_mut()
                    .find(|o| o.0 == kind && (o.1 - s).abs() < 4.0 && o.3.distance(p) < 6.0)
                {
                    // (The highest rock of the place.)
                    Some(o) if y > o.2 => *o = (kind, o.1, y, p, *seg),
                    Some(_) => {}
                    None => found.push((kind, *s, y, p, *seg)),
                }
            }
        }
    }
    for (kind, s, y, p, seg) in found {
        out.push(Finding {
            kind,
            s,
            seg,
            at: p,
            size: y - TIE_UNDERSIDE,
            how: format!("rock {y:.2} m over the rails' plane"),
            seen: None,
        });
    }
}

/// From how near the player's camera sees `p` on the way along the track of `seg`: 2 m over the
/// rails, looking ahead, with no rock between (timber does not count), within 60 m.
fn seen_from(w: &World, seg: SegmentId, s: f64, p: DVec3) -> Option<f64> {
    let on = w.track.segment_by_id(seg)?;
    let mut best: Option<f64> = None;
    let mut q = s - 60.0;
    while q <= s + 3.0 {
        let f = if on.contains(q) {
            Some(on.eval(q))
        } else {
            w.track.eval(q)
        };
        q += 1.5;
        let Some(f) = f else {
            continue;
        };
        let eye = f.pos + DVec3::Y * 2.0;
        let to = p - eye;
        let d = to.length();
        if d < 0.5 || d > 60.0 || to.dot(f.tangent) / d < 0.64 {
            continue;
        }
        if best.is_none_or(|b| d < b) && w.field.wall_hit(eye, to, d - 0.4).is_none() {
            best = Some(d);
        }
    }
    best
}

/// The least timbers a metre of track that a lap or a mine shows, or the hunt was blind.
const LEAST_TIMBER: f64 = 0.7;

/// Every finding of a lap or a mine, in order of arc length, and for each kind a picture of
/// its first `shots` places (written under `dir`).
pub fn hunt(w: &mut World, shots: usize, dir: Option<&std::path::Path>) -> Vec<Finding> {
    const WINDOW: f64 = 96.0;
    const MARGIN: f64 = 40.0;
    // The rock's mesh is most of the work; without pictures only the timber is looked at, by
    // the rock's field (`MINECART_HUNT_ROCK=0` for the same with a list).
    let with_rock = dir.is_some() && std::env::var("MINECART_HUNT_ROCK").as_deref() != Ok("0");
    let mut all_found = Vec::new();
    let mut shot: HashMap<&'static str, usize> = HashMap::new();
    let mut a = (w.from / WINDOW).floor() * WINDOW;
    let mut timbers_seen = 0;
    while a < w.end {
        let b = a + WINDOW;
        // (The rock of this window alone: nothing built for the last one holds.)
        w.focus(a, b);
        let w = &*w;
        let mut built = Built::default();
        built.no_rock = !with_rock;
        let seen = built.scene(w, a - MARGIN, b + MARGIN);
        let (all, own) = timbers(&seen, a, b);
        timbers_seen += (all.iter().zip(&own))
            .filter(|(t, own)| **own && t.part != "rails" && t.part != LAMP_POSTS)
            .count();
        let near = Near::of(&all);
        let ways = Ways::of(w, a - MARGIN, b + MARGIN);
        let mut found = posts(w, &all, &own, &near, &broken_ends(&seen));
        found.extend(afloat(w, &all, &own, &near, &Gravel::of(&seen)));
        found.extend(through(w, &all, &own, &near));
        found.extend(in_the_way(&all, &own, &ways));
        found.extend(bowed(w, &all, &own));
        found.extend(sets(w, &all, &own));
        found.extend(through_rock(w, &all, &own));
        if with_rock {
            rock_in_the_way(w, &seen, &ways, a.max(w.from), b.min(w.end), &mut found);
            found.extend(lamps(&seen, a, b));
        }
        found.retain(|f| f.s >= w.from - 1.0 && f.s <= w.end + 1.0);
        found.sort_by(|x, y| x.s.total_cmp(&y.s));
        for f in &mut found {
            f.seen = seen_from(w, f.seg, f.s, f.at);
        }
        if let Some(dir) = dir {
            for f in &found {
                let n = shot.entry(f.kind).or_default();
                let wanted = std::env::var("MINECART_HUNT_KIND").map_or(true, |k| f.kind == k);
                if *n < shots && f.seen.is_some() && with_rock && wanted {
                    *n += 1;
                    picture(w, &seen, f, dir);
                }
            }
        }
        all_found.extend(found);
        a = b;
    }
    // A hunt that saw no timber found nothing because there was nothing to look at.
    if std::env::var("MINECART_TIMBERS").is_ok() {
        println!(
            "{}: {timbers_seen} timbers over {:.0} m",
            w.name,
            w.end - w.from
        );
    }
    // (Two laps have none: the bare lanes and the level crossings.)
    let bare = ["lanes-bare", "crossings"].contains(&w.name.as_str());
    if !bare && (timbers_seen as f64) < (w.end - w.from) * LEAST_TIMBER {
        all_found.push(Finding {
            kind: "hardly any timber seen",
            s: w.from,
            seg: w.track.drawn_segments().next().unwrap().id,
            at: DVec3::ZERO,
            size: timbers_seen as f64,
            how: format!("{timbers_seen} timbers over {:.0} m", w.end - w.from),
            seen: None,
        });
    }
    all_found
}

/// Two pictures of a finding, a ring round it: from near, and from where a rider comes.
fn picture(w: &World, seen: &Seen, f: &Finding, dir: &std::path::Path) {
    let size = super::pictures::size();
    let Some(seg) = w.track.segment_by_id(f.seg) else {
        return;
    };
    let on = |s: f64| seg.eval(s.clamp(seg.s_start(), seg.s_end()));
    let here = on(f.s);
    let right = here.tangent.cross(DVec3::Y).normalize_or_zero();
    let back = here.tangent * -1.0;
    let near = [
        f.at + right * 2.6 + DVec3::Y * 0.8 + back * 1.0,
        f.at - right * 2.6 + DVec3::Y * 0.8 + back * 1.0,
        f.at + right * 2.4 - DVec3::Y * 1.2 + back * 1.0,
        f.at - right * 2.4 - DVec3::Y * 1.2 + back * 1.0,
        f.at + back * 3.0 + DVec3::Y * 1.2,
        f.at - back * 3.0 + DVec3::Y * 1.2,
        f.at + right * 1.6 + DVec3::Y * 0.6 + back * 0.6,
        f.at - right * 1.6 + DVec3::Y * 0.6 + back * 0.6,
        f.at + back * 1.8 + DVec3::Y * 1.0,
    ];
    let far = [
        on(f.s - 9.0).pos + DVec3::Y * 2.0,
        on(f.s + 9.0).pos + DVec3::Y * 2.0,
        f.at + right * 7.0 + DVec3::Y * 1.0,
        f.at - right * 7.0 + DVec3::Y * 1.0,
        f.at + right * 6.0 - DVec3::Y * 3.0,
        f.at - right * 6.0 - DVec3::Y * 3.0,
    ];
    let clear = |eye: DVec3| {
        let d = eye.distance(f.at);
        w.field.density(eye) < -0.2 && (w.field).wall_hit(eye, f.at - eye, d - 0.5).is_none()
    };
    for (which, eyes) in [("near", &near[..]), ("far", &far[..])] {
        let Some(eye) = eyes.iter().copied().find(|e| clear(*e)) else {
            continue;
        };
        let forward = (f.at - eye).normalize();
        let mut px = seen.scene.shoot(eye, forward, size);
        // A ring round the middle, where the finding is.
        let (cx, cy) = (size.0 as f64 * 0.5, size.1 as f64 * 0.5);
        let ring = if which == "near" { 110.0 } else { 45.0 };
        for j in 0..size.1 {
            for i in 0..size.0 {
                let r = ((i as f64 - cx).powi(2) + (j as f64 - cy).powi(2)).sqrt();
                if (r - ring).abs() < 1.0 {
                    px[j * size.0 + i] = [80, 255, 120];
                }
            }
        }
        let name = format!(
            "{}-{}-{:05.0}-{which}.png",
            w.name.replace(':', "-"),
            f.kind.replace([' ', '\''], "-"),
            f.s
        );
        super::pictures::write(&dir.join(name), &px);
    }
}

/// How many findings of each kind.
pub fn counts(found: &[Finding]) -> Vec<(&'static str, usize)> {
    let mut by: Vec<(&'static str, usize)> = Vec::new();
    for f in found {
        match by.iter_mut().find(|k| k.0 == f.kind) {
            Some(k) => k.1 += 1,
            None => by.push((f.kind, 1)),
        }
    }
    by
}

#[test]
fn a_hunt() {
    let Ok(name) = std::env::var("MINECART_HUNT") else {
        return;
    };
    let var = |key: &str| std::env::var(key).ok().and_then(|v| v.parse::<f64>().ok());
    let mut w = World::of(&name, var("MINECART_HUNT_END").unwrap_or(3000.0));
    // A part of it only, and pictures of one kind only.
    w.from = var("MINECART_HUNT_FROM").unwrap_or(w.from);
    w.end = var("MINECART_HUNT_TO").unwrap_or(w.end);
    let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let dir = root.join("screenshots/faults/hunt");
    let shots = var("MINECART_HUNT_SHOTS").unwrap_or(6.0) as usize;
    let t0 = std::time::Instant::now();
    let found = hunt(&mut w, shots, Some(&dir));
    let mut list = String::new();
    for f in &found {
        let seg = w.track.segment_by_id(f.seg);
        let place = seg.map_or(String::new(), |g| w.place(g, f.s));
        let seen = f
            .seen
            .map_or("unseen".to_string(), |d| format!("seen from {d:.0} m"));
        let line = format!(
            "{}\t{:.1}\t{:.2}\t{seen}\t{}\t{}\t({:.1}, {:.1}, {:.1})",
            f.kind, f.s, f.size, f.how, place, f.at.x, f.at.y, f.at.z
        );
        list += &line;
        list += "\n";
    }
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(format!("{}.tsv", name.replace(':', "-"))), list).unwrap();
    let seen: Vec<Finding> = found.iter().filter(|f| f.seen.is_some()).cloned().collect();
    println!(
        "{name}: {} findings in {:.0} s: {:?}; a rider sees {}: {:?}",
        found.len(),
        t0.elapsed().as_secs_f64(),
        counts(&found),
        seen.len(),
        counts(&seen)
    );
}

/// The kinds the gate counts: those with one meaning and no size to argue about. Timber
/// through timber (on the yard) and through rock are listed by [`a_hunt`] and looked at.
const GATE: [&str; 9] = [
    "set timber through rock",
    "hardly any timber seen",
    "foot in the air",
    "post holds nothing",
    "afloat",
    "timber drawn twice",
    "timber in the cart's way",
    "set under no rock",
    "beam off the ties",
];

/// What is still there, to be mended or asked about (`notes/rounds/faults.md`): lap or mine,
/// kind, how many. Whoever mends one takes it off here; none is ever added.
const KNOWN: &[(&str, &str, usize)] = &[
    ("transitions", "foot in the air", 2),
    ("mine:13466426571386268339", "foot in the air", 1),
    ("mine:4", "timber through timber", 1),
    ("mine:11", "foot in the air", 2),
    ("mine:11", "afloat", 1),
];

/// The gate's kinds on a lap or in a mine, as one line: found, and known.
fn tally(name: &str, found: &[Finding]) -> (String, String) {
    let line = |n: &dyn Fn(&str) -> usize| {
        // (On the yard's laps the stacked trestle's joints count as these.)
        let mines = name
            .starts_with("mine:")
            .then_some(&"timber through timber");
        let parts: Vec<String> = (GATE.iter().chain(mines))
            .filter(|k| n(k) > 0)
            .map(|k| format!("{k} {}", n(k)))
            .collect();
        format!("{name}: {}.", parts.join(", "))
    };
    (
        line(&|kind| found.iter().filter(|f| f.kind == kind).count()),
        line(&|kind| (KNOWN.iter().find(|k| k.0 == name && k.1 == kind)).map_or(0, |k| k.2)),
    )
}

/// The timber of a lap or a mine, by the rock's field (no mesh: a few seconds).
fn timber_faults(name: &str) -> (String, String) {
    let mut w = World::of(name, 3000.0);
    let found = hunt(&mut w, 0, None);
    for f in found.iter().filter(|f| GATE.contains(&f.kind)) {
        let place = (w.track.segment_by_id(f.seg)).map_or(String::new(), |g| w.place(g, f.s));
        println!("{}: {} ({place})", f.kind, f.how);
    }
    tally(name, &found)
}

/// Names the lap in the process that has it (a process has one lap).
const LAP: &str = "MINECART_FAULTS_LAP";

/// Nothing floats, no post stands in the air or holds nothing, no timber is drawn twice or
/// stands in the cart's way, and every set has rock over it: on every lap of the yard (user,
/// 2026-12-17 and 2026-12-24: "they clip", posts "that aren't touching the ground", sets that
/// "aren't supporting anything").
#[test]
fn no_timber_fault_on_any_lap() {
    if let Ok(name) = std::env::var(LAP) {
        println!("{}", timber_faults(&name).0);
        return;
    }
    // Every lap in a process of its own, side by side.
    let runs: Vec<_> = minecart_gen::yard::LAPS
        .iter()
        .map(|lap| {
            let run = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "plugins::faults::no_timber_fault_on_any_lap",
                    "--nocapture",
                ])
                .env(LAP, lap.name)
                .stdout(std::process::Stdio::piped())
                .spawn()
                .unwrap();
            (lap.name, run)
        })
        .collect();
    let mut faults = Vec::new();
    for (name, run) in runs {
        let out = run.wait_with_output().unwrap();
        let said = String::from_utf8_lossy(&out.stdout).into_owned();
        let known = tally(name, &[]).1;
        if !out.status.success() || !said.lines().any(|l| l == known) {
            println!("{said}\nknown: {known}");
            faults.push(name);
        }
    }
    assert!(faults.is_empty(), "{faults:?}");
}

/// The same in the mines of the app's realism tests and nine more seeds.
#[test]
fn no_timber_fault_in_a_mine() {
    let seeds = [
        13466426571386268339u64,
        14519638718076575443,
        1,
        4,
        7,
        11,
        23,
        42,
        // (A jump inside a cavern at 797 m; a switch inside one at 797 and at 850 m.)
        101,
        105,
        113,
    ];
    let wrong: Vec<String> = std::thread::scope(|scope| {
        let runs: Vec<_> = seeds
            .map(|seed| scope.spawn(move || timber_faults(&format!("mine:{seed}"))))
            .into_iter()
            .collect();
        (runs.into_iter())
            .map(|run| run.join().unwrap())
            .filter(|(found, known)| found != known)
            .map(|(found, known)| format!("found {found} known {known}"))
            .collect()
    });
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// What the rock's field and its mesh say at a place, and whose carve the air under it is:
/// `MINECART_PROBE=mine:1 MINECART_PROBE_S=990 cargo test -p minecart a_probe -- --nocapture`.
#[test]
fn a_probe() {
    let Ok(name) = std::env::var("MINECART_PROBE") else {
        return;
    };
    let s: f64 = std::env::var("MINECART_PROBE_S").unwrap().parse().unwrap();
    let mut w = World::of(&name, s + 300.0);
    w.focus(s, s);
    for seg in (w.track.drawn_segments()).filter(|g| g.contains(s) || g.contains(s - 3.0)) {
        let f = seg.eval(s.clamp(seg.s_start(), seg.s_end()));
        println!(
            "segment {:?} {:?} stub {} at {:.1?}",
            seg.id, seg.piece, seg.stub, f.pos
        );
        let mut line = String::new();
        for k in 0..45 {
            let p = f.pos - DVec3::Y * (k as f64);
            line.push(if w.field.solid_at(p) { '#' } else { '.' });
        }
        println!("  down, a metre a sign: {line}");
        for side in [-1.0, 1.0] {
            let mut line = String::new();
            for k in 0..45 {
                let p = f.pos + DVec3::Y + f.right * (side * k as f64);
                line.push(if w.field.solid_at(p) { '#' } else { '.' });
            }
            println!("  to the side {side}: {line}");
        }
        let opens = w.opens();
        for sp in opens.caverns(seg, 0.0, f64::MAX) {
            let (pitch, n) = super::ballast::bent_pitch(&sp);
            println!(
                "  trestle {} of {:.1} to {:.1}: {:.1} to {:.1}, {n} bays of {pitch:.3}, a frame at {:.2}",
                sp.index,
                seg.s_start(),
                seg.s_end(),
                sp.s0,
                sp.s1,
                sp.s0 + ((s - sp.s0) / pitch).round() * pitch
            );
        }
        for d in [-40.0, -20.0, -10.0, 0.0, 10.0, 20.0, 40.0f64] {
            let q = s + d;
            let Some(g) = w.track.drawn_segments().find(|g| g.contains(q)) else {
                continue;
            };
            let fq = g.eval(q);
            let place = w.field.carve.halls.place(g.id, q, fq.pos, 0.0);
            let down = w.field.wall_hit(fq.pos - DVec3::Y * 0.2, -DVec3::Y, 60.0);
            println!(
                "  at {q:.0}: {:?} open {:?} place {place:?} air under {:?}",
                g.piece,
                opens.open_kind(g, q),
                down.map(|h| (fq.pos.y - h.y).round())
            );
        }
        for (i, h) in w.field.carve.halls.halls.iter().enumerate() {
            println!(
                "  hall {i}: span {:?} owners {} lo {:.0?} hi {:.0?}",
                h.span,
                h.owners.len(),
                h.lo,
                h.hi
            );
        }
        let mut q = 0.0;
        let mut last = None;
        while q < s + 600.0 {
            let sp = w.space.open_at(q);
            if sp != last {
                println!("  from {q:.0}: {sp:?}");
                last = sp;
            }
            q += 1.0;
        }
        // Other track near the place.
        for g in w.track.segments() {
            let mut q = g.s_start();
            let mut best: Option<(f64, f64, DVec3)> = None;
            while q < g.s_end() {
                let pq = g.eval(q).pos;
                let d = pq.distance(f.pos);
                if (q - s).abs() > 60.0 && d < 70.0 && best.is_none_or(|b| d < b.0) {
                    best = Some((d, q, pq));
                }
                q += 2.0;
            }
            if let Some((d, q, pq)) = best {
                let place = w.field.carve.halls.place(g.id, q, pq, 0.0);
                println!(
                    "  near: {:?} at {q:.0}, {d:.0} m away at {pq:.0?}, show {:?} stub {} open {:?} place {place:?}",
                    g.piece, g.show, g.stub, opens.open_kind(g, q)
                );
            }
        }
        // Whose carve the air 10 m under the rails is.
        let p = f.pos - DVec3::Y * 10.0;
        let mut by: Vec<(f64, f64, String)> = Vec::new();
        for i in w.field.carve.candidates(p - DVec3::ONE, p + DVec3::ONE) {
            let d = w.field.density_among(&[i], p);
            let n = &w.field.carve.samples[i as usize];
            if d < 0.0 {
                let on = w
                    .track
                    .segment_by_id(n.seg)
                    .map(|g| format!("{:?}", g.piece));
                by.push((n.s, d, format!(
                    "{on:?} at {:.0?} radius {:.1} floor {:.1} axis {:.1} slot {:.1} open top {} big {:.2} live {}",
                    n.pos, n.radius, n.floor, n.axis, n.slot_hw, n.open_top, n.big, n.live
                )));
            }
        }
        by.sort_by(|a, b| a.0.total_cmp(&b.0));
        println!("  air 10 m under is carved by {} pills", by.len());
        for (s, d, what) in by.iter().step_by((by.len() / 8).max(1)) {
            println!("    s {s:.0} density {d:.1}: {what}");
        }
        let cell = w.density.cell_size;
        for k in [0.0, 10.0, 20.0, 30.0] {
            let p = f.pos - DVec3::Y * k;
            let c = minecart_gen::mesh::ChunkCoord::of_point(w.field.to_grid(p), cell);
            let m = w.rock(c);
            let by_s: Vec<_> = (w.track.segments())
                .flat_map(|g| {
                    w.field
                        .chunks_of_segment(g.id)
                        .into_iter()
                        .map(move |x| (g.id, x))
                })
                .filter(|(_, x)| x.0 == c)
                .map(|(id, x)| (id, x.1.round(), x.2.round()))
                .collect();
            println!(
                "  {k} m down: chunk {c:?}, {} triangles, asked for by {by_s:?}",
                m.positions.len() / 3
            );
        }
    }
}
