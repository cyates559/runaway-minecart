//! Where two faces of the drawn rock lie in the same spot, so that they change places as the
//! camera moves (flicker), and where a look meets the back of a face or nothing (black holes),
//! for the ways to draw it (`notes/rounds/rock-mixed.md`). Looks go every way from the eye
//! behind the cart along all rails, and from the spots given.
//! `cargo run --release -p minecart_gen --example rock_fights -- cave fine,mix:100 [x:y:z:x:y:z ..]`

use std::collections::{BTreeMap, HashMap};

use glam::DVec3;
use minecart_gen::camera::par_rows;
use minecart_gen::mine::joined::{Joined, Lines};
use minecart_gen::mine::rock::{Digging, Fineness};
use minecart_gen::mine::{Settings, NAMED};

const BUCKET: f64 = 3.2;
const FAR: f64 = 60.0;
const APART: f64 = 4.0;
const LOOKS: usize = 3000;
/// Two faces no farther from each other than this along a look are in the same spot, metres.
const SAME: f64 = 1e-3;

struct Face {
    at: [DVec3; 3],
    /// The way it is seen from (by its corners' order).
    front: DVec3,
    /// The way it is lit.
    lit: DVec3,
    colour: [f32; 3],
}

impl Face {
    /// A strip that closes a seam: lit as the face it hangs from.
    fn strip(&self) -> bool {
        self.front.dot(self.lit) < 0.99
    }
    fn wide(&self) -> bool {
        (0..3).any(|k| self.at[k].distance(self.at[(k + 1) % 3]) > 1.2)
    }
    fn bright(&self) -> f32 {
        self.colour.iter().sum::<f32>() / 3.0
    }
    fn name(&self) -> &'static str {
        match (self.strip(), self.wide()) {
            (true, _) => "strip",
            (false, true) => "big",
            (false, false) => "small",
        }
    }
}

struct Rock {
    faces: Vec<Face>,
    by: HashMap<[i32; 3], Vec<u32>>,
}

fn bucket(p: DVec3) -> [i32; 3] {
    (p / BUCKET).floor().as_ivec3().to_array()
}

fn meets(from: DVec3, dir: DVec3, t: &[DVec3; 3]) -> Option<f64> {
    let (e, f) = (t[1] - t[0], t[2] - t[0]);
    let h = dir.cross(f);
    let a = e.dot(h);
    if a.abs() < 1e-9 {
        return None;
    }
    let s = from - t[0];
    let u = s.dot(h) / a;
    let q = s.cross(e);
    let v = dir.dot(q) / a;
    let on = f.dot(q) / a;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && on > 1e-6).then_some(on)
}

