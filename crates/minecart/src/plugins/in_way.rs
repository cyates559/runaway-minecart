//! What lies in the way on the lines of the endless mine (round `mine-obstacles`,
//! `minecart_gen::mine::in_way`), as a place draws it and as a wreck hits it: missing rails with
//! the timber under them broken, rocks fallen on one rail, boulders on closed lanes. The looks are
//! those of the test yard (`hazard_dress`, `bite`, `fallen`); here it is said which stretch of a
//! line draws what, and on which ground it lies. The cart full of TNT is `tnt_cart`'s.

use std::borrow::Cow;

use bevy::prelude::*;
use glam::DVec3;
use minecart_gen::bite::{bitten, Bite, BrokenEnd};
use minecart_gen::density::DensityParams;
use minecart_gen::mine::dress::Dress;
use minecart_gen::mine::in_way::What;
use minecart_gen::mine::joined::Joined;
use minecart_gen::mine::rock::Way;
use minecart_gen::timber::{
    Beam, CAP_HALF, CRIB_TIMBER, GAUGE_HALF, RAIL_HEIGHT, TIE_UNDERSIDE, TIMBER,
};
use minecart_gen::track::{Hazard, Segment, Show, Side, Stop, Thing};

use super::hazard_dress::{boulders, rock_faces, tie_state, RockFace, TieState};
use super::meshes::FlatMesh;
use super::place::{segment, LINE_NO};
use super::terrain::BallastLook;
use super::timber::SHIM_MIN;
use super::tnt_cart::FullCart;
use super::track::{fallen_rock_color, TIE_HALF_LEN, TIE_HALF_WIDTH, TIE_SPACING};
use super::world::WorldOffset;

/// So much of the line is known round a thing, metres.
const ROUND: f64 = 12.0;
/// The timber this far before and past a missing rail is looked at for what is broken, metres.
const TIMBER_NEAR: f64 = 10.0;
/// From and to where over the rails the ground is looked for, metres.
const GROUND: (f64, f64) = (1.0, -3.0);
/// The rocks this near to a crash are there for the wreck, metres.
const WRECK: f64 = 70.0;

/// One thing on a line.
pub struct Lying {
    pub what: What,
    /// The line round it, with it as the hazards.
    pub seg: Segment,
    /// Where the track itself is another because of it, or it lies: one stretch draws all that.
    pub span: (f64, f64),
}

impl Lying {
    fn of(way: &Way, line: usize, what: What) -> Self {
        let hazards = what.hazards();
        let lo = hazards.iter().map(|h| h.s0).fold(f64::INFINITY, f64::min);
        let hi = (hazards.iter().map(|h| h.s1)).fold(f64::NEG_INFINITY, f64::max);
        let (a, b) = ((lo - ROUND).max(0.0), (hi + ROUND).min(way.len()));
        let mut seg = segment(LINE_NO + line as u64, way.even(a, b, 0.0), &[], false);
        // (A stop has its lantern on a track that is drawn and not ridden.)
        seg.show = Show::Drawn;
        seg.hazards = hazards;
        let span = match &what {
            // Its ties go missing from 8 m before it on.
            What::Passed(w) if matches!(w.thing, Thing::Gap { .. }) => (w.z0 - 9.0, w.z1 + 1.5),
            What::Passed(w) => (w.z0 - 2.0, w.z1 + 2.0),
            What::Closed(s) => {
                let rock = boulders(&seg).map(|b| b.far).fold(s.z, f64::max);
                (s.z - 2.5, rock + 2.5)
            }
        };
        Self { what, seg, span }
    }

