//! Realism and consistency checks (R10 review, user 2026-12-17: "come up with some realism or
//! consistency checks"): headless tests of what the user keeps catching by eye in play-tests,
//! run over planned tracks with the density field the game meshes its rock from. Each walks
//! every piece of a few seeds (forks, stubs, halls and sky cuts included) and asks a question a
//! miner would: does this post stand on something, is this bed lying on ground.
//!
//! The checks that hold today are plain tests. The ones marked `#[ignore]` state how it should
//! be and fail today; each names its finding in `notes/rounds/R10-review.md` and is to be
//! un-ignored by the fix. Run them with
//! `cargo test -p minecart --bin minecart -- --ignored realism --nocapture`.
//!
//! Related checks elsewhere: `minecart_gen::terrain_tests::no_rock_in_the_carts_way_on_any_branch`
//! and `no_dirt_over_the_ballast`, `track::tests::hall_lamps_stand_on_the_bents_whoever_owns_the_hall`
//! and `wall_lamps_hang_on_rock_at_their_spacing`, `camera::tests::the_note_camera_stays_out_of_the_cart`.

use minecart_gen::density::{
    grade_and_bank_deg, segment_timbered, BedJoints, DensityField, DensityParams, TIMBER_BANK_DEG,
    TIMBER_GRADE_DEG,
};
use minecart_gen::halls::Opens;
use minecart_gen::space::SpaceLayout;
use minecart_gen::track::{PlanParams, Planner, Segment, Track};

use super::ballast::{bed_cut, bed_factor, bent_pitch, ground_at};
use super::frames::{frame_at, FRAME_SPACING};
use super::terrain::BallastLook;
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
    let look = BallastLook::default();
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
                    for x in [-1.5, 0.0, 1.5] {
                        let g = w.ground(&opens, seg, s, x);
                        beds += 1;
                        if g < -look.foot_below_rail - 0.3 {
                            bed_low += 1;
                        }
                        if g < -look.foot_below_rail - 1.5 {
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
            "seed {seed}: {beds} bed probes, {bed_low} with the ground over 0.3 m under the foot ({bed_void} over 1.5 m: a bed over a void); {cribs} crib probes, {crib_tall} taller than 1.5 m (tallest {crib_max:.1} m)"
        );
    }
}

/// How it should be (fails today, R10-review findings 5 and 6): the gravel's foot lies on
/// dirt. The bed's foot is 0.78 m under the rails, on the flat floor the clear zone cuts; where
/// the rock under the zone is lower than that floor (about one probe in ten) the shoulder's
/// edge hangs 0.3-0.6 m over the dirt, and where a bedded track runs in a hall's air without
/// being counted inside it there is nothing under the bed at all.
#[test]
#[ignore = "fails today: R10-review findings 5 and 6"]
fn realism_the_bed_lies_on_ground() {
    let look = BallastLook::default();
    for seed in SEEDS {
        let w = world(seed);
        let opens = w.opens();
        for seg in w.track.segments() {
            let joints = BedJoints::of(&w.track, seg);
            let mut s = seg.s_start() + 1.0;
            while s < seg.s_end() - 1.0 {
                if bed_factor(seg, s, &opens, joints) == Some(1.0) {
                    for x in [-1.5, 0.0, 1.5] {
                        let g = w.ground(&opens, seg, s, x);
                        assert!(
                            g >= -look.foot_below_rail - 0.3,
                            "seed {seed} s {s:.0}: the ground {:.2} m under the rails, {x} m out, under a bed whose foot is at {:.2}",
                            -g,
                            look.foot_below_rail
                        );
                    }
                }
                s += 2.0;
            }
        }
    }
}

/// How it should be (fails today, R10-review finding 5): cribs are short stacks. Where the
/// ground drops away under a timbered piece (the approach to a hall's mouth, a track in a
/// hall's air near its wall) the stringers should be on a trestle bent, not on cribs stacked
/// 2-9 m high.
#[test]
#[ignore = "fails today: R10-review finding 5"]
fn realism_cribs_are_short() {
    for seed in SEEDS {
        let w = world(seed);
        let opens = w.opens();
        for seg in w.track.segments().filter(|sg| segment_timbered(sg)) {
            let mut s = seg.s_start() + 1.0;
            while s < seg.s_end() - 1.0 {
                if bed_cut(seg, s, &opens, BedJoints::NONE) == Some(1.0)
                    && opens.caverns(seg, s, s).is_empty()
                {
                    for x in [-GAUGE_HALF, GAUGE_HALF] {
                        let h = TIE_UNDERSIDE - TIMBER - w.ground(&opens, seg, s, x);
                        assert!(
                            h <= 1.5,
                            "seed {seed} s {s:.0}: a crib {h:.1} m tall under the stringers"
                        );
                    }
                }
                s += 2.0;
            }
        }
    }
}
