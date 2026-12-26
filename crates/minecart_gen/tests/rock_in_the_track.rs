//! No rock stands up into the ties, on any lap of the yard and in the mines of a few seeds (user,
//! 2026-12-24: "Timbers/rails Clipping through dirt/rock"; the rock is drawn in steps of a grid
//! cell, so a floor asked for right under the timber climbs over the ties of a sloping track).

use std::collections::{BTreeSet, HashMap};

use glam::DVec3;
use minecart_gen::density::{
    gap_pit_depth, segment_timbered, ChunkField, DensityField, DensityParams,
};
use minecart_gen::mesh::{chunks_touching, mesh_chunk_styled, BlockClass, Field};
use minecart_gen::timber::TIE_UNDERSIDE;
use minecart_gen::track::{Frame, PlanParams, Planner, Track};
use minecart_gen::yard;

/// The places found when this check was first made (2026-12-24), still to be mended: how many on
/// a lap or in a mine. Whoever mends one takes it off here; none is ever added.
const KNOWN: &[(&str, usize)] = &[("yard", 3), ("reaches", 1), ("mine 42", 1)];

fn known(name: &str) -> usize {
    KNOWN.iter().find(|k| k.0 == name).map_or(0, |k| k.1)
}

/// Names the lap in the process that has it (a process has one lap).
const LAP: &str = "MINECART_ROCK_LAP";
/// Half a tie, a little less.
const HALF_TIE: f64 = 0.6;
/// How far apart along the track the ties are looked at, metres.
const EVERY: f64 = 0.4;
/// Rock may touch a tie this far up from its underside.
const TOUCH: f64 = 0.03;

/// A chunk's rock without its colours, which are most of the work of a mesh.
struct Unshaded<'a>(ChunkField<'a>);

impl Field for Unshaded<'_> {
    fn density(&self, p: DVec3) -> f64 {
        self.0.density(p)
    }
    fn shade(&self, _: DVec3, _: DVec3) -> [f32; 3] {
        [0.0; 3]
    }
    fn classify(&self, centre: DVec3, half_diag: f64) -> BlockClass {
        self.0.classify(centre, half_diag)
    }
    fn exact_cut(&self, a: DVec3, b: DVec3) -> Option<f64> {
        self.0.exact_cut(a, b)
    }
}