impl Rock {
    /// All faces along a look as far as the first that is seen, and a little on.
    fn look(&self, from: DVec3, dir: DVec3) -> Vec<(f64, u32)> {
        let mut out: Vec<(f64, u32)> = Vec::new();
        let mut best = FAR;
        let mut last = None;
        for i in 0..=(FAR / 0.2) as usize {
            let on = 0.2 * i as f64;
            if on > best + 1.0 {
                break;
            }
            let k = bucket(from + dir * on);
            if last.replace(k) == Some(k) {
                continue;
            }
            for &n in self.by.get(&k).into_iter().flatten() {
                let f = &self.faces[n as usize];
                if let Some(d) = meets(from, dir, &f.at) {
                    out.push((d, n));
                    if f.front.dot(dir) < 0.0 {
                        best = best.min(d);
                    }
                }
            }
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        out.dedup();
        out.retain(|v| v.0 <= best + SAME);
        out
    }
}

/// A way, metres along it, and the spot that was looked at from there.
type Spot = (usize, f64, DVec3);

#[derive(Default)]
struct Found {
    looks: usize,
    /// By the kinds of the two faces: how many looks, and where (way, metres, the spot).
    fights: BTreeMap<String, Vec<Spot>>,
    holes: Vec<Spot>,
    strips: Vec<Spot>,
    /// How bright the faces are that are seen, and which.
    bright: Vec<f32>,
    seen: Vec<(u32, usize, f64)>,
}

fn tell(rock: &Rock, from: DVec3, dir: DVec3, at: (usize, f64), out: &mut Found) {
    out.looks += 1;
    let met = rock.look(from, dir);
    let face = |v: &(f64, u32)| &rock.faces[v.1 as usize];
    let front: Vec<_> = (met.iter())
        .filter(|v| face(v).front.dot(dir) < 0.0)
        .collect();
    let Some(first) = front.first() else {
        if let Some(v) = met.first() {
            out.holes.push((at.0, at.1, from + dir * v.0));
        }
        return;
    };
    if met[0].0 < first.0 - SAME {
        out.holes.push((at.0, at.1, from + dir * met[0].0));
    }
    let spot = (at.0, at.1, from + dir * first.0);
    out.bright.push(face(first).bright());
    out.seen.push((first.1, at.0, at.1));
    if face(first).strip() {
        out.strips.push(spot);
    }
    for v in &front[1..] {
        let (a, b) = (face(first), face(v));
        let other = (0..3).any(|k| (a.colour[k] - b.colour[k]).abs() > 0.004);
        if a.lit.dot(b.lit) < 0.999 || other {
            let mut names = [a.name(), b.name()];
            names.sort();
            out.fights.entry(names.join(" on ")).or_default().push(spot);
            break;
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let name = args.first().cloned().unwrap_or("cave".into());
    let n = NAMED.iter().find(|n| n.name == name).expect("a place");
    let lines = Lines::lay(n.seed, &[n.id], &Settings::default()).expect("a place");
    let (lines, ride) = lines.ride(n.over).expect("a ride");
    let rock = Joined::dig(n.seed, &lines, &Digging::default());
    let views: Vec<[f64; 6]> = (args.iter().skip(2))
        .map(|v| {
            let v: Vec<f64> = v.split(':').map(|v| v.parse().unwrap()).collect();
            v.try_into().expect("six numbers")
        })
        .collect();
    for way in args.get(1).map_or("fine,mix:100", |v| v).split(',') {
        assert!(Fineness::choose(way), "no way {way}");
        let mut all = Rock {
            faces: Vec::new(),
            by: HashMap::new(),
        };
        for d in &rock.drawn(|m| ride.trim(m)) {
            let m = &d.levels[0];
            for (i, t) in m.positions.as_chunks::<3>().0.iter().enumerate() {
                let at = t.map(|v| d.mid + DVec3::from(v.map(f64::from)));
                let front = (at[1] - at[0]).cross(at[2] - at[0]).normalize_or_zero();
                let n = all.faces.len() as u32;
                let (a, b) = (
                    bucket(at[0].min(at[1]).min(at[2]) - 1e-6),
                    bucket(at[0].max(at[1]).max(at[2]) + 1e-6),
                );
                for x in a[0]..=b[0] {
                    for y in a[1]..=b[1] {
                        for z in a[2]..=b[2] {
                            all.by.entry([x, y, z]).or_default().push(n);
                        }
                    }
                }
                all.faces.push(Face {
                    at,
                    front,
                    lit: DVec3::from(m.normals[3 * i].map(f64::from)),
                    colour: m.colors[3 * i],
                });
            }
        }
        println!("{name}, {way}: {} faces", all.faces.len());
        for v in &views {
            let eye = DVec3::new(v[0], v[1], v[2]);
            let ahead = (DVec3::new(v[3], v[4], v[5]) - eye).normalize();
            let right = ahead.cross(DVec3::Y).normalize();
            let up = right.cross(ahead);
            let mut out = Found::default();
            for i in 0..320 {
                for j in 0..180 {
                    let (x, y) = ((i as f64 - 159.5) / 160.0, (j as f64 - 89.5) / 160.0);
                    let dir = (ahead + right * x + up * y).normalize();
                    tell(&all, eye, dir, (0, 0.0), &mut out);
                }
            }
            print!("  view {:.0} {:.0} {:.0}: ", v[0], v[1], v[2]);
            say(&out, false);
            // What is odd in a part of the picture (`PART=x0:x1:y0:y1`, shares of the way from
            // the middle to 45 degrees): dark, seen nearly from its edge, or lit from behind.
            let Ok(part) = std::env::var("PART") else {
                continue;
            };
            let part: Vec<f64> = part.split(':').filter_map(|v| v.parse().ok()).collect();
            let mut met: BTreeMap<u32, (usize, f64, f64, DVec3)> = BTreeMap::new();
            for i in 0..160 {
                for j in 0..120 {
                    let x = part[0] + (part[1] - part[0]) * i as f64 / 159.0;
                    let y = part[2] + (part[3] - part[2]) * j as f64 / 119.0;
                    let dir = (ahead + right * x + up * y).normalize();
                    let front = |n: &u32| all.faces[*n as usize].front.dot(dir) < 0.0;
                    if let Some((_, n)) = all.look(eye, dir).into_iter().find(|v| front(&v.1)) {
                        met.entry(n).or_insert((0, x, y, dir)).0 += 1;
                    }
                }
            }
            for (n, (k, x, y, dir)) in met {
                let f = &all.faces[n as usize];
                let (front, lit) = (f.front.dot(dir), f.lit.dot(dir));
                if front > -0.35 || lit > -0.35 || f.bright() < 0.3 {
                    println!(
                        "    {k} at {x:.2}:{y:.2}, {}: front {front:.2}, lit {lit:.2}, brightness {:.2}, {:.2?} {:.2?} {:.2?}",
                        f.name(),
                        f.bright(),
                        f.at[0].to_array(),
                        f.at[1].to_array(),
                        f.at[2].to_array()
                    );
                }
            }
        }
        let mut spots = Vec::new();
        for (n, (w, (a, b))) in rock.ways.iter().zip(&ride.shown).enumerate() {
            for i in 0..((b.min(w.len()) - a) / APART) as usize {
                let s = a + APART * i as f64;
                spots.push((n, s, w.at(s).pos + DVec3::Y * 2.6));
            }
        }
        let found = par_rows(spots.len(), |i| {
            let (n, s, eye) = spots[i];
            let mut out = Found::default();
            for k in 0..LOOKS {
                // Spread evenly over the ball.
                let y = 1.0 - 2.0 * (k as f64 + 0.5) / LOOKS as f64;
                let (r, a) = ((1.0 - y * y).sqrt(), 2.399_963_229_728_653 * k as f64);
                tell(
                    &all,
                    eye,
                    DVec3::new(r * a.cos(), y, r * a.sin()),
                    (n, s),
                    &mut out,
                );
            }
            out
        });
        let mut sum = Found::default();
        for f in found {
            sum.looks += f.looks;
            sum.holes.extend(f.holes);
            sum.strips.extend(f.strips);
            sum.bright.extend(f.bright);
            sum.seen.extend(f.seen);
            for (k, v) in f.fights {
                sum.fights.entry(k).or_default().extend(v);
            }
        }
        print!("  whole ride: ");
        say(&sum, true);
        darkest(&all, &sum);
        folded(&all, &sum);
    }
}

/// The faces that are seen and look against the rock about them: how far a face's front leans
/// from the mean front of all faces within 2 m of its middle.
fn folded(rock: &Rock, f: &Found) {
    let mut by: HashMap<u32, (usize, usize, f64)> = HashMap::new();
    for (n, line, s) in &f.seen {
        by.entry(*n).or_insert((0, *line, *s)).0 += 1;
    }
    let mut by: Vec<_> = by.into_iter().collect();
    by.sort_unstable_by_key(|(n, _)| *n);
    let lean = par_rows(by.len(), |i| {
        let f = &rock.faces[by[i].0 as usize];
        let c = (f.at[0] + f.at[1] + f.at[2]) / 3.0;
        let (a, b) = (bucket(c - 2.0), bucket(c + 2.0));
        let mut near: Vec<u32> = Vec::new();
        for x in a[0]..=b[0] {
            for y in a[1]..=b[1] {
                for z in a[2]..=b[2] {
                    near.extend(rock.by.get(&[x, y, z]).into_iter().flatten());
                }
            }
        }
        near.sort_unstable();
        near.dedup();
        let mut sum = DVec3::ZERO;
        for n in near {
            let g = &rock.faces[n as usize];
            if ((g.at[0] + g.at[1] + g.at[2]) / 3.0).distance(c) < 2.0 {
                sum += (g.at[1] - g.at[0]).cross(g.at[2] - g.at[0]);
            }
        }
        f.front.dot(sum.normalize_or_zero())
    });
    let per = |least: f64| {
        let looks = by.iter().zip(&lean).filter(|(_, l)| **l < least);
        1e5 * looks.map(|(v, _)| v.1 .0).sum::<usize>() as f64 / f.looks as f64
    };
    println!(
        "    of 100,000 looks on a face that leans against the rock about it: {:.0} a little (under 0), {:.0} much (under -0.3)",
        per(0.0),
        per(-0.3)
    );
    let mut odd: Vec<_> = by.iter().zip(&lean).filter(|(_, l)| **l < -0.3).collect();
    odd.sort_by_key(|(v, _)| (std::cmp::Reverse(v.1 .0), v.0));
    for ((n, (k, line, s)), l) in odd.iter() {
        let f = &rock.faces[*n as usize];
        let area = 0.5 * (f.at[1] - f.at[0]).cross(f.at[2] - f.at[0]).length();
        println!(
            "      {k} looks, line {line} from {s:.0} m: leans {l:.2}, {area:.2} m2, {}, up {:.1}, {:.2?} {:.2?} {:.2?}",
            f.name(),
            f.front.y,
            f.at[0].to_array(),
            f.at[1].to_array(),
            f.at[2].to_array()
        );
    }
}

/// The darkest faces that are seen, by how often: how bright, how large, which way they look.
fn darkest(rock: &Rock, f: &Found) {
    let mut bright = f.bright.clone();
    bright.sort_by(f32::total_cmp);
    let mid = bright[bright.len() / 2];
    let mut by: HashMap<u32, (usize, usize, f64)> = HashMap::new();
    for (n, line, s) in &f.seen {
        if rock.faces[*n as usize].bright() < 0.6 * mid {
            by.entry(*n).or_insert((0, *line, *s)).0 += 1;
        }
    }
    let mut by: Vec<_> = by.into_iter().collect();
    by.sort_by_key(|(n, v)| (std::cmp::Reverse(v.0), *n));
    println!(
        "    {} faces are darker than 0.6 of it; seen most:",
        by.len()
    );
    for (n, (k, line, s)) in by.iter().take(25) {
        let f = &rock.faces[*n as usize];
        let area = 0.5 * (f.at[1] - f.at[0]).cross(f.at[2] - f.at[0]).length();
        let c = (f.at[0] + f.at[1] + f.at[2]) / 3.0;
        println!(
            "      {k} looks, line {line} from {s} m: {:.2} of it, {area:.2} m2, {}, up {:.1}, at {:.1}:{:.1}:{:.1}",
            f.bright() / mid,
            f.name(),
            f.front.y,
            c.x,
            c.y,
            c.z
        );
    }
}

fn say(f: &Found, long: bool) {
    let per = |n: usize| 1e5 * n as f64 / f.looks as f64;
    let fights: usize = f.fights.values().map(Vec::len).sum();
    println!(
        "of 100,000 looks {:.0} on two faces in one spot, {:.0} into a hole, {:.0} on a strip ({} looks)",
        per(fights),
        per(f.holes.len()),
        per(f.strips.len()),
        f.looks
    );
    let mut bright = f.bright.clone();
    bright.sort_by(f32::total_cmp);
    let mid = bright[bright.len() / 2];
    let dark = |part: f32| per(bright.partition_point(|b| *b < part * mid));
    println!(
        "    middling brightness {mid:.3}; under 0.7 of it {:.0}, under 0.6 {:.0}, under 0.5 {:.0}",
        dark(0.7),
        dark(0.6),
        dark(0.5)
    );
    for (k, v) in &f.fights {
        println!("    {k}: {}", v.len());
    }
    if !long {
        return;
    }
    let mut lists: Vec<(&str, &Vec<Spot>)> = vec![("holes", &f.holes)];
    lists.extend(f.fights.iter().map(|(k, v)| (k.as_str(), v)));
    for (what, v) in lists {
        let mut by: HashMap<(usize, i64), (usize, DVec3)> = HashMap::new();
        for (n, s, p) in v {
            by.entry((*n, *s as i64)).or_insert((0, *p)).0 += 1;
        }
        let mut by: Vec<_> = by.into_iter().collect();
        by.sort_by_key(|(k, v)| (std::cmp::Reverse(v.0), *k));
        println!("    {what}, from {} spots; most:", by.len());
        for ((n, s), (k, p)) in by.iter().take(8) {
            println!(
                "      line {n} at {s} m: {k}, one at {:.2}:{:.2}:{:.2}",
                p.x, p.y, p.z
            );
        }
    }
}
