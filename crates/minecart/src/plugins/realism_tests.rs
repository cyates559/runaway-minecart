//! Realism and consistency checks (R10 review, user 2026-12-17: "come up with some realism or
//! consistency checks"): headless tests of what the user keeps catching by eye in play-tests,
//! run over planned tracks with the density field the game meshes its rock from. Each walks
//! every piece of a few seeds (forks, stubs, halls and sky cuts included) and asks a question a
//! miner would: does this post stand on something, is this bed lying on ground.
//!
//! `realism_measure_supports` (ignored) prints the numbers:
//! `cargo test -p minecart --bin minecart -- --ignored realism --nocapture`.
//!
//! Related checks elsewhere: `minecart_gen::terrain_tests::no_rock_in_the_carts_way_on_any_branch`
//! and `no_dirt_over_the_ballast`, `track::tests::hall_lamps_stand_on_the_bents_whoever_owns_the_hall`
//! and `wall_lamps_hang_on_rock_at_their_spacing`, `camera::tests::the_note_camera_stays_out_of_the_cart`.

use glam::DVec3;
use minecart_gen::density::{
    grade_and_bank_deg, segment_timbered, BedJoints, DensityField, DensityParams, TIMBER_BANK_DEG,
    TIMBER_GRADE_DEG,
};
use minecart_gen::halls::Opens;
use minecart_gen::space::SpaceLayout;
use minecart_gen::track::{PlanParams, Planner, Segment, Track};

use super::ballast::{
    bed_cut, bed_factor, bent_pitch, crib_too_tall, ground_at, CRIB_MAX, CRIB_SPACING,
};
use super::frames::{frame_at, set_stands, FRAME_SPACING};
use super::timber::{bent_feet, FOOT_SINK, TIE_UNDERSIDE, TIMBER};
use super::track::{level_basis, GAUGE_HALF};

/// The seeds the checks walk: the two play-test seeds of 2026-12-17 and three small ones.
const SEEDS: [u64; 5] = [13466426571386268339, 14519638718076575443, 1, 4, 7];
const DIST: f64 = 3_000.0;

struct World {
    track: Track,
    space: SpaceLayout,
    field: DensityField,
}

fn world(seed: u64) -> World {
    let mut track = Track::new();
    let mut planner = Planner::new(seed, PlanParams::default());
    planner.plan_to(&mut track, DIST);
    let space = *planner.space();
    let field = DensityField::new_with_space(&track, seed, DensityParams::default(), space.params);
    World {
        track,
        space,
        field,
    }
}

impl World {
    fn opens(&self) -> Opens<'_> {
        Opens::new(&self.space, Some(&self.field.carve.halls))
    }

    fn ground(&self, opens: &Opens, seg: &Segment, s: f64, x: f64) -> f64 {
        ground_at(seg, s, x, Some(&self.field), opens, self.field.params.floor)
    }
}

/// "Posts floating over the floor": every trestle bent's two posts end in the ground found
/// under themselves, [`FOOT_SINK`] deep (a hall's floor steps by a lattice cell between the
/// feet; one probe under the rail centre left 10-30 % of the bents with a foot 0.2-1.0 m in
/// the air, and up to 8 m at a mouth).
#[test]
fn realism_trestle_posts_stand_on_the_ground_under_them() {
    let mut feet_checked = 0;
    for seed in SEEDS {
        let w = world(seed);
        let opens = w.opens();
        for seg in w.track.segments() {
            for sp in opens.caverns(seg, seg.s_start(), seg.s_end()) {
                let (pitch, n) = bent_pitch(&sp);
                for k in 0..=n {
                    let s = sp.s0 + k as f64 * pitch;
                    if !seg.contains(s) {
                        continue;
                    }
                    let f = seg.eval(s);
                    let (right, up) = level_basis(f.tangent);
                    let Some(feet) = bent_feet(&f, &|x| w.ground(&opens, seg, s, x)) else {
                        continue;
                    };
                    for foot in feet {
                        let x = (foot - f.pos).dot(right);
                        let y = (foot - f.pos).dot(up);
                        let g = w.ground(&opens, seg, s, x);
                        feet_checked += 1;
                        assert!(
                            y <= g - FOOT_SINK + 1e-6,
                            "seed {seed} s {s:.1}: a post's foot at {y:.2} over ground at {g:.2} ({x:.2} m out)"
                        );
                    }
                }
            }
        }
    }
    assert!(feet_checked > 500, "{feet_checked} feet");
}

