//! What is around the track (round W1b): at a point of the rails, how far to the floor below,
//! the walls beside and the roof above, answered from the density field alone. The supports
//! are chosen from this ("what holds the track here"), so it must not know how the hollow was
//! made: a hall of the layout, a hollow of the field, another track's carve.
//!
//! Bevy-free (SPEC §14).

use glam::DVec3;

use crate::density::{level_basis, DensityField};
use crate::track::{Frame, Track};

/// The rays start this far over the rail plane, on the centre line (inside the clearance
/// envelope, which is always air).
pub const EYE: f64 = 0.5;
/// The side rays are also cast this far under the rail plane, where a bracket or a bridge's
/// abutment would meet the wall (from under the hall's clear zone, so only where the floor is
/// that low).
pub const LOW: f64 = 2.5;

/// Distances from the rails to the rock, metres; `None` where no rock was found within the
/// reach asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Around {
    /// Straight down from the rail plane to the floor.
    pub floor: Option<f64>,
    /// Level, from the centre line to the wall on the left and on the right, at [`EYE`] over
    /// the rail plane.
    pub left: Option<f64>,
    pub right: Option<f64>,
    /// The same [`LOW`] under the rail plane (`None` too where the floor is higher than that).
    pub left_low: Option<f64>,
    pub right_low: Option<f64>,
    /// Straight up from the rail plane to the roof.
    pub roof: Option<f64>,
}

/// What is around the rails at `f`, looking no farther than `reach` metres each way.
pub fn around(field: &DensityField, f: &Frame, reach: f64) -> Around {
    let (right, _) = level_basis(f.tangent);
    let eye = f.pos + DVec3::Y * EYE;
    let floor = field
        .wall_hit(eye, -DVec3::Y, reach + EYE)
        .map(|hit| f.pos.y - hit.y);
    let side = |from: DVec3, dir: DVec3| {
        field
            .wall_hit(from, dir, reach)
            .map(|hit| (hit - from).dot(dir))
    };
    let low = f.pos - DVec3::Y * LOW;
    let low_open = floor.is_none_or(|d| d > LOW + 0.5);
    Around {
        floor,
        left: side(eye, -right),
        right: side(eye, right),
        left_low: low_open.then(|| side(low, -right)).flatten(),
        right_low: low_open.then(|| side(low, right)).flatten(),
        roof: field
            .wall_hit(eye, DVec3::Y, reach)
            .map(|hit| hit.y - f.pos.y),
    }
}