    /// Everything on a line: also the stops that are nothing but a stop.
    fn all(way: &Way, line: usize) -> impl Iterator<Item = Lying> + '_ {
        let shut = |z: f64| {
            let own = |w: &&What| matches!(w, What::Closed(s) if s.z == z);
            let what = way.in_way.iter().find(own).copied();
            what.unwrap_or(What::Closed(Stop::at(z, 0.0)))
        };
        let passed = way.in_way.iter().copied();
        (way.stops.iter().map(move |z| shut(*z)))
            .chain(passed.filter(|w| matches!(w, What::Passed(_))))
            .map(move |what| Lying::of(way, line, what))
    }

    /// The faces of its rocks where they lie.
    pub fn faces(&self, rock: &Joined, way: &Way) -> Vec<RockFace> {
        let floor = |s: f64, x: f64| ground(rock, way, s, x).unwrap_or(TIE_UNDERSIDE);
        rock_faces(&self.seg, f64::NEG_INFINITY, f64::INFINITY, &floor)
    }

    /// Its rocks, drawn: the walls' own rock.
    pub fn rocks(&self, rock: &Joined, way: &Way, offset: &WorldOffset) -> Option<Mesh> {
        let paint = DensityParams::default();
        let mut m = FlatMesh::new();
        for face in self.faces(rock, way) {
            let p = face.p.map(|q| offset.render(q));
            let mid = (p[0] + p[1] + p[2]) / 3.0;
            let color = fallen_rock_color(&paint, &face);
            m.tri(p[0], p[1], p[2], color, mid + face.normal.as_vec3());
        }
        (!m.is_empty()).then(|| m.build())
    }

    /// The cart full of TNT, if it is one, with what fell out of it where it lies: on the ties,
    /// on the gravel or the cribs there are, else on the rock.
    pub fn tnt(&self, rock: &Joined, way: &Way, dress: &Dress) -> Option<FullCart> {
        let What::Closed(stop) = self.what else {
            return None;
        };
        let cart = stop.tnt()?;
        let look = BallastLook::default();
        let floor = |s: f64, x: f64| {
            let tie = (s / TIE_SPACING).round() * TIE_SPACING;
            if (s - tie).abs() < TIE_HALF_LEN && x.abs() < TIE_HALF_WIDTH {
                return -RAIL_HEIGHT;
            }
            let rock = ground(rock, way, s, x).unwrap_or(GROUND.1).min(0.0);
            if !dress.gravel.iter().any(|g| s > g.0 && s < g.1) {
                let crib = |c: &(f64, _)| crib_top((s - c.0).abs(), x.abs() - GAUGE_HALF);
                return dress.cribs.iter().filter_map(crib).fold(rock, f64::max);
            }
            let (top, foot) = (look.top_half_width, look.foot_half_width);
            let down = ((x.abs() - top) / (foot - top)).clamp(0.0, 1.0);
            let bed = look.top_below_rail + down * (look.foot_below_rail - look.top_below_rail);
            rock.max(-bed)
        };
        Some(FullCart::of(&self.seg, stop.z, cart, &floor))
    }

    /// Spots by which it is known whether it can be seen.
    pub fn spots(&self) -> Vec<DVec3> {
        let f = self.seg.eval(self.what.at());
        let tops = boulders(&self.seg).map(|b| {
            let f = self.seg.eval(0.5 * (b.near + b.far));
            f.pos + f.up * b.boulder.high()
        });
        let tnt = matches!(self.what, What::Closed(s) if s.tnt().is_some());
        // (The heap of a cart full of TNT, 0.7 m past where it closes the track.)
        let heap = tnt.then(|| f.pos + f.tangent * 0.7 + f.up * 1.3);
        tops.chain(heap).chain([f.pos + f.up * 0.3]).collect()
    }
}

/// How high a crib ([`crib_under`]) is under a spot this far along the line from its middle, and
/// this far out from the rail it stands under. `None` beside it. Its two topmost courses, each as
/// if it had no gaps: what lies on them bridges those.
///
/// [`crib_under`]: super::timber::crib_under
pub(super) fn crib_top(along: f64, out: f64) -> Option<f64> {
    let top = TIE_UNDERSIDE - TIMBER - SHIM_MIN;
    let near = 0.32 + 0.5 * CRIB_TIMBER;
    if along < 0.6 && out < near {
        Some(top)
    } else if along < near && out < 0.52 {
        Some(top - CRIB_TIMBER)
    } else {
        None
    }
}

/// How high the rock is over the rails under (or beside) a spot of a line, `x` metres to the
/// right. `None` where there is none near.
pub fn ground(rock: &Joined, way: &Way, s: f64, x: f64) -> Option<f64> {
    const STEP: f64 = 0.1;
    let f = way.at(s.clamp(0.0, way.len()));
    let from = f.pos + f.right * x;
    let n = ((GROUND.0 - GROUND.1) / STEP).round() as usize;
    (0..=n)
        .map(|k| GROUND.0 - STEP * k as f64)
        .find(|y| rock.deep(from + f.up * *y) > 0.0)
}