/// "A bed on steep or banked track": wherever a bed is drawn the piece is within the bed's
/// limits (4° of grade, 12° of bank) at every sample, and the rock under the piece was carved
/// for the same choice (the bed's clear zone under a bedded piece, none under a timbered one):
/// the dressing and the carve never disagree on bed or timber.
#[test]
fn realism_bed_and_carve_agree_and_no_bed_is_steep_or_banked() {
    let (mut bedded, mut timbered) = (0, 0);
    for seed in SEEDS {
        let w = world(seed);
        let opens = w.opens();
        for seg in w.track.segments() {
            let on_timber = segment_timbered(seg);
            assert_eq!(opens.timbered(seg), on_timber);
            let joints = BedJoints::of(&w.track, seg);
            for smp in &seg.samples {
                if bed_factor(seg, smp.s, &opens, joints).is_some() {
                    let (grade, bank) = grade_and_bank_deg(&smp.frame);
                    assert!(
                        grade <= TIMBER_GRADE_DEG + 0.02 && bank <= TIMBER_BANK_DEG + 0.02,
                        "seed {seed} s {:.1}: a bed on a {grade:.1}° grade, {bank:.1}° bank",
                        smp.s
                    );
                }
            }
            let pills = w.field.carve.segment_pills(seg.id).unwrap_or(&[]);
            if on_timber {
                timbered += 1;
                assert!(
                    pills.iter().all(|p| !p.bed),
                    "seed {seed}: a bed zone carved under the timbered piece at {:.0} m",
                    seg.s_start()
                );
            } else {
                bedded += 1;
                // Every pill of a bedded piece in plain tunnel carries the bed's clear zone.
                for p in pills.iter().filter(|p| {
                    p.big == 0.0
                        && p.s >= seg.s_start()
                        && p.s <= seg.s_end()
                        && minecart_gen::density::gap_pit_depth(seg, p.s) <= 0.0
                }) {
                    assert!(
                        p.bed,
                        "seed {seed}: no bed zone at s {:.1} of a bedded piece",
                        p.s
                    );
                }
            }
        }
    }
    assert!(
        bedded > 20 && timbered > 20,
        "{bedded} bedded, {timbered} timbered"
    );
}

/// "Things a real mine would never build": where a track crosses a hall on a trestle (its own
/// hall or another track's) there is no ballast bed under it and no tunnel set around it.
#[test]
fn realism_no_bed_and_no_set_on_a_trestle() {
    let mut probed = 0;
    for seed in SEEDS {
        let w = world(seed);
        let opens = w.opens();
        for seg in w.track.segments() {
            let joints = BedJoints::of(&w.track, seg);
            for sp in opens.caverns(seg, seg.s_start(), seg.s_end()) {
                let mut s = (sp.s0.max(seg.s_start()) / FRAME_SPACING).ceil() * FRAME_SPACING;
                while s < sp.s1.min(seg.s_end()) {
                    probed += 1;
                    assert_eq!(
                        bed_factor(seg, s, &opens, joints),
                        None,
                        "seed {seed} s {s:.0}: a bed on a trestle"
                    );
                    assert!(
                        !frame_at(seg, s, None, &opens),
                        "seed {seed} s {s:.0}: a tunnel set on a trestle"
                    );
                    s += FRAME_SPACING;
                }
            }
        }
    }
    assert!(probed > 300, "{probed}");
}