/// [`around`] at every `step` metres of `track` from `s0` to `s1`.
pub fn along(
    field: &DensityField,
    track: &Track,
    s0: f64,
    s1: f64,
    step: f64,
    reach: f64,
) -> Vec<(f64, Around)> {
    let mut out = Vec::new();
    let mut s = s0;
    while s <= s1 {
        if let Some(f) = track.eval(s) {
            out.push((s, around(field, &f, reach)));
        }
        s += step;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::density::DensityParams;
    use crate::track::{PlanParams, Planner};
    use crate::yard::{self, Hold};

    #[test]
    fn the_yard_stations_are_what_the_query_finds() {
        let lap = yard::lap();
        let mut planner = Planner::new(1, PlanParams::yard());
        let mut track = Track::new();
        planner.plan_to(&mut track, yard::LAP_START + lap.len + 50.0);
        let params = DensityParams::default();
        let field = DensityField::new_with_space(&track, 1, params, planner.space().params);
        // The lattice puts the surface within a cell of the carve, and a hollow's slow
        // roughness moves its walls and roof by up to `cavern_noise`.
        let cell = params.cell_size;
        let rough = params.cavern_noise + cell;
        for st in &lap.stations {
            let mid = yard::LAP_START + (st.s0 + st.s1) * 0.5;
            let a = around(&field, &track.eval(mid).unwrap(), 60.0);
            match st.hollow {
                None if matches!(st.work, yard::Work::Ledge(_)) => {
                    // A ledge: the tunnel's floor and its wall on the left, the drop's far
                    // wall on the right.
                    let floor = a.floor.unwrap();
                    assert!(floor > 0.1 && floor < 1.6, "{}: floor {floor:.1}", st.name);
                    let (left, right) = (a.left.unwrap(), a.right.unwrap());
                    assert!(
                        left < 4.1 && right > 12.0,
                        "{}: {left:.1} {right:.1}",
                        st.name
                    );
                }
                None => {
                    // A tunnel: rock close on every side.
                    let floor = a.floor.unwrap();
                    assert!(floor > 0.1 && floor < 1.6, "{}: floor {floor:.1}", st.name);
                    let near = if st.hold == Hold::Set { 4.6 } else { 4.1 };
                    for (what, d) in [("left", a.left), ("right", a.right)] {
                        let d = d.unwrap();
                        assert!(d > 2.0 && d < near, "{}: {what} wall {d:.1}", st.name);
                    }
                    let roof = a.roof.unwrap();
                    assert!(roof > 2.5 && roof < 5.6, "{}: roof {roof:.1}", st.name);
                    assert!(a.left_low.is_none() && a.right_low.is_none());
                }
                Some(h) => {
                    // Rock left under the rails (a shelf, a column) is the floor there.
                    let floor = a.floor.unwrap();
                    let under = match st.work {
                        yard::Work::Shelf { .. } => 0.5,
                        yard::Work::Column { squared: true } => -yard::COLUMN_TOP_SQUARED,
                        yard::Work::Column { squared: false } => -yard::COLUMN_TOP_ROUGH,
                        _ => h.depth,
                    };
                    assert!(
                        (floor - under).abs() < cell + 1.0,
                        "{}: floor {floor:.1}, made {under:.1}",
                        st.name
                    );
                    // The dome's crown is over the hollow's centre line, not over rails that
                    // run beside it.
                    let made = h.height - h.half_width
                        + (h.half_width * h.half_width - h.x_off * h.x_off).sqrt();
                    let roof = a.roof.unwrap();
                    assert!(
                        (roof - made).abs() < rough,
                        "{}: roof {roof:.1}, made {made:.1}",
                        st.name
                    );
                    // The walls at the height of the dome's widest part would be the half
                    // width away; at the rails' height the dome is narrower where its centre
                    // is far above or below them.
                    let dy = EYE - (h.height - h.half_width);
                    let hw = if dy > 0.0 {
                        (h.half_width * h.half_width - dy * dy).max(0.0).sqrt()
                    } else {
                        h.half_width
                    };
                    for (what, d, made) in [
                        ("left", a.left, hw - h.x_off),
                        ("right", a.right, hw + h.x_off),
                    ] {
                        let d = d.unwrap();
                        assert!(
                            (d - made).abs() < rough + 1.0,
                            "{}: {what} wall {d:.1}, made {made:.1}",
                            st.name
                        );
                    }
                    assert_eq!(
                        a.left_low.is_some(),
                        under > LOW + 0.5 + cell,
                        "{}",
                        st.name
                    );
                }
            }
        }
    }

    #[test]
    fn nothing_within_reach_is_none() {
        let lap = yard::lap();
        let mut planner = Planner::new(1, PlanParams::yard());
        let mut track = Track::new();
        planner.plan_to(&mut track, yard::LAP_START + lap.len + 50.0);
        let field = DensityField::new_with_space(
            &track,
            1,
            DensityParams::default(),
            planner.space().params,
        );
        let bridge = lap
            .stations
            .iter()
            .find(|st| st.name == "strutted bridge")
            .unwrap();
        let mid = yard::LAP_START + (bridge.s0 + bridge.s1) * 0.5;
        let a = around(&field, &track.eval(mid).unwrap(), 9.0);
        assert_eq!(a.floor, None, "the crossing's floor is out of a 9 m reach");
        assert_eq!(a.roof, None);
        assert_eq!((a.left, a.right), (None, None));
        assert!(around(&field, &track.eval(mid).unwrap(), 30.0)
            .floor
            .is_some());
    }
}
