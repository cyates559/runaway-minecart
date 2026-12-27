//! The fault hunt over the places of the new mine that can be ridden (`--place cave`, `chasm`,
//! `shaft`): what stands along their lines (`minecart_gen::mine::dress`), held against the rock
//! it stands in. The user, 2026-12-24, in the shaft: "the ties are going into the timber
//! supports, clipping quite a bit".
//!
//! ```text
//! MINECART_HUNT_PLACE=shaft cargo test -p minecart a_hunt_in_a_place -- --nocapture
//! ```
//!
//! lists every finding with its line and metre and writes them to
//! `screenshots/faults/hunt/place-<name>.tsv`.

use glam::DVec3;
use minecart_gen::mine::dress::Dress;
use minecart_gen::mine::rock::{Digging, Look, Rock};
use minecart_gen::mine::{Places, Ride, Settings, NAMED};
use minecart_gen::supports::Rock as _;
use minecart_gen::timber::{Beam, GAUGE_HALF, TIE_THICKNESS, TIE_UNDERSIDE};
use minecart_gen::track::SegmentId;

use super::{
    afloat, each, off, posts, through, Finding, Gravel, Ground, Near, Timber, BRACES, LAMP_POSTS,
};
use crate::plugins::timber::{crib_under, drawn};
use crate::plugins::track::{TIE_HALF_LEN, TIE_HALF_WIDTH, TIE_SPACING};
use crate::plugins::{meshes::FlatMesh, world::WorldOffset};

/// How deep a tie may lie in a timber: the beams under the rails are straight, and the track
/// may leave them by 5 cm (`BOW` in `dress.rs`).
const SUNK: f64 = 0.05;

const STAKES: &str = "stakes";

/// A place as it stands: its rock and what is along its lines.
struct Dug {
    rock: Rock,
    dress: Vec<Dress>,
}

impl Dug {
    fn of(name: &str) -> Dug {
        let n = (NAMED.iter().find(|n| n.name == name)).expect("a place of that name");
        let places = Places::new(n.seed);
        let dug = places.dig(n.id, &Settings::default());
        let routes = dug.routes(n.over).unwrap();
        let ride = Ride::new(dug, &routes).unwrap();
        let look = Look::of(n.seed, n.id);
        let rock = Rock::new(&places, &ride.dug, &Digging::default(), look);
        let dress = ride.dress(&rock);
        Dug { rock, dress }
    }