/// How the supports meet the ground today, per seed (the numbers behind the two ignored
/// checks below).
#[test]
#[ignore]
fn realism_measure_supports() {
    for seed in SEEDS {
        let w = world(seed);
        let opens = w.opens();
        let (mut beds, mut bed_low, mut bed_void) = (0, 0, 0);
        let (mut cribs, mut crib_tall, mut crib_max) = (0, 0, 0.0f64);
        for seg in w.track.segments() {
            let joints = BedJoints::of(&w.track, seg);
            let timbered = segment_timbered(seg);
            let mut s = seg.s_start() + 1.0;
            while s < seg.s_end() - 1.0 {
                if bed_factor(seg, s, &opens, joints) == Some(1.0) {
                    let f = seg.eval(s);
                    let (right, up) = level_basis(f.tangent);
                    for x in [-1.7, 0.0, 1.7] {
                        beds += 1;
                        // (The ground probe snaps to the 0.8 m lattice and reads up to
                        // 0.6 m low under a bed, whose floor the mesher cuts exactly.)
                        if w.field.density(f.pos + right * x - up * 0.8) < 0.0 {
                            bed_low += 1;
                        }
                        if w.field.density(f.pos + right * x - up) < 0.0 {
                            bed_void += 1;
                        }
                    }
                } else if timbered
                    && bed_cut(seg, s, &opens, BedJoints::NONE) == Some(1.0)
                    && opens.caverns(seg, s, s).is_empty()
                {
                    for x in [-GAUGE_HALF, GAUGE_HALF] {
                        let h = TIE_UNDERSIDE - TIMBER - w.ground(&opens, seg, s, x);
                        cribs += 1;
                        crib_max = crib_max.max(h);
                        if h > 1.5 {
                            crib_tall += 1;
                        }
                    }
                }
                s += 2.0;
            }
        }
        println!(
            "seed {seed}: {beds} bed probes, {bed_low} with air 0.8 m under the rails ({bed_void} with air 1 m under: a bed over a void); {cribs} crib probes, {crib_tall} over a drop of more than 1.5 m (deepest {crib_max:.1} m; a bent stands there)"
        );
    }
}

/// "A bed over nothing": under every full bed there is rock, in the field the chunks are meshed
/// from, 1.2 m under the rails (1 m until the 8° limit: the last 2 m of a bed before a timbered
/// piece stand on that piece's lower floor, 0.95 m under the rails, which the bed's foot follows)
/// (the bed's floor is cut flat 0.60 m under them) from the centre
/// out to the gravel's foot. It failed where a bedded track ran through another track's hall
/// close to its wall (R10-review finding 5; a trestle there now).
#[test]
fn realism_the_bed_lies_on_ground() {
    let mut probed = 0;
    for seed in SEEDS {
        let w = world(seed);
        let opens = w.opens();
        for seg in w.track.segments() {
            let joints = BedJoints::of(&w.track, seg);
            let mut s = seg.s_start() + 1.0;
            while s < seg.s_end() - 1.0 {
                if bed_factor(seg, s, &opens, joints) == Some(1.0) {
                    let f = seg.eval(s);
                    let (right, up) = level_basis(f.tangent);
                    for x in [-1.7, -1.0, 0.0, 1.0, 1.7] {
                        probed += 1;
                        assert!(
                            w.field.density(f.pos + right * x - up * 1.2) > 0.0,
                            "seed {seed} s {s:.0}: no rock 1.2 m under the rails, {x} m out, under a bed"
                        );
                    }
                }
                s += 2.0;
            }
        }
    }
    assert!(probed > 5_000, "{probed}");
}

/// "Cribs are short stacks": wherever a timbered piece stands on cribs they are at most
/// [`CRIB_MAX`] tall; where the ground has dropped further a bent is built, and its posts
/// reach the ground (R10-review finding 5: stacks of 2 to 9 m before a hall's mouth).
#[test]
fn realism_cribs_are_short() {
    let (mut cribs, mut bents) = (0, 0);
    for seed in SEEDS {
        let w = world(seed);
        let opens = w.opens();
        for seg in w.track.segments().filter(|sg| segment_timbered(sg)) {
            let mut k = (seg.s_start() / CRIB_SPACING).ceil();
            while k * CRIB_SPACING < seg.s_end() {
                let s = k * CRIB_SPACING;
                k += 1.0;
                if bed_cut(seg, s, &opens, BedJoints::NONE) != Some(1.0) {
                    continue;
                }
                let ground = |x: f64| w.ground(&opens, seg, s, x);
                if crib_too_tall(&ground) {
                    bents += 1;
                    let f = seg.eval(s);
                    assert!(
                        bent_feet(&f, &ground).is_some(),
                        "seed {seed} s {s:.0}: no bent where the cribs would be too tall"
                    );
                } else {
                    cribs += 1;
                    for x in [-GAUGE_HALF, GAUGE_HALF] {
                        let h = TIE_UNDERSIDE - TIMBER - ground(x);
                        assert!(h <= CRIB_MAX, "seed {seed} s {s:.0}: a crib {h:.1} m tall");
                    }
                }
            }
        }
    }
    assert!(cribs > 2_000, "{cribs} cribs, {bents} bents in their place");
    println!("{cribs} crib spots, {bents} with a bent instead");
}