/// What a line is drawn from: what stands along it, less what broke with a missing rail, and
/// what lies on it.
pub struct OnLine<'a> {
    pub dress: Cow<'a, Dress>,
    pub lying: Vec<Lying>,
    /// The missing rails with timber under them.
    pub bites: Vec<Bite>,
    /// The broken ends of that timber, by metres of the line.
    pub broken: Vec<(f64, BrokenEnd)>,
}

impl<'a> OnLine<'a> {
    pub fn of(way: &Way, line: usize, dress: &'a Dress) -> Self {
        let lying: Vec<Lying> = Lying::all(way, line).collect();
        let on_gravel = |s: f64| dress.gravel.iter().any(|g| s > g.0 && s < g.1);
        let bites: Vec<Bite> = (lying.iter())
            .flat_map(|l| Bite::all(&l.seg))
            .filter(|b| !on_gravel(0.5 * (b.s0 + b.s1)))
            .collect();
        let mut own = Self {
            dress: Cow::Borrowed(dress),
            lying,
            bites,
            broken: Vec::new(),
        };
        for b in own.bites.clone() {
            own.breaks(way, &b);
        }
        own
    }

    /// Takes from the timber what is gone with one missing rail.
    fn breaks(&mut self, way: &Way, bite: &Bite) {
        let mid = 0.5 * (bite.s0 + bite.s1);
        let near = |s: f64| s > bite.s0 - TIMBER_NEAR && s < bite.s1 + TIMBER_NEAR;
        let dress = self.dress.to_mut();
        // A lamp that stood on the lost end of a cap, and its post.
        let mut posts = Vec::new();
        dress.lamps.retain(|l| {
            let f = way.at(l.s);
            let x = (l.base - f.pos).dot(f.right) * bite.side;
            let gone = l.open && bite.takes_frame(l.s) && x > 0.0 && x < CAP_HALF + 0.4;
            if gone {
                posts.push(9000 + (l.s * 10.0) as u64);
            }
            !gone
        });
        let post = |b: &Beam| b.key.2 == 50 && posts.contains(&b.key.1);
        let (some, mut rest): (Vec<_>, Vec<_>) = std::mem::take(&mut dress.beams)
            .into_iter()
            .filter(|(_, b)| !post(b))
            .partition(|(s, _)| near(*s));
        let whole: Vec<Beam> = some.iter().map(|b| b.1).collect();
        let eval = |s: f64| way.at(s.clamp(0.0, way.len()));
        let left = bitten(&eval, std::slice::from_ref(bite), &whole);
        // What is as it was stays with its own stretch; what is broken goes with the thing.
        rest.extend(some.iter().filter(|b| left.beams.contains(&b.1)).copied());
        let cut = left.beams.iter().filter(|b| !whole.contains(b));
        rest.extend(cut.map(|b| (mid, *b)));
        rest.sort_by(|a, b| a.0.total_cmp(&b.0));
        dress.beams = rest;
        self.broken.extend(left.ends.into_iter().map(|e| (mid, e)));
    }

    /// What the track itself is another for, between two metres of the line.
    pub fn hazards(&self, a: f64, b: f64) -> impl Iterator<Item = Hazard> + '_ {
        (self.lying.iter())
            .filter(move |l| l.span.0 < b && l.span.1 > a)
            .flat_map(|l| l.seg.hazards.iter().copied())
            .filter(|h| h.boulder().is_some() || h.side().is_some() || h.rails_end().is_some())
    }

    /// Whether the blocking under the rail at `x` went with it.
    pub fn lost(&self, s: f64, x: f64) -> bool {
        (self.bites.iter()).any(|b| b.takes_frame(s) && b.side * x > 0.0)
    }

    /// From where to where across the track tie `k` reaches, seen from afar; `None` if it is gone.
    pub fn tie(&self, seg: &Segment, s: f64, k: u64) -> Option<(f64, f64)> {
        let w = TIE_HALF_WIDTH;
        let edge = (self.bites.iter()).find_map(|b| Some((b.side, b.tie_reach(s)?)));
        match (edge, tie_state(seg, s, k)) {
            (Some((side, reach)), _) if side < 0.0 => Some((-reach, w)),
            (Some((_, reach)), _) => Some((-w, reach)),
            (_, TieState::Missing) => None,
            (_, TieState::Half(Side::Left)) => Some((-w, 0.1)),
            (_, TieState::Half(Side::Right)) => Some((-0.1, w)),
            _ => Some((-w, w)),
        }
    }
}

