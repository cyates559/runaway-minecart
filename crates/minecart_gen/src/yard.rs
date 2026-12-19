//! The test yard (round W1b, user 2026-12-19: "I'd love to just test those first"): one fixed
//! piece of track across made-up hollows, a station per support, repeating lap after lap. It
//! is not part of any seed's mine: the planner lays these pieces instead of drawing its own
//! only when [`crate::track::PlanParams::yard`] is set, and the layout places these hollows
//! instead of the seed's caverns only when [`crate::space::SpaceParams::yard`] is set. Both
//! are off by default, so every seed and the goldens stay as they are.
//!
//! Decisions (user, 2026-12-19, grilled by impl-w1b): one line with no switches, a station
//! after another with plain tunnel between; the lap repeats forever, lower down; the supports
//! the game has (the bed, the set, the crib, the trestle) are the first stations.
//!
//! Every size in this file is the pane's placeholder until the user has decided it on the yard.

use std::sync::OnceLock;

use crate::space::{SpaceKind, Span, Stretch};
use crate::track::Piece;

/// What holds the track at a station.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    /// The supports the game has: the gravel bed on the tunnel floor, the timber sets of a
    /// timbered stretch, stringers on cribs on a steep grade, the trestle across a hall.
    Bed,
    Set,
    Crib,
    Trestle,
    /// A made-up hollow with no support of its own yet (the game's trestle stands in it).
    Open,
}

/// The shape of a station's hollow, in the layout's terms ([`crate::space::Section`]): a dome
/// of radius `half_width` whose crown is `height` over the rails, over a slot of the same
/// half-width down to a floor `depth` under the rails, its centre line `x_off` to the right of
/// the track.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hollow {
    pub half_width: f64,
    pub depth: f64,
    pub height: f64,
    pub x_off: f64,
}

/// One station of the lap, by arc length from the lap's start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Station {
    pub name: &'static str,
    pub hold: Hold,
    pub s0: f64,
    pub s1: f64,
    pub hollow: Option<Hollow>,
}

/// The planner's first straight in the yard (the cart starts on it), then a short grade that
/// eases the descent to [`PITCH_DEG`]; the first lap starts after both.
pub const FIRST_STRAIGHT: f64 = 26.0;
const LEAD_GRADE: f64 = 12.0;
pub const LAP_START: f64 = FIRST_STRAIGHT + LEAD_GRADE;
/// The yard's steady descent, degrees (the planner's root pitch is −4°).
pub const PITCH_DEG: f64 = -3.0;
const ROOT_PITCH_DEG: f64 = -4.0;
/// Plain tunnel on the station's own straight before and after a hollow, so the pieces beside
/// it are farther than `density::HALL_TIMBER_REACH` from it and keep their bed.
const HOLLOW_LEAD: f64 = 40.0;

/// One lap: its pieces in order, its stations, its length.
pub struct Lap {
    pub pieces: Vec<Piece>,
    pub stations: Vec<Station>,
    pub len: f64,
}

fn bend(left: bool) -> Piece {
    Piece::SBend {
        radius: 60.0,
        angle: if left { 1.0 } else { -1.0 } * 12.0_f64.to_radians(),
        straight_len: 0.0,
    }
}

/// The lap (built once).
pub fn lap() -> &'static Lap {
    static LAP: OnceLock<Lap> = OnceLock::new();
    LAP.get_or_init(|| {
        let mut lap = Lap {
            pieces: Vec::new(),
            stations: Vec::new(),
            len: 0.0,
        };
        let mut left = true;
        let mut tunnel = |lap: &mut Lap| {
            let p = bend(left);
            left = !left;
            lap.len += p.len();
            lap.pieces.push(p);
        };
        let plain = |lap: &mut Lap, name, hold, piece: Piece| {
            lap.stations.push(Station {
                name,
                hold,
                s0: lap.len,
                s1: lap.len + piece.len(),
                hollow: None,
            });
            lap.len += piece.len();
            lap.pieces.push(piece);
        };
        let hollow = |lap: &mut Lap, name, hold, len: f64, h: Hollow| {
            let piece = Piece::Straight {
                len: len + 2.0 * HOLLOW_LEAD,
            };
            lap.stations.push(Station {
                name,
                hold,
                s0: lap.len + HOLLOW_LEAD,
                s1: lap.len + HOLLOW_LEAD + len,
                hollow: Some(h),
            });
            lap.len += piece.len();
            lap.pieces.push(piece);
        };
        // The supports the game has.
        plain(
            &mut lap,
            "gravel bed",
            Hold::Bed,
            Piece::Straight { len: 60.0 },
        );
        tunnel(&mut lap);
        plain(
            &mut lap,
            "timber sets",
            Hold::Set,
            Piece::Straight { len: 60.0 },
        );
        tunnel(&mut lap);
        plain(
            &mut lap,
            "cribs on a grade",
            Hold::Crib,
            Piece::Drop {
                drop_angle: 7.0_f64.to_radians(),
                ramp_len: 8.0,
                hold_len: 24.0,
            },
        );
        tunnel(&mut lap);
        hollow(
            &mut lap,
            "trestle",
            Hold::Trestle,
            70.0,
            Hollow {
                half_width: 14.0,
                depth: 10.0,
                height: 12.0,
                x_off: 0.0,
            },
        );
        tunnel(&mut lap);
        // The made-up hollows.
        hollow(
            &mut lap,
            "pit",
            Hold::Open,
            60.0,
            Hollow {
                half_width: 12.0,
                depth: 22.0,
                height: 10.0,
                x_off: 0.0,
            },
        );
        tunnel(&mut lap);
        hollow(
            &mut lap,
            "chasm",
            Hold::Open,
            50.0,
            Hollow {
                half_width: 4.5,
                depth: 36.0,
                height: 25.0,
                x_off: 0.0,
            },
        );
        tunnel(&mut lap);
        hollow(
            &mut lap,
            "wall beside",
            Hold::Open,
            60.0,
            Hollow {
                half_width: 11.0,
                depth: 30.0,
                height: 12.0,
                x_off: 7.0,
            },
        );
        tunnel(&mut lap);
        hollow(
            &mut lap,
            "high roof",
            Hold::Open,
            60.0,
            Hollow {
                half_width: 11.0,
                depth: 30.0,
                height: 6.0,
                x_off: 0.0,
            },
        );
        tunnel(&mut lap);
        lap
    })
}