/// "Sets too far into the hall, supporting nothing" (user, 2026-12-18): a set is built only
/// under rock ([`set_stands`]). The rule must not strip ordinary tunnel: every set it drops
/// lies within [`NEAR_OPEN`] of a hall, a sky cut or a full gap's pit, and few are dropped.
#[test]
fn realism_sets_stand_under_rock() {
    const NEAR_OPEN: f64 = 16.0;
    let (mut planned, mut dropped) = (0, 0);
    for seed in SEEDS {
        let w = world(seed);
        let opens = w.opens();
        for seg in w.track.segments() {
            let mut k = (seg.s_start() / FRAME_SPACING).ceil();
            // Short of the planned end, where the rock is not all carved yet.
            while k * FRAME_SPACING < seg.s_end().min(DIST - 50.0) {
                let s = k * FRAME_SPACING;
                k += 1.0;
                if !frame_at(seg, s, None, &opens) {
                    continue;
                }
                planned += 1;
                if set_stands(seg, s, None, Some(&w.field), &opens) {
                    continue;
                }
                dropped += 1;
                let near = (0..=(NEAR_OPEN as i64))
                    .flat_map(|d| [s - d as f64, s + d as f64])
                    .any(|q| opens.open_kind(seg, q).is_some())
                    // The roof over a full gap's pit and its landing is higher too.
                    || seg.hazards.iter().any(|h| {
                        h.kind == minecart_gen::track::HazardKind::FullGap
                            && s > h.s0 - NEAR_OPEN
                            && s < h.s1 + NEAR_OPEN
                    })
                    // A set a Trap's rockfall has buried is not built either.
                    || minecart_gen::density::scree_start(seg).is_some_and(|s0| s > s0 - 2.0);
                println!(
                    "seed {seed} seg {:?} s {s:.0}: set dropped, near open {near}",
                    seg.id
                );
                assert!(near, "seed {seed} s {s:.0}: a set dropped in plain tunnel");
            }
        }
    }
    println!("sets planned {planned}, dropped {dropped}");
    assert!(planned > 500, "only {planned} sets planned");
    assert!(
        dropped * 10 < planned,
        "{dropped} of {planned} sets dropped"
    );
}

/// A short Trap ends on its fork piece, 50 to 60 m past the frog, where the two branches are
/// 9 to 13 m apart (user, 2026-12-18: dead ends "even shorter"). The dead end must still have
/// a tunnel of its own: rock between the rails' end and every sibling branch.
#[test]
fn realism_a_short_dead_end_has_its_own_tunnel() {
    use minecart_gen::track::{HazardKind, NodeKind};
    let (mut short, mut all, mut closed) = (0, 0, 0);
    for seed in SEEDS.into_iter().chain(20..40) {
        let w = world(seed);
        for seg in w.track.segments() {
            let trap = seg.hazards.iter().any(|h| h.kind == HazardKind::DeadEnd);
            if !trap || seg.end_node.kind != NodeKind::DeadEnd {
                continue;
            }
            all += 1;
            // No loose rocks (user, 2026-12-18): the rock itself closes a collapse and a
            // rockfall, within 3 m ahead of the last clear rail at the cart's height.
            if let Some(s0) = minecart_gen::density::scree_start(seg) {
                let at = (s0 - 0.5).min(seg.s_end());
                let f = seg.eval(at);
                let (_, up) = level_basis(f.tangent);
                let hit = w.field.wall_hit(f.pos + up * 0.6, f.tangent, 3.0);
                assert!(
                    hit.is_some(),
                    "seed {seed} s {at:.0}: a dead end the rock does not close"
                );
                closed += 1;
            }
            let Some(branch) = &seg.branch else {
                continue;
            };
            short += 1;
            // From the last clear rail: a rockfall buries the rails from its face on.
            let s = minecart_gen::density::scree_start(seg)
                .map_or(seg.s_end(), |s0| (s0 - 0.5).min(seg.s_end()));
            let f = seg.eval(s);
            let from = f.pos + glam::DVec3::Y * 1.5;
            for sib in branch.siblings.iter().flatten() {
                let Some(other) = w.track.segment_by_id(*sib) else {
                    continue;
                };
                let to = other.eval(s.min(other.s_end())).pos + glam::DVec3::Y * 1.5;
                let gap = from.distance(to);
                let hit = w.field.wall_hit(from, to - from, gap);
                println!(
                    "seed {seed} s {s:.0}: {:.0} m past the frog, sibling {gap:.1} m away, rock at {:.1?}",
                    s - seg.s_start(),
                    hit.map(|h| h.distance(from))
                );
                assert!(
                    hit.is_some(),
                    "seed {seed} s {s:.0}: no rock between a dead end and its sibling {gap:.1} m away"
                );
            }
        }
    }
    println!("dead ends {all}, on the fork piece {short}, closed by rock {closed}");
    assert!(closed >= 8, "only {closed} dead ends closed by rock");
    assert!(short >= 8, "only {short} short dead ends in the seeds");
}