/// The places where rock as the game draws it (the mesh, not the field: the floor under gravel
/// is cut to a plane there) lies over the underside of the ties: arc length, height over the
/// rails, position. One for every 4 m at most.
fn rock_in_ties(track: &Track, field: &DensityField, end: f64) -> Vec<(f64, f64, DVec3)> {
    let mut ties: HashMap<[i64; 3], Vec<(f64, Frame)>> = HashMap::new();
    let cell = |p: DVec3| [p.x, p.y, p.z].map(|v| v.floor() as i64);
    for seg in track.drawn_segments().filter(|g| !g.stub) {
        let mut s = seg.s_start();
        while s < seg.s_end().min(end) {
            // (Over a gap's pit there are no ties.)
            if gap_pit_depth(seg, s) == 0.0 {
                let f = seg.eval(s);
                ties.entry(cell(f.pos)).or_default().push((s, f));
            }
            s += EVERY;
        }
    }
    let mut out: Vec<(f64, f64, DVec3)> = Vec::new();
    // (Only the chunks the ties themselves lie in, or within a metre.)
    let mut chunks = BTreeSet::new();
    for (_, f) in ties.values().flatten() {
        let g = field.to_grid(f.pos);
        let near = DVec3::ONE;
        chunks.extend(chunks_touching(g - near, g + near, field.params.cell_size));
    }
    for c in chunks {
        let m = mesh_chunk_styled(
            &Unshaded(field.chunk_field(c)),
            c,
            field.params.cell_size,
            field.params.mesh_style,
        );
        for p in &m.positions {
            let p = field.to_world(DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64) + m.origin);
            let k = cell(p);
            for d in 0..27 {
                let near = [k[0] + d % 3 - 1, k[1] + d / 3 % 3 - 1, k[2] + d / 9 - 1];
                for (s, f) in ties.get(&near).into_iter().flatten() {
                    let r = p - f.pos;
                    let (x, y, z) = (r.dot(f.right), r.dot(f.up), r.dot(f.tangent));
                    if x.abs() < HALF_TIE
                        && z.abs() <= EVERY * 0.5
                        && y > TIE_UNDERSIDE + TOUCH
                        && y < 0.3
                        && !out
                            .iter()
                            .any(|o| (o.0 - s).abs() < 4.0 && o.2.distance(p) < 6.0)
                    {
                        out.push((*s, y, p));
                    }
                }
            }
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

fn look(name: &str, seed: u64, params: PlanParams, end: f64) -> usize {
    let in_yard = params.yard;
    let mut track = Track::new();
    let mut planner = Planner::new(seed, params);
    planner.plan_to(&mut track, end + 100.0);
    let space = *planner.space();
    let field = DensityField::new_with_space(&track, seed, DensityParams::default(), space.params);
    let found = rock_in_ties(&track, &field, end);
    for (s, y, p) in &found {
        let on = track.drawn_segments().find(|g| {
            !g.stub && *s >= g.s_start() && *s <= g.s_end() && g.eval(*s).pos.distance(*p) < 2.0
        });
        let what = on.map(|g| {
            let to_end = (s - g.s_start()).min(g.s_end() - s);
            (g.piece, segment_timbered(g), to_end.round())
        });
        let station = in_yard.then(|| yard::station_at(*s).map(|(st, a, _)| (st.name, s - a)));
        println!(
            "{name}: rock in the ties at {s:.1} m, {y:.2} over the rails, {p:.0}: piece, on timber, metres from its end {what:?}; station {station:?}"
        );
    }
    found.len()
}

#[test]
fn no_rock_stands_in_the_ties_of_any_lap() {
    if let Ok(name) = std::env::var(LAP) {
        assert!(yard::use_lap(&name));
        let end = yard::LAP_START + yard::lap().len;
        let found = look(&name, 1, PlanParams::lap(), end);
        println!("{name} looked at: {found}.");
        return;
    }
    // Every lap in a process of its own, side by side.
    let runs: Vec<_> = yard::LAPS
        .iter()
        .map(|lap| {
            let run = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "no_rock_stands_in_the_ties_of_any_lap",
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
        if !out.status.success() || !said.contains(&format!("{name} looked at: {}.", known(name))) {
            println!("{said}");
            faults.push(name);
        }
    }
    assert!(faults.is_empty(), "{faults:?}");
}

#[test]
fn no_rock_stands_in_the_ties_of_a_mine() {
    // The seeds of the app's realism tests, and three more.
    let seeds = [
        13466426571386268339,
        14519638718076575443,
        1,
        4,
        7,
        11,
        23,
        42,
    ];
    std::thread::scope(|scope| {
        for seed in seeds {
            scope.spawn(move || {
                let name = format!("mine {seed}");
                let found = look(&name, seed, PlanParams::default(), 3000.0);
                assert_eq!(found, known(&name), "{name}: places with rock in the ties");
            });
        }
    });
}

/// The same in the places of the new mine. (The dirt under gravel came up 8 cm on 2026-12-26,
/// and rock stood in the ties at 19 places of these three, where there had been 6.) What is left:
/// timber on rock put up for it (cave), timber at a line's start and in a bend (shaft), a
/// bracket's end, and one spot that two lines share, on the skirt between two pieces (chasm).
/// No more than these; whoever mends one takes it off.
#[test]
fn no_more_rock_stands_in_the_ties_of_a_place() {
    use minecart_gen::mine::rock::{Digging, Look, Rock};
    use minecart_gen::mine::{Places, Ride, Settings, NAMED};
    const LEFT: [(&str, usize); 3] = [("cave", 3), ("chasm", 3), ("shaft", 2)];
    let look = |name: &str| {
        let n = NAMED.iter().find(|n| n.name == name).unwrap();
        let places = Places::new(n.seed);
        let dug = places.dig(n.id, &Settings::default());
        let routes = dug.routes(n.over).unwrap();
        let ride = Ride::new(dug, &routes).unwrap();
        let rock = Rock::new(
            &places,
            &ride.dug,
            &Digging::default(),
            Look::of(n.seed, n.id),
        );
        let cell = |p: DVec3| [p.x, p.y, p.z].map(|v| v.floor() as i64);
        let mut ties: HashMap<[i64; 3], Vec<(usize, f64, Frame)>> = HashMap::new();
        for (line, w) in rock.ways.iter().enumerate() {
            for i in 0..(w.len() / EVERY).ceil() as usize {
                let s = i as f64 * EVERY;
                if !w.is_bare(s) {
                    let f = w.at(s);
                    ties.entry(cell(f.pos)).or_default().push((line, s, f));
                }
            }
        }
        let mut found: Vec<(usize, f64, f64)> = Vec::new();
        for d in rock.drawn(|_| ()) {
            for p in &d.levels[0].positions {
                let p = d.mid + DVec3::from(p.map(|v| v as f64));
                let k = cell(p);
                for i in 0..27 {
                    let near = [k[0] + i % 3 - 1, k[1] + i / 3 % 3 - 1, k[2] + i / 9 - 1];
                    for (line, s, f) in ties.get(&near).into_iter().flatten() {
                        let r = p - f.pos;
                        let (x, y, z) = (r.dot(f.right), r.dot(f.up), r.dot(f.tangent));
                        if x.abs() < HALF_TIE
                            && z.abs() <= EVERY * 0.5
                            && y > TIE_UNDERSIDE + TOUCH
                            && y < 0.3
                            && !found.iter().any(|o| o.0 == *line && (o.1 - s).abs() < 4.0)
                        {
                            found.push((*line, *s, y));
                        }
                    }
                }
            }
        }
        println!("{name}: line, arc length, height over the rails: {found:.2?}");
        found.len()
    };
    std::thread::scope(|scope| {
        for (name, left) in LEFT {
            scope.spawn(move || {
                let found = look(name);
                assert!(
                    found <= left,
                    "{name}: {found} places with rock in the ties"
                );
            });
        }
    });
}