/// What is left of a stretch where some others are taken out of it.
pub fn left_of((a, b): (f64, f64), voids: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut left = vec![(a, b)];
    for &(lo, hi) in voids {
        left = (left.into_iter())
            .flat_map(|(a, b)| [(a, b.min(lo)), (a.max(hi), b)])
            .filter(|(a, b)| b - a > 1e-6)
            .collect();
    }
    left
}

/// The boulders and fallen rocks near a spot, for a wreck to hit: each lot about a spot of its
/// own, triangle by triangle.
pub fn rocks_near(rock: &Joined, at: DVec3) -> Vec<(DVec3, Vec<[f32; 3]>)> {
    let mut out = Vec::new();
    for (line, way) in rock.ways.iter().enumerate() {
        for what in &way.in_way {
            let mid = way.at(what.at()).pos;
            if mid.distance(at) > WRECK {
                continue;
            }
            let faces = Lying::of(way, line, *what).faces(rock, way);
            let corners = faces.iter().flat_map(|f| f.p);
            let all: Vec<[f32; 3]> = corners.map(|p| (p - mid).as_vec3().to_array()).collect();
            if !all.is_empty() {
                out.push((mid, all));
            }
        }
    }
    out
}

#[cfg(test)]
pub(super) mod tests {
    use std::collections::{BTreeMap, HashMap};
    use std::sync::Arc;

    use minecart_gen::bite::LEAST_GAP;
    use minecart_gen::mine::net::Net;
    use minecart_gen::mine::rock::{Digging, Look, Rock};
    use minecart_gen::mine::{Id, Places, Settings};

    use super::super::place::{draw_track_by, Stretch};
    use super::*;

    /// Places with something of every kind on their lines (`MINECART_IN_WAY=5-8` looks at one
    /// place of each of these mines instead, and says what it finds).
    /// The last one is there for its missing rails over timber: the others' are on gravel.
    const PLACES: [(u64, Id); 5] = [
        (1, (1, 0, 3)),
        (7, (1, 0, 3)),
        (7, (1, 1, 7)),
        (9, (0, 0, 9)),
        (12, (0, 0, 2)),
    ];

    pub(in super::super) type Tri = [DVec3; 3];

    pub(in super::super) fn triangles(t: &Stretch, m: &Mesh) -> Vec<Tri> {
        let at = m.attribute(Mesh::ATTRIBUTE_POSITION).expect("positions");
        let at: Vec<DVec3> = (at.as_float3().expect("of three").iter())
            .map(|p| t.mid + Vec3::from(*p).as_dvec3())
            .collect();
        at.as_chunks::<3>().0.to_vec()
    }

    /// Whether a straight look from `from` along `way` meets one of them within `far` metres.
    pub(in super::super) fn meets(all: &[Tri], from: DVec3, way: DVec3, far: f64) -> bool {
        all.iter().any(|[a, b, c]| {
            let (u, v) = (*b - *a, *c - *a);
            let p = way.cross(v);
            let det = u.dot(p);
            if det.abs() < 1e-12 {
                return false;
            }
            let t = from - *a;
            let (x, q) = (t.dot(p) / det, t.cross(u));
            let (y, z) = (way.dot(q) / det, v.dot(q) / det);
            x >= 0.0 && y >= 0.0 && x + y <= 1.0 && (0.0..=far).contains(&z)
        })
    }

    /// A spot by the track: metres to the right, up from the rails, along the line.
    pub(in super::super) fn on(way: &Way, near: f64, p: DVec3) -> DVec3 {
        let mut s = near;
        for _ in 0..6 {
            let f = way.at(s);
            s += (p - f.pos).dot(f.tangent);
        }
        let f = way.at(s);
        DVec3::new((p - f.pos).dot(f.right), (p - f.pos).dot(f.up), s)
    }