/// A play-test route replayed the way the game streams it (plan 400 m ahead capped at the
/// first open frog, resolve each switch at its frog with the recorded route, cut stubs
/// plugged, track dropped 120 m behind): `routes` is one letter per switch, L / S / R.
struct Replay {
    track: Track,
    planner: Planner,
    field: DensityField,
    known: std::collections::HashMap<minecart_gen::track::SegmentId, f64>,
    plugged: std::collections::HashSet<minecart_gen::track::SegmentId>,
    /// The chunks the game would hold a mesh of: every chunk a known segment has listed, until
    /// all of its touches are 120 m behind (value: the last arc length touching it).
    held: std::collections::HashMap<minecart_gen::mesh::ChunkCoord, f64>,
    track_held: bool,
    frogs: Vec<f64>,
    s: f64,
    taken: usize,
}

impl Replay {
    fn new(seed: u64) -> Self {
        let planner = Planner::new(seed, PlanParams::default());
        let space = *planner.space();
        Replay {
            track: Track::new(),
            field: DensityField::with_space(seed, DensityParams::default(), space.params),
            planner,
            known: Default::default(),
            plugged: Default::default(),
            held: Default::default(),
            track_held: false,
            frogs: Vec::new(),
            s: 0.0,
            taken: 0,
        }
    }

    fn sync(&mut self) {
        let present: std::collections::HashMap<_, _> =
            self.track.segments().map(|g| (g.id, g.s_end())).collect();
        let gone: Vec<_> = self
            .known
            .keys()
            .filter(|id| !present.contains_key(id))
            .copied()
            .collect();
        for id in gone {
            self.known.remove(&id);
            self.field.carve.discard_segment(id);
        }
        for (id, end) in &present {
            match self.known.get(id) {
                Some(k) if *end < k - 1e-6 => {
                    self.known.insert(*id, *end);
                    self.field.carve.truncate_segment(*id, *end);
                }
                Some(_) => {}
                None => {
                    self.known.insert(*id, *end);
                    let seg = self.track.segment_by_id(*id).unwrap();
                    self.field.add_segment(seg);
                }
            }
        }
        let stubs: Vec<_> = self
            .track
            .segments()
            .filter(|g| g.stub && g.ends_dead() && !self.plugged.contains(&g.id))
            .map(|g| g.id)
            .collect();
        for id in stubs {
            self.plugged.insert(id);
            let seg = self.track.segment_by_id(id).unwrap();
            self.field.add_plug(seg);
        }
    }