/// The `k`-th piece the planner lays after its first straight.
pub fn piece(k: u64) -> Piece {
    if k == 0 {
        return Piece::Grade {
            len: LEAD_GRADE,
            pitch_delta: (PITCH_DEG - ROOT_PITCH_DEG).to_radians(),
        };
    }
    let lap = lap();
    lap.pieces[((k - 1) % lap.pieces.len() as u64) as usize]
}

/// The lap number and the arc length from that lap's start, for a track arc length.
pub fn lap_of(s: f64) -> Option<(u64, f64)> {
    if s < LAP_START {
        return None;
    }
    let len = lap().len;
    let k = ((s - LAP_START) / len).floor();
    Some((k as u64, s - LAP_START - k * len))
}

/// Every station that overlaps `s_lo..s_hi`, with the lap it is on and its span on the track.
pub fn stations_between(s_lo: f64, s_hi: f64) -> Vec<(u64, &'static Station, f64, f64)> {
    let lap = lap();
    let mut out = Vec::new();
    if s_hi < LAP_START {
        return out;
    }
    let k0 = lap_of(s_lo.max(LAP_START)).map_or(0, |(k, _)| k);
    let mut k = k0;
    loop {
        let base = LAP_START + k as f64 * lap.len;
        if base > s_hi {
            break;
        }
        for st in &lap.stations {
            let (a, b) = (base + st.s0, base + st.s1);
            if b >= s_lo && a <= s_hi {
                out.push((k, st, a, b));
            }
        }
        k += 1;
    }
    out
}

/// The station at `s`, with its span on the track.
pub fn station_at(s: f64) -> Option<(&'static Station, f64, f64)> {
    stations_between(s, s)
        .into_iter()
        .find(|(_, _, a, b)| s >= *a && s <= *b)
        .map(|(_, st, a, b)| (st, a, b))
}

/// A station's number on the lap, from 1 (the pictures and the HUD name it so).
pub fn station_no(st: &Station) -> usize {
    lap()
        .stations
        .iter()
        .position(|x| std::ptr::eq(x, st))
        .map_or(0, |i| i + 1)
}

fn index_of(lap_no: u64, st: &Station) -> u64 {
    let lap = lap();
    let i = lap
        .stations
        .iter()
        .position(|x| std::ptr::eq(x, st))
        .unwrap_or(0);
    lap_no * lap.stations.len() as u64 + i as u64
}

/// The hollows that overlap `s_lo..s_hi`, as the layout's open spans.
pub fn open_spans(s_lo: f64, s_hi: f64) -> Vec<Span> {
    stations_between(s_lo, s_hi)
        .into_iter()
        .filter(|(_, st, _, _)| st.hollow.is_some())
        .map(|(k, st, a, b)| Span {
            kind: SpaceKind::Cavern,
            s0: a,
            s1: b,
            index: index_of(k, st),
        })
        .collect()
}

/// The hollow of an open span from [`open_spans`].
pub fn hollow_of(index: u64) -> Hollow {
    let lap = lap();
    lap.stations[(index % lap.stations.len() as u64) as usize]
        .hollow
        .expect("an open span of the yard is a station with a hollow")
}