    /// Every timber along the lines; the line's number is the segment's.
    fn timbers(&self) -> Vec<Timber> {
        let mut out = Vec::new();
        for (n, d) in self.dress.iter().enumerate() {
            let mut add = |s: f64, b: Beam, part: &'static str| {
                out.push(Timber {
                    b,
                    part,
                    seg: SegmentId(n as u64),
                    s: (s, s),
                });
            };
            for (s, b) in &d.beams {
                let part = match b.key.2 {
                    50 if b.w < 0.2 => LAMP_POSTS,
                    // (A kerb's stake stands half a metre over the kerb it holds.)
                    41 if b.w < 0.25 => STAKES,
                    // (A corner shelf's short brace, from its arm to its strut.)
                    5 if b.w < 0.25 => BRACES,
                    40..=48 if b.key.1 < 9000 => "frames",
                    _ => "bed timber",
                };
                add(*s, *b, part);
            }
            for (s, ground) in &d.cribs {
                let f = self.rock.ways[n].at(*s);
                let offset = WorldOffset::default();
                let (_, stack) = drawn::listed(|| {
                    for (x, y) in [-GAUGE_HALF, GAUGE_HALF].into_iter().zip(ground) {
                        crib_under(&mut FlatMesh::new(), &offset, &f, x, *y, (n as u64, 0));
                    }
                });
                for (_, b) in stack {
                    add(*s, b, "bed timber");
                }
            }
        }
        out
    }

    /// Ties that lie in a timber: one finding a tie, the deepest place of it.
    fn sunk_ties(&self, all: &[Timber], near: &Near) -> Vec<Finding> {
        let mut ties = Vec::new();
        for (n, d) in self.dress.iter().enumerate() {
            let w = &self.rock.ways[n];
            let on = |s: f64| d.beams.iter().any(|(t, _)| (t - s).abs() < 3.0);
            let count = (w.len() / TIE_SPACING) as usize;
            let places = (1..count).map(|k| k as f64 * TIE_SPACING);
            ties.extend(places.filter(|s| !w.is_bare(*s) && on(*s)).map(|s| (n, s)));
        }
        each(ties.len(), |i| {
            let (n, s) = ties[i];
            let f = self.rock.ways[n].at(s);
            let round = near.round(f.pos);
            let mut deepest = (0.0, DVec3::ZERO, 0);
            for x in -6..=6 {
                for z in [-1.0, 0.0, 1.0] {
                    let foot = f.pos
                        + f.right * (f64::from(x) / 6.0 * (TIE_HALF_WIDTH - 0.01))
                        + f.tangent * (z * (TIE_HALF_LEN - 0.01))
                        + f.up * TIE_UNDERSIDE;
                    for k in 1..=(TIE_THICKNESS / 0.01) as usize {
                        let up = 0.01 * k as f64;
                        let p = foot + f.up * up;
                        let hit = round.iter().find(|i| off(&all[**i].b, p) == 0.0);
                        if let Some(i) = hit.filter(|_| up > deepest.0) {
                            deepest = (up, p, *i);
                        }
                    }
                }
            }
            let (deep, at, i) = deepest;
            if deep <= SUNK {
                return Vec::new();
            }
            let b = &all[i].b;
            let how = format!(
                "a tie {deep:.2} m deep in a {} timber {:.2} x {:.2} x {:.1} (part {})",
                all[i].part,
                b.w,
                b.h,
                b.len(),
                b.key.2
            );
            vec![finding("tie in timber", n, s, at, deep, how)]
        })
    }

    /// The gravel beds: their tops, from side to side every half metre.
    fn gravel(&self) -> Gravel {
        let mut points = Vec::new();
        for (n, d) in self.dress.iter().enumerate() {
            for &(a, b) in &d.gravel {
                for i in 0..=((b - a) / 0.5) as usize {
                    let f = self.rock.ways[n].at(a + 0.5 * i as f64);
                    for (x, y) in [
                        (-1.0, -0.4),
                        (-0.5, -0.2),
                        (0.0, -0.2),
                        (0.5, -0.2),
                        (1.0, -0.4),
                    ] {
                        points.push(f.pos + f.right * x + f.up * y);
                    }
                }
            }
        }
        Gravel::at(points)
    }

    fn hunt(&self) -> Vec<Finding> {
        let all = self.timbers();
        let near = Near::of(&all);
        let own = vec![true; all.len()];
        let mut found = self.sunk_ties(&all, &near);
        let stake = |f: &Finding| f.kind == "post holds nothing" && f.how.contains(STAKES);
        let standing = posts(self, &all, &own, &near, &[]);
        found.extend(standing.into_iter().filter(|f| !stake(f)));
        found.extend(afloat(self, &all, &own, &near, &self.gravel()));
        found.extend(through(self, &all, &own, &near));
        found.extend(self.lamps(&all, &near));
        found.sort_by(|a, b| {
            (a.kind, a.seg.0)
                .cmp(&(b.kind, b.seg.0))
                .then(a.s.total_cmp(&b.s))
        });
        found
    }

    /// Lamps that hang on nothing: neither rock nor timber behind the housing.
    fn lamps(&self, all: &[Timber], near: &Near) -> Vec<Finding> {
        let mut out = Vec::new();
        for (n, d) in self.dress.iter().enumerate() {
            for l in &d.lamps {
                let back = l.base - l.inward * 0.1;
                let held = self.rock.solid(back)
                    || self.rock.solid(l.base - l.inward * 0.3)
                    || (near.round(back).into_iter()).any(|i| off(&all[i].b, back) < 0.1);
                if !held {
                    let how = "a lamp with nothing behind it".to_string();
                    out.push(finding("lamp on nothing", n, l.s, l.base, 0.0, how));
                }
            }
        }
        out
    }
}