    /// Everything about one place that is wrong, and how many of each kind there are.
    fn look(seed: u64, id: Id) -> (Vec<String>, BTreeMap<String, usize>) {
        let places = Places::new(seed);
        let dug = places.dig(id, &Settings::default());
        let (mut wrong, mut kinds) = (Vec::new(), BTreeMap::new());
        if dug.in_way.is_empty() {
            return (wrong, kinds);
        }
        let mut net = Net::of([&dug]).expect("a net");
        let rock = Rock::new(&places, &dug, &Digging::default(), Look::of(seed, id));
        net.dug(id, &rock);
        let rock = Joined::of(vec![Arc::new(rock)]);
        let whole: Vec<(f64, f64)> = rock.ways.iter().map(|w| (0.0, w.len())).collect();
        let dress: Vec<Dress> = (0..whole.len()).map(|n| rock.dress(n, whole[n])).collect();
        let drawn = draw_track_by(&rock, &dress, &whole, |t| {
            let of = [&t.rails, &t.wood, &t.far].map(|m| triangles(&t, m));
            (t.mid, of)
        });
        for (line, way) in rock.ways.iter().enumerate() {
            let own = OnLine::of(way, line, &dress[line]);
            for l in &own.lying {
                if matches!(l.what, What::Closed(s) if s.boulder().is_none()) {
                    continue;
                }
                let here = format!("mine {seed} {id:?} line {line} {:?}", l.what);
                let mut say = |what: String| wrong.push(format!("{here}: {what}"));
                let mid = way.at(l.what.at()).pos;
                let near = |far: f64| drawn.iter().filter(move |d| d.0.distance(mid) < far);
                // What the cart meets is what is drawn.
                let host = net.line((id, line)).expect("the line");
                for h in &l.seg.hazards {
                    if !host
                        .meets
                        .iter()
                        .any(|m| m.1.kind == h.kind && m.1.s0 == h.s0)
                    {
                        say(format!("the cart does not meet {h:?}"));
                    }
                }
                // Its rocks: each face once near by and once from afar, on rock that is there.
                let faces = l.faces(&rock, way);
                let spot = |t: &Tri| {
                    let m = (t[0] + t[1] + t[2]) / 3.0;
                    (m * 200.0).round().as_i64vec3().to_array()
                };
                for (n, name) in [(1, "near by"), (2, "from afar")] {
                    let mut seen: HashMap<[i64; 3], usize> = HashMap::new();
                    for t in near(60.0).flat_map(|d| &d.1[n]) {
                        *seen.entry(spot(t)).or_default() += 1;
                    }
                    let times = |f: &RockFace| {
                        let c = spot(&f.p);
                        (0..27)
                            .map(|k| [c[0] + k % 3 - 1, c[1] + k / 3 % 3 - 1, c[2] + k / 9 - 1])
                            .filter_map(|k| seen.get(&k))
                            .sum::<usize>()
                    };
                    let mine = |f: &RockFace| {
                        let c = spot(&f.p);
                        let with = |g: &&RockFace| {
                            let d = spot(&g.p);
                            (0..3).all(|i| (c[i] - d[i]).abs() <= 1)
                        };
                        faces.iter().filter(with).count()
                    };
                    let off = faces.iter().filter(|f| times(f) != mine(f)).count();
                    if off * 100 > faces.len() {
                        say(format!("{off} of {} faces not once {name}", faces.len()));
                    }
                }
                let lowest = std::cell::Cell::new(f64::INFINITY);
                let asked = |s: f64, x: f64| {
                    let y = ground(&rock, way, s, x).unwrap_or(-9.0);
                    lowest.set(lowest.get().min(y));
                    y.max(TIE_UNDERSIDE)
                };
                rock_faces(&l.seg, f64::NEG_INFINITY, f64::INFINITY, &asked);
                if !faces.is_empty() && lowest.get() < -1.6 {
                    say(format!(
                        "no ground, {:?}, held {:?}",
                        dug.kind,
                        rock.parts[0].held[line]
                            .iter()
                            .find(|h| l.what.at() >= h.s0 && l.what.at() <= h.s1)
                            .map(|h| h.by)
                    ));
                }
                let at: Vec<[DVec3; 3]> = (faces.iter())
                    .map(|f| f.p.map(|p| on(way, l.what.at(), p)))
                    .collect();
                // No other line's cart runs into them.
                for (n, w) in rock.ways.iter().enumerate().filter(|x| x.0 != line) {
                    let hit = |p: &DVec3| {
                        (w.samples.iter().step_by(4)).any(|s| {
                            let d = *p - s.frame.pos;
                            d.length_squared() < 9.0
                                && d.dot(s.frame.tangent).abs() < 0.6
                                && d.dot(s.frame.right).abs() < 0.75
                                && (0.0..1.6).contains(&d.dot(s.frame.up))
                        })
                    };
                    if faces.iter().flat_map(|f| &f.p).any(hit) {
                        say(format!("reaches into the way of line {n}"));
                    }
                }
                let kind = match &l.what {
                    What::Closed(s) => {
                        let b = boulders(&l.seg).next().expect("a boulder");
                        let first = (at.iter().flatten())
                            .filter(|p| p.y > 0.05 && p.x.abs() < 0.6)
                            .map(|p| p.z)
                            .fold(f64::INFINITY, f64::min);
                        if (first - b.near).abs() > 0.6 {
                            say(format!("begins at {first:.1}, not {:.1}", b.near));
                        }
                        let warned = s.stop_face().is_some();
                        // Its rails end before it, and none runs through it.
                        let through = f64::midpoint(b.near, b.far);
                        let rails: Vec<Tri> = near(60.0).flat_map(|d| &d.1[0]).copied().collect();
                        for x in [-GAUGE_HALF, GAUGE_HALF] {
                            let f = way.at(through);
                            let from = f.pos + f.right * x + f.up * 0.02;
                            if meets(&rails, from, -f.up, 0.06) {
                                say("a rail runs through it".into());
                            }
                        }
                        // A stop is there only where it warns.
                        let f = way.at(s.z);
                        let wood: Vec<Tri> = near(60.0).flat_map(|d| &d.1[1]).copied().collect();
                        let from = f.pos + f.up * 0.62 - f.tangent * 0.6;
                        if meets(&wood, from, f.tangent, 0.8) != warned {
                            say(format!("a stop: {}", !warned));
                        }
                        format!("boulder {:?} warned {warned}", b.boulder.rails)
                    }
                    What::Passed(w) => match w.thing {
                        Thing::Rocks { fallen, side } => {
                            // There is rock over that rail all along, and none far past it.
                            let over = |p: &&DVec3| p.y > 0.05 && p.x * side.x_sign() < 0.75;
                            let all: Vec<f64> =
                                at.iter().flatten().filter(over).map(|p| p.z).collect();
                            let lo = all.iter().copied().fold(f64::INFINITY, f64::min);
                            let hi = all.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                            if (lo - w.z0).abs() > 0.8 || (hi - w.z1).abs() > 0.8 {
                                say(format!("lies from {lo:.1} to {hi:.1}"));
                            }
                            format!("rocks {fallen:?}")
                        }
                        Thing::Gap { side, ends, .. } => {
                            let bite = own.bites.iter().find(|b| b.s0 == w.z0);
                            for (n, name) in [(0, "near by"), (2, "from afar")] {
                                let all: Vec<Tri> =
                                    near(60.0).flat_map(|d| &d.1[n]).copied().collect();
                                let rail = |s: f64, x: f64| {
                                    let f = way.at(s);
                                    let from = f.pos + f.right * x + f.up * 0.02;
                                    meets(&all, from, -f.up, 0.06)
                                };
                                let x = side.x_sign() * GAUGE_HALF;
                                let steps = ((w.z1 - w.z0) / 0.5) as usize;
                                for k in 5..=steps - 5 {
                                    let s = w.z0 + 0.5 * k as f64;
                                    if rail(s, x) || !rail(s, -x) {
                                        say(format!("the wrong rail {name} at {s:.1}"));
                                    }
                                }
                                if ![w.z0 - 0.3, w.z1 + 0.3].iter().all(|s| rail(*s, x)) {
                                    say(format!("more than it is missing {name}"));
                                }
                            }
                            // Nor the long beam under it. (A bridge's own, lower down, still bears.)
                            for (n, name) in [(1, "near by"), (2, "from afar")] {
                                let Some(b) = bite else { continue };
                                let all: Vec<Tri> =
                                    near(60.0).flat_map(|d| &d.1[n]).copied().collect();
                                let beam = |x: f64, past: f64| {
                                    let f = way.at(0.5 * (b.s0 + b.s1) + past);
                                    let from = f.pos + f.right * x + f.up * -0.12;
                                    meets(&all, from, -f.up, 0.36)
                                };
                                // (A beam across the track, one every 4 m, may lie at one of the
                                // two spots and stays; the long one would be met at both.)
                                let spots = [0.17, 1.4];
                                let gone = spots.iter().any(|s| !beam(b.side * GAUGE_HALF, *s));
                                let kept = spots.iter().all(|s| beam(-b.side * GAUGE_HALF, *s));
                                if !gone || !kept {
                                    say(format!("beams, {name}: gone {gone}, kept {kept}"));
                                }
                            }
                            let under = bite.map(|b| b.how);
                            assert!(w.z1 - w.z0 >= LEAST_GAP);
                            format!("rail {ends:?} over {under:?}")
                        }
                    },
                };
                *kinds.entry(kind).or_default() += 1;
                // The wreck hits what is drawn.
                let hit: usize = rocks_near(&rock, mid)
                    .iter()
                    .filter(|r| r.0 == mid)
                    .map(|r| r.1.len() / 3)
                    .sum();
                if hit != faces.len() {
                    say(format!("{hit} faces for the wreck, {} drawn", faces.len()));
                }
            }
        }
        (wrong, kinds)
    }

