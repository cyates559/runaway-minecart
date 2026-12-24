//! Realism and consistency checks (R10 review, user 2026-12-17: "come up with some realism or
//! consistency checks"): headless tests of what the user keeps catching by eye in play-tests,
//! run over planned tracks with the density field the game meshes its rock from. Each walks
//! every piece of a few seeds (forks, stubs, halls and sky cuts included) and asks a question a
//! miner would: does this post stand on something, is this bed lying on ground.
//!
//! `realism_measure_supports` (ignored) prints the numbers:
//! `cargo test -p minecart --bin minecart -- --ignored realism --nocapture`.
//!
//! The headless replay of a play-test route that two of the checks ride (`Replay`), the search
//! for rock hanging in the air and the pictures (once `tool_snapshots` here) live in
//! `minecart_gen::replay`; `cargo run -p minecart_gen --example replay -- <session> <note>` is
//! the tool over them (`notes/PROCESS-playtest.md`, "Tracing a note").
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
use minecart_gen::replay::{floating_rocks, Replay};
use minecart_gen::space::SpaceLayout;
use minecart_gen::timber::bent_over;
use minecart_gen::track::{PlanParams, Planner, Segment, Track};

use super::ballast::{
    bed_cut, bed_factor, bent_pitch, crib_too_tall, ground_at, BENT_LINK, CRIB_MAX, CRIB_SPACING,
};
use super::frames::{frame_at, set_stands, FRAME_SPACING};
use super::timber::{bent_feet, FOOT_SINK, TIE_UNDERSIDE, TIMBER};
use super::track::{level_basis, Siblings, GAUGE_HALF};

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

/// Where the ways of a switch are still close together over a hall one frame carries them: it is
/// drawn, it is of the make of the hall's own, and every post of it stands in the ground.
#[test]
fn realism_a_shared_frame_over_a_hall_stands_on_the_ground() {
    let mut seen = 0;
    for seed in SEEDS {
        let w = world(seed);
        let opens = w.opens();
        for seg in w.track.segments() {
            for sp in opens.caverns(seg, seg.s_start(), seg.s_end()) {
                let (pitch, n) = bent_pitch(&sp);
                for k in 0..=n {
                    let s = sp.s0 + k as f64 * pitch;
                    let Some(sibs) = Siblings::around(&w.track, seg, s, s) else {
                        continue;
                    };
                    if !seg.contains(s) {
                        continue;
                    }
                    let Some((x0, x1)) = sibs.stands_under(seg, s, BENT_LINK) else {
                        continue;
                    };
                    if x1 - x0 < 0.3 {
                        continue;
                    }
                    let f = seg.eval(s);
                    let (right, up) = level_basis(f.tangent);
                    let ground = |x: f64| w.ground(&opens, seg, s, x);
                    let beams = bent_over(&f, (x0, x1), &ground, (0, 0));
                    for post in beams.iter().filter(|b| b.key.2 >= 100) {
                        let r = post.b - f.pos;
                        let g = ground(r.dot(right));
                        assert!(
                            r.dot(up) <= g - FOOT_SINK + 1e-6,
                            "seed {seed} s {s:.1}: a post's foot at {:.2} over ground at {g:.2}",
                            r.dot(up)
                        );
                    }
                    println!(
                        "seed {seed} s {s:.1} {:?}: {x0:.2} to {x1:.2}, {} timbers, ground {:.1}",
                        seg.branch.map(|b| b.route),
                        beams.len(),
                        ground(0.0)
                    );
                    seen += usize::from(!beams.is_empty());
                }
            }
        }
    }
    println!("{seen} shared frames over halls");
    assert!(seen > 0);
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
    let mut heights = Vec::new();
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
                        heights.push(h);
                    }
                }
            }
        }
    }
    assert!(cribs > 2_000, "{cribs} cribs, {bents} bents in their place");
    println!(
        "{cribs} crib spots, {bents} with a bent instead; {}",
        crib_heights(heights)
    );
}

/// How tall cribs are, for the tests' prints: the shortest, the middle one, the tallest, and
/// the share that has rock up to the stringer.
fn crib_heights(mut h: Vec<f64>) -> String {
    h.sort_by(f64::total_cmp);
    format!(
        "{:.2} m the shortest, {:.2} the middle one, {:.2} the tallest, {:.1} % with rock up to the stringer",
        h[0],
        h[h.len() / 2],
        h[h.len() - 1],
        100.0 * h.iter().filter(|h| **h <= 0.0).count() as f64 / h.len() as f64
    )
}