    /// Ride to `stop`, taking `routes` at the switches (the default route past its end).
    fn ride(&mut self, routes: &str, stop: f64) {
        use minecart_gen::track::Route;
        let routes: Vec<char> = routes.chars().collect();
        if self.s == 0.0 {
            self.s = self.planner.params.start_s;
        }
        while self.s < stop {
            self.planner.maintain(&mut self.track, self.s);
            self.planner.extend_ahead(&mut self.track, self.s + 400.0);
            self.sync();
            if let Some(sw) = self.track.next_switch().copied() {
                if self.s >= sw.frog_s {
                    let route = match routes.get(self.taken) {
                        Some('L') => Route::Left,
                        Some('R') => Route::Right,
                        Some('S') => Route::Straight,
                        _ => sw.default_route,
                    };
                    assert!(
                        sw.branch(route).is_some(),
                        "switch {} at {:.0} has no {route:?}",
                        self.taken,
                        sw.frog_s
                    );
                    self.planner
                        .resolve_route(&mut self.track, sw.id, route, false);
                    self.frogs.push(sw.frog_s);
                    self.taken += 1;
                    self.sync();
                }
            }
            self.track.drop_before(self.s - 120.0);
            self.sync();
            if self.track_held {
                for id in self.known.keys() {
                    for (c, _, s_max) in self.field.chunks_of_segment(*id) {
                        let e = self.held.entry(c).or_insert(s_max);
                        *e = e.max(s_max);
                    }
                }
                let s = self.s;
                self.held.retain(|_, s_max| *s_max >= s - 120.0);
            }
            self.field.carve.forget_before(self.s - 1000.0);
            self.s += 2.0;
        }
    }
}

/// The user's run of 2026-12-18 15:37 (seed and the route to the 8,432 m switch, from the
/// session's log: every frog of the replay matches it).
const SEED_1537: u64 = 17816902216333056244;
const ROUTE_1537: &str = "SLRLLLRRRRRLLLLSLLLSLRSSRL";

/// Rock that hangs in the air: solid cells in a box about `centre` that are not connected
/// (face to face) to the box's boundary. Returns each island's cell count, centroid and
/// height span.
fn floating_rocks(
    field: &DensityField,
    centre: DVec3,
    half: DVec3,
    cell: f64,
) -> Vec<(usize, DVec3, f64, f64)> {
    let n = [
        (2.0 * half.x / cell) as usize + 1,
        (2.0 * half.y / cell) as usize + 1,
        (2.0 * half.z / cell) as usize + 1,
    ];
    let at = |i: usize, j: usize, k: usize| {
        centre - half + DVec3::new(i as f64, j as f64, k as f64) * cell
    };
    let idx = |i: usize, j: usize, k: usize| (i * n[1] + j) * n[2] + k;
    let mut solid = vec![false; n[0] * n[1] * n[2]];
    for i in 0..n[0] {
        for j in 0..n[1] {
            for k in 0..n[2] {
                solid[idx(i, j, k)] = field.density(at(i, j, k)) > 0.0;
            }
        }
    }
    let mut seen = vec![false; solid.len()];
    let mut stack = Vec::new();
    let flood = |stack: &mut Vec<(usize, usize, usize)>, seen: &mut Vec<bool>| {
        let mut cells = Vec::new();
        while let Some((i, j, k)) = stack.pop() {
            cells.push((i, j, k));
            let mut go = |a: usize, b: usize, c: usize| {
                let q = idx(a, b, c);
                if solid[q] && !seen[q] {
                    seen[q] = true;
                    stack.push((a, b, c));
                }
            };
            if i > 0 {
                go(i - 1, j, k)
            }
            if j > 0 {
                go(i, j - 1, k)
            }
            if k > 0 {
                go(i, j, k - 1)
            }
            if i + 1 < n[0] {
                go(i + 1, j, k)
            }
            if j + 1 < n[1] {
                go(i, j + 1, k)
            }
            if k + 1 < n[2] {
                go(i, j, k + 1)
            }
        }
        cells
    };
    for i in 0..n[0] {
        for j in 0..n[1] {
            for k in 0..n[2] {
                let edge =
                    i == 0 || j == 0 || k == 0 || i + 1 == n[0] || j + 1 == n[1] || k + 1 == n[2];
                let q = idx(i, j, k);
                if edge && solid[q] && !seen[q] {
                    seen[q] = true;
                    stack.push((i, j, k));
                }
            }
        }
    }
    flood(&mut stack, &mut seen);
    let mut out = Vec::new();
    for i in 0..n[0] {
        for j in 0..n[1] {
            for k in 0..n[2] {
                let q = idx(i, j, k);
                if solid[q] && !seen[q] {
                    seen[q] = true;
                    stack.push((i, j, k));
                    let cells = flood(&mut stack, &mut seen);
                    let mut c = DVec3::ZERO;
                    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
                    for (a, b, d) in &cells {
                        let p = at(*a, *b, *d);
                        c += p;
                        lo = lo.min(p.y);
                        hi = hi.max(p.y);
                    }
                    out.push((cells.len(), c / cells.len() as f64, lo, hi));
                }
            }
        }
    }
    out.sort_by_key(|a| std::cmp::Reverse(a.0));
    out
}