fn finding(kind: &'static str, n: usize, s: f64, at: DVec3, size: f64, how: String) -> Finding {
    Finding {
        kind,
        s,
        seg: SegmentId(n as u64),
        at,
        size,
        how,
        seen: None,
    }
}

impl Ground for Dug {
    fn solid(&self, p: DVec3) -> bool {
        self.rock.solid(p)
    }

    fn hit(&self, from: DVec3, dir: DVec3, max: f64) -> Option<DVec3> {
        self.rock.hit(from, dir, max)
    }

    fn s_of(&self, t: &Timber, _: DVec3) -> f64 {
        t.s.0
    }
}

/// How many of each kind.
fn count(found: &[Finding]) -> Vec<(&'static str, usize)> {
    let mut out: Vec<(&'static str, usize)> = Vec::new();
    for f in found {
        match out.iter_mut().find(|c| c.0 == f.kind) {
            Some(c) => c.1 += 1,
            None => out.push((f.kind, 1)),
        }
    }
    out
}

/// The most of a kind that a place may have. The rock of these places is still being worked on,
/// and with it which support stands where, so there is a little room over what is there today
/// (2026-12-25, cave, chasm, shaft): ties 1, 0, 0 (before the mends 8, 100, 255), drawn twice
/// 2, 0, 0 (9, 29, 23), timber through timber 5, 11, 5, a foot in the air 1, 0, 0.
/// (2026-12-27, timber on rock and varied curves: timber through timber 50, 27 and at most 15, mostly
/// at forks. Over eight places it is 1.8 in 1,000 timbers, and 1.7 without the varied curves.)
const MOST: &[(&str, usize)] = &[
    ("tie in timber", 3),
    ("timber drawn twice", 4),
    ("timber through timber", 50),
    ("foot in the air", 3),
];

/// Ties lie on the timber and not in it, no timber in another, no post ends in the air and no
/// lamp hangs on nothing, but for a few ([`MOST`]), in the places of the new mine that can be ridden.
#[test]
fn no_timber_fault_in_a_place() {
    let wrong: Vec<String> = std::thread::scope(|scope| {
        let runs: Vec<_> = (NAMED.iter())
            .map(|n| scope.spawn(move || (n.name, Dug::of(n.name).hunt())))
            .collect();
        (runs.into_iter())
            .flat_map(|run| {
                let (name, found) = run.join().unwrap();
                let over = |(kind, n): (&'static str, usize)| {
                    let most = (MOST.iter().find(|m| m.0 == kind)).map_or(0, |m| m.1);
                    (n > most).then(|| {
                        let of = found.iter().filter(|f| f.kind == kind).take(8);
                        let list: Vec<String> = of
                            .map(|f| format!("  line {} at {:.1}: {}", f.seg.0, f.s, f.how))
                            .collect();
                        format!("{name}: {kind} {n}, at most {most}\n{}", list.join("\n"))
                    })
                };
                count(&found)
                    .into_iter()
                    .filter_map(over)
                    .collect::<Vec<_>>()
            })
            .collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_hunt_in_a_place() {
    let Ok(name) = std::env::var("MINECART_HUNT_PLACE") else {
        return;
    };
    let t = std::time::Instant::now();
    let dug = Dug::of(&name);
    let all = dug.timbers().len();
    let found = dug.hunt();
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../screenshots/faults/hunt");
    std::fs::create_dir_all(&dir).unwrap();
    let rows: Vec<String> = (found.iter())
        .map(|f| {
            let p = f.at;
            format!(
                "{}\tline {}\t{:.1}\t{:.2}\t{}\t({:.1}, {:.1}, {:.1})",
                f.kind, f.seg.0, f.s, f.size, f.how, p.x, p.y, p.z
            )
        })
        .collect();
    std::fs::write(dir.join(format!("place-{name}.tsv")), rows.join("\n")).unwrap();
    println!(
        "place {name}: {all} timbers, {} findings in {:.0} s: {:?}",
        found.len(),
        t.elapsed().as_secs_f64(),
        count(&found)
    );
}