/// The timber draw at `s`: the stretch containing it and whether it is timbered (the station
/// of the sets is, nothing else).
pub fn stretch_at(s: f64) -> Option<(Stretch, bool)> {
    if s < 0.0 {
        return None;
    }
    if let Some((k, st, a, b)) = stations_between(s, s)
        .into_iter()
        .find(|(_, st, a, b)| st.hold == Hold::Set && s >= *a && s < *b)
    {
        return Some((
            Stretch {
                s0: a,
                s1: b,
                index: index_of(k, st),
            },
            true,
        ));
    }
    Some((
        Stretch {
            s0: s,
            s1: s + 1.0,
            index: u64::MAX,
        },
        false,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::density::{segment_timbered, DensityField, DensityParams};
    use crate::track::{PlanParams, Planner, Track};

    fn planned(dist: f64) -> (Planner, Track) {
        let mut planner = Planner::new(1, PlanParams::yard());
        let mut track = Track::new();
        planner.plan_to(&mut track, dist);
        (planner, track)
    }

    #[test]
    fn the_yard_lays_its_pieces_lap_after_lap() {
        let lap = lap();
        let (_, track) = planned(LAP_START + 2.2 * lap.len);
        let segs: Vec<_> = track.segments().collect();
        assert!(segs.len() > 2 * lap.pieces.len());
        // The lap starts where the table says, and the second lap repeats the first.
        assert!((segs[2].s_start() - LAP_START).abs() < 1e-9);
        for (i, piece) in lap.pieces.iter().enumerate() {
            assert_eq!(segs[2 + i].piece, *piece);
            assert_eq!(segs[2 + i + lap.pieces.len()].piece, *piece);
        }
        let second = segs[2 + lap.pieces.len()].s_start();
        assert!((second - LAP_START - lap.len).abs() < 1e-6);
        // No switch, no hazard, nothing forced.
        assert!(track.switches().is_empty());
        assert!(segs.iter().all(|g| g.hazards.is_empty() && !g.info.forced));
        // It keeps going down and never comes near itself.
        let pts: Vec<_> = segs
            .iter()
            .flat_map(|g| g.samples.iter().step_by(16))
            .map(|smp| (smp.s, smp.frame.pos))
            .collect();
        assert!(pts.windows(2).all(|w| w[1].1.y <= w[0].1.y));
        for (i, (sa, pa)) in pts.iter().enumerate() {
            for (sb, pb) in &pts[i + 1..] {
                assert!(sb - sa < 60.0 || pa.distance(*pb) > 30.0);
            }
        }
    }

    #[test]
    fn every_station_is_what_its_name_says() {
        let lap = lap();
        let (planner, track) = planned(LAP_START + lap.len + 50.0);
        let space = planner.space();
        for st in &lap.stations {
            let (a, b) = (LAP_START + st.s0, LAP_START + st.s1);
            let mid = (a + b) * 0.5;
            let seg = track.segment_at(mid).unwrap();
            let sec = space.section_at(mid);
            match st.hold {
                Hold::Bed => {
                    assert!(!segment_timbered(seg), "{}: bedded", st.name);
                    assert!(sec.kind == SpaceKind::Tunnel && space.timbered_at(mid).is_none());
                }
                Hold::Set => {
                    assert!(space.timbered_at(mid).is_some(), "{}: sets", st.name);
                    assert!(space.timbered_at(a - 5.0).is_none());
                }
                Hold::Crib => {
                    assert!(segment_timbered(seg), "{}: on timber", st.name);
                    assert!(sec.kind == SpaceKind::Tunnel);
                }
                Hold::Trestle | Hold::Open => {
                    let h = st.hollow.unwrap();
                    assert_eq!(sec.kind, SpaceKind::Cavern, "{}", st.name);
                    assert!((sec.t - 1.0).abs() < 1e-9);
                    assert_eq!(
                        (sec.half_width, sec.depth, sec.height, sec.x_off),
                        (h.half_width, h.depth, h.height, h.x_off)
                    );
                    // The hollow lies on a straight, clear of the bends.
                    assert!(matches!(seg.piece, Piece::Straight { .. }));
                    assert!(seg.s_start() <= a - HOLLOW_LEAD + 1e-6);
                    assert!(seg.s_end() >= b + HOLLOW_LEAD - 1e-6);
                }
            }
        }
        // The bends between stations keep their bed.
        for seg in track.segments() {
            if matches!(seg.piece, Piece::SBend { .. }) {
                assert!(!segment_timbered(seg), "bend at {:.0} m", seg.s_start());
            }
        }
    }

    #[test]
    fn the_hollows_are_carved_and_the_envelope_is_air() {
        let lap = lap();
        let (planner, track) = planned(LAP_START + lap.len + 50.0);
        let field = DensityField::new_with_space(
            &track,
            1,
            DensityParams::default(),
            planner.space().params,
        );
        for st in lap.stations.iter().filter(|st| st.hollow.is_some()) {
            let h = st.hollow.unwrap();
            let mid = LAP_START + (st.s0 + st.s1) * 0.5;
            let f = track.eval(mid).unwrap();
            // Air over the rails and well under them, rock under the floor.
            assert!(field.density(f.pos + f.up * 0.5) < 0.0, "{}", st.name);
            let down = h.depth * 0.6;
            assert!(
                field.density(f.pos - glam::DVec3::Y * down) < 0.0,
                "{}: air {down:.0} m under the rails",
                st.name
            );
            assert!(
                field.density(f.pos - glam::DVec3::Y * (h.depth + 6.0)) > 0.0,
                "{}: rock under the floor",
                st.name
            );
        }
    }
}