/// "Weird blocky things in the sky in multiple directions" (user, 2026-12-18, the canyon at
/// 1,988 m of the 15:37 run; "stuff up there in the sky" the session before): no rock hangs
/// in the open sky over a canyon. An old stub's plug hung there, 165 m3 of it 56 m over the
/// rails (single cells are the roughness's specks at this cell size).
#[test]
fn realism_no_rock_hangs_in_the_sky_over_a_canyon() {
    let mut r = Replay::new(SEED_1537);
    r.ride(ROUTE_1537, 2010.0);
    assert_eq!(
        r.frogs.len(),
        7,
        "the replay left the recorded route: {:?}",
        r.frogs
    );
    let f = r.track.eval(2008.0).unwrap();
    let islands = floating_rocks(
        &r.field,
        f.pos + DVec3::Y * 45.0,
        DVec3::new(80.0, 35.0, 80.0),
        1.5,
    );
    let big: Vec<_> = islands.iter().filter(|i| i.0 >= 4).collect();
    assert!(big.is_empty(), "rock hangs in the sky: {big:?}");
}

/// "Floating rock behind me from the switch behind me meeting the cavern" (user, 2026-12-18,
/// 8,483 m of the 15:37 run): the cut branch's tunnel ran 10 m beside the hall, and a blade
/// of rock hung from the roof between the two, down to 3 m over the rails, 5 to 8 m to their
/// right, from 8,464 to 8,472 m. The thin rock between
/// a hall and a tunnel beside it melts ([`minecart_gen::density::MELT`]).
#[test]
fn realism_no_blade_hangs_between_a_hall_and_the_tunnel_beside_it() {
    let mut r = Replay::new(SEED_1537);
    r.ride(ROUTE_1537, 8504.0);
    assert_eq!(
        r.frogs.len(),
        26,
        "the replay left the recorded route: {:?}",
        r.frogs
    );
    for s in [8466.0, 8467.0, 8468.0, 8469.0, 8470.0, 8472.0] {
        let f = r.track.eval(s).unwrap();
        let (right, up) = level_basis(f.tangent);
        for y in [3.0, 3.5] {
            let mut x = 0.0;
            while x <= 10.0 {
                assert!(
                    r.field.density(f.pos + right * x + up * y) < 0.0,
                    "rock {x} m right of the rails, {y} m over them at s = {s}"
                );
                x += 0.5;
            }
        }
    }
}