/// Down the plunges of round yard-1, up to 60 degrees: every piece is on timber where it is
/// steep, and every crib stands on ground, short.
#[test]
fn realism_the_plunges_stand_on_cribs() {
    use minecart_gen::track::{RepeatingSource, TurtleState};
    let lap = minecart_gen::yard::plunges::build();
    let mut track = Track::new();
    RepeatingSource::new(
        lap.pieces.clone(),
        TurtleState::new(glam::DVec3::ZERO, 0.0, lap.pitch_deg.to_radians()),
    )
    .extend_to(&mut track, lap.len);
    let solid = minecart_gen::space::SpaceParams {
        enabled: false,
        ..Default::default()
    };
    let space = SpaceLayout::new(1, solid);
    let field = DensityField::new_with_space(&track, 1, DensityParams::default(), space.params);
    let w = World {
        track,
        space,
        field,
    };
    let opens = w.opens();
    let mut heights = Vec::new();
    for mark in &lap.marks {
        let seg = w.track.segment_at(0.5 * (mark.s0 + mark.s1)).unwrap();
        assert!(segment_timbered(seg), "{}", mark.words);
        let mut k = (seg.s_start() / CRIB_SPACING).ceil();
        while k * CRIB_SPACING < seg.s_end() {
            let s = k * CRIB_SPACING;
            k += 1.0;
            assert_eq!(bed_cut(seg, s, &opens, BedJoints::NONE), Some(1.0));
            let ground = |x: f64| w.ground(&opens, seg, s, x);
            assert!(!crib_too_tall(&ground), "{} at {s:.0} m", mark.words);
            for x in [-GAUGE_HALF, GAUGE_HALF] {
                heights.push(TIE_UNDERSIDE - TIMBER - ground(x));
            }
        }
    }
    println!("down the plunges: {}", crib_heights(heights));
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

/// The user's run of 2026-12-18 15:37 (seed and the route to the 8,432 m switch, from the
/// session's log: every frog of the replay matches it).
const SEED_1537: u64 = 17816902216333056244;
const ROUTE_1537: &str = "SLRLLLRRRRRLLLLSLLLSLRSSRL";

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

/// The test yard (round W1b): the game's own timber builds on every station. In each hollow
/// the trestle's posts end in the ground under themselves, however deep the floor is, and the
/// stations of the supports the game has are dressed as their names say.
#[test]
fn yard_stations_carry_the_timber_the_game_has() {
    use minecart_gen::yard::{self, Hold};
    let lap = yard::lap();
    let mut track = Track::new();
    let mut planner = Planner::new(1, PlanParams::yard());
    planner.plan_to(&mut track, yard::LAP_START + lap.len + 60.0);
    let space = *planner.space();
    let field = DensityField::new_with_space(&track, 1, DensityParams::default(), space.params);
    let w = World {
        track,
        space,
        field,
    };
    let opens = w.opens();
    for st in &lap.stations {
        let (a, b) = (yard::LAP_START + st.s0, yard::LAP_START + st.s1);
        let mid = (a + b) * 0.5;
        let seg = w.track.segment_at(mid).unwrap();
        let joints = BedJoints::of(&w.track, seg);
        let spans = opens.caverns(seg, a, b);
        match st.hold {
            Hold::Bed => assert!(bed_factor(seg, mid, &opens, joints) == Some(1.0)),
            Hold::Set => {
                assert!(w.space.timbered_at(mid).is_some());
                assert!(bed_factor(seg, mid, &opens, joints).is_some());
            }
            Hold::Crib => {
                assert!(bed_factor(seg, mid, &opens, joints).is_none());
                assert!(!crib_too_tall(&|x| w.ground(&opens, seg, mid, x)));
            }
            // The catalogue's supports are tested where they are built
            // (`minecart_gen::supports`).
            Hold::New(_) | Hold::Chain(..) => {}
            Hold::Trestle => {
                assert_eq!(spans.len(), 1, "{}: one hall", st.name);
                let sp = spans[0];
                assert!((sp.s0 - a).abs() < 1e-6 && (sp.s1 - b).abs() < 1e-6);
                let (pitch, n) = bent_pitch(&sp);
                let mut tallest = 0.0f64;
                for k in 0..=n {
                    let s = sp.s0 + k as f64 * pitch;
                    let f = seg.eval(s);
                    let (right, up) = level_basis(f.tangent);
                    let Some(feet) = bent_feet(&f, &|x| w.ground(&opens, seg, s, x)) else {
                        continue;
                    };
                    for foot in feet {
                        let x = (foot - f.pos).dot(right);
                        let y = (foot - f.pos).dot(up);
                        let g = w.ground(&opens, seg, s, x);
                        assert!(
                            y <= g - FOOT_SINK + 1e-6,
                            "{} s {s:.1}: a post's foot at {y:.2} over ground at {g:.2}",
                            st.name
                        );
                        tallest = tallest.max(-y);
                    }
                }
                let depth = st.hollow.unwrap().depth;
                assert!(
                    tallest > depth - 1.0 && tallest < depth + 3.0,
                    "{}: the tallest post is {tallest:.1} m in a hollow {depth:.0} m deep",
                    st.name
                );
            }
        }
    }
}