    #[test]
    fn what_lies_in_the_way_is_drawn_once_and_where_it_is_met() {
        let many = std::env::var("MINECART_IN_WAY").ok();
        let many = many.map(|n| {
            let (a, b) = n.split_once('-').expect("from-to");
            (a.parse::<u64>().unwrap(), b.parse::<u64>().unwrap())
        });
        let some: Vec<(u64, Id)> = match &many {
            Some((a, b)) => (*a..=*b)
                .map(|k| (k, ((k % 2) as i64, (k / 2 % 2) as i64, (k % 11) as i64 + 1)))
                .collect(),
            None => PLACES.to_vec(),
        };
        let mut wrong = Vec::new();
        let mut all: BTreeMap<String, usize> = BTreeMap::new();
        for (seed, id) in some {
            let (w, kinds) = look(seed, id);
            println!("({seed}, {id:?}): {kinds:?}");
            w.iter().for_each(|x| println!("  {x}"));
            wrong.extend(w);
            for (k, n) in kinds {
                *all.entry(k).or_default() += n;
            }
        }
        println!("{all:#?}");
        assert!(wrong.is_empty(), "{} things wrong", wrong.len());
        assert!(!all.is_empty());
        // Each check above has had something to look at.
        for kind in ["boulder", "rocks", "over None", "over Some"] {
            let met = all.keys().any(|k| k.contains(kind));
            assert!(met || many.is_some(), "no {kind} in these places");
        }
    }

    #[test]
    fn a_stretch_is_cut_round_what_lies_there() {
        let whole = [(20.0, 38.0), (59.0, 61.0)];
        let at = super::super::place::cuts((0.0, 100.0), whole.into_iter());
        assert!(at[0] == 0.0 && at[at.len() - 1] == 100.0);
        assert!(at.is_sorted());
        for (lo, hi) in whole {
            assert!(at.iter().all(|c| *c <= lo || *c >= hi), "{at:?}");
        }
        assert_eq!(left_of((0.0, 2.0), &[(0.5, 1.0)]), [(0.0, 0.5), (1.0, 2.0)]);
        assert_eq!(left_of((0.0, 2.0), &[(-1.0, 3.0)]), []);
        assert_eq!(left_of((0.0, 2.0), &[(5.0, 6.0)]), [(0.0, 2.0)]);
    }
}