/// A software camera over the chunks the game would hold: a PPM picture from `eye` looking
/// along `forward`. Rock is grey (lit from the eye, fading with distance), rock seen from
/// behind (an open shell: a chunk is missing in front of it) red, nothing at all magenta.
fn snapshot(r: &Replay, eye: DVec3, forward: DVec3, path: &str) {
    use minecart_gen::mesh::mesh_chunk_styled;
    let cell = r.field.params.cell_size;
    let (w, h) = (400usize, 225usize);
    let chunks: Vec<(DVec3, f64, Vec<DVec3>)> = r
        .held
        .keys()
        .filter_map(|c| {
            let m = mesh_chunk_styled(
                &r.field.chunk_field(*c),
                *c,
                cell,
                r.field.params.mesh_style,
            );
            if m.is_empty() {
                return None;
            }
            let o = c.origin(cell);
            let tris: Vec<DVec3> = m
                .positions
                .iter()
                .map(|p| {
                    r.field
                        .to_world(o + DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64))
                })
                .collect();
            let centre = tris.iter().copied().sum::<DVec3>() / tris.len() as f64;
            let radius = tris.iter().map(|p| p.distance(centre)).fold(0.0, f64::max);
            (centre.distance(eye) < 260.0).then_some((centre, radius, tris))
        })
        .collect();
    let forward = forward.normalize();
    let right = forward.cross(DVec3::Y).normalize();
    let up = right.cross(forward);
    let tan = (40.0f64).to_radians().tan();
    let mut out = format!("P3\n{w} {h}\n255\n");
    for j in 0..h {
        for i in 0..w {
            let u = (2.0 * (i as f64 + 0.5) / w as f64 - 1.0) * tan * w as f64 / h as f64;
            let v = (1.0 - 2.0 * (j as f64 + 0.5) / h as f64) * tan;
            let dir = (forward + right * u + up * v).normalize();
            let mut best: Option<(f64, f64)> = None;
            for (centre, radius, tris) in &chunks {
                let to = *centre - eye;
                let t = to.dot(dir);
                if t < -radius || (to - dir * t).length() > *radius {
                    continue;
                }
                for tri in tris.as_chunks::<3>().0 {
                    let (e1, e2) = (tri[1] - tri[0], tri[2] - tri[0]);
                    let hh = dir.cross(e2);
                    let a = e1.dot(hh);
                    if a.abs() < 1e-9 {
                        continue;
                    }
                    let sv = eye - tri[0];
                    let uu = sv.dot(hh) / a;
                    if !(0.0..=1.0).contains(&uu) {
                        continue;
                    }
                    let q = sv.cross(e1);
                    let vv = dir.dot(q) / a;
                    if vv < 0.0 || uu + vv > 1.0 {
                        continue;
                    }
                    let t = e2.dot(q) / a;
                    if t > 0.2 && best.is_none_or(|b| t < b.0) {
                        best = Some((t, e1.cross(e2).normalize().dot(dir)));
                    }
                }
            }
            let (cr, cg, cb) = match best {
                None => (255, 0, 255),
                Some((t, facing)) => {
                    let fade = (1.0 - t / 220.0).clamp(0.15, 1.0);
                    let lit = (0.35 + 0.65 * facing.abs()) * fade;
                    let g = (lit * 235.0) as u8;
                    // The mesher winds its triangles so the normal points into the air.
                    if facing > 0.0 {
                        (g.max(90), 0, 0)
                    } else {
                        (g, g, g)
                    }
                }
            };
            out.push_str(&format!("{cr} {cg} {cb} "));
        }
        out.push('\n');
    }
    std::fs::write(path, out).unwrap();
}

/// A tool, not a check: pictures of the rock the game would hold at a spot of a play-test,
/// without opening a game window. `SNAP_SEED`, `SNAP_ROUTE` (one letter per switch, L / S /
/// R, from the session's log) and `SNAP_S` (metres) say where, `SNAP_DIR` where the eight
/// PPM views go (ahead, back, the sides, back and up or down). Run with
/// `cargo test -p minecart --release tool_snapshots -- --ignored`.
#[test]
#[ignore]
fn tool_snapshots() {
    let var = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("set {k}"));
    let out_dir = var("SNAP_DIR");
    let s: f64 = var("SNAP_S").parse().expect("SNAP_S in metres");
    let route = var("SNAP_ROUTE");
    let mut r = Replay::new(var("SNAP_SEED").parse().expect("SNAP_SEED"));
    r.ride(&route, s - 300.0);
    r.track_held = true;
    r.ride(&route, s + 1.0);
    println!(
        "frogs {:?}; {} chunks held at {:.0} m",
        r.frogs,
        r.held.len(),
        r.s
    );
    let f = r.track.eval(s).unwrap();
    let (right, up) = level_basis(f.tangent);
    let eye = f.pos + up * 2.2;
    for (name, look) in [
        ("ahead", f.tangent),
        ("back", -f.tangent),
        ("back_left", -f.tangent - right * 0.8),
        ("back_right", -f.tangent + right * 0.8),
        ("back_up", -f.tangent + up * 0.6),
        ("back_down", -f.tangent - up * 0.6),
        ("left", -right),
        ("right", right),
    ] {
        snapshot(&r, eye, look, &format!("{out_dir}/{name}.ppm"));
    }
}
