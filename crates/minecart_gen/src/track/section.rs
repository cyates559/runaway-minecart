//! The cart's cross-section and the side-obstacle test (SPEC §7.2 "Side obstacle", §16 "Cart
//! cross-section", R7). The section is a small set of convex polygons in the track frame (`x`
//! right, `y` up from the rail plane, metres) for the cart at rest; [`cart_polygons`] rolls it
//! by `φ` about a pivot rail exactly like the sim's roll body, and [`polygons_hit_rect`] is the
//! separating-axis test against an obstacle's rectangle. The planner uses it to decide where a
//! beam may go (inside the resting cart, outside the dodging one) and the sim runs it every
//! tick, so what is drawn, what is planned and what kills agree.

/// A rectangle in the cross-section plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x0: f64,
    pub x1: f64,
    pub y0: f64,
    pub y1: f64,
}

impl Rect {
    pub fn corners(&self) -> [(f64, f64); 4] {
        [
            (self.x0, self.y0),
            (self.x1, self.y0),
            (self.x1, self.y1),
            (self.x0, self.y1),
        ]
    }
}

/// Outer half-width of the section (the wheel faces and the tub's rim), metres.
pub const SECTION_HALF_WIDTH: f64 = 0.50;
/// Height of the section (the corner caps above the rim), metres above the rail plane.
pub const SECTION_HEIGHT: f64 = 1.10;
/// The cart's length along the track, metres (the obstacle test spans half of it each way).
pub const CART_LENGTH: f64 = 1.30;

/// Wheels and chassis: a box from the rail plane to the wheel tops, out to the wheel faces.
const WHEEL_BOX: [(f64, f64); 4] = [(-0.50, 0.0), (0.50, 0.0), (0.50, 0.39), (-0.50, 0.39)];
/// The tub with its planks and steel: tapered from the bottom to the rim, caps on top.
const TUB: [(f64, f64); 6] = [
    (-0.365, 0.355),
    (0.365, 0.355),
    (0.50, 1.01),
    (0.50, 1.10),
    (-0.50, 1.10),
    (-0.50, 1.01),
];

/// The resting cart's section: convex parts, each counter-clockwise.
pub fn cart_section() -> [Vec<(f64, f64)>; 2] {
    [WHEEL_BOX.to_vec(), TUB.to_vec()]
}

/// Roll the section by `phi` about the pivot rail at `(pivot_x, 0)`. Positive `phi` lifts the
/// left wheels (clockwise seen from behind), the sim's convention (SPEC §4.3 "Torque sign").
pub fn cart_polygons(phi: f64, pivot_x: f64) -> [Vec<(f64, f64)>; 2] {
    let (s, c) = phi.sin_cos();
    let roll = |(x, y): (f64, f64)| {
        let dx = x - pivot_x;
        (pivot_x + dx * c + y * s, -dx * s + y * c)
    };
    let mut parts = cart_section();
    for part in parts.iter_mut() {
        for p in part.iter_mut() {
            *p = roll(*p);
        }
    }
    parts
}

/// Does the convex polygon `poly` overlap the axis-aligned `rect`? Separating-axis test: the
/// two rectangle axes plus every polygon edge normal.
pub fn polygon_hits_rect(poly: &[(f64, f64)], rect: &Rect) -> bool {
    let corners = rect.corners();
    let project = |pts: &[(f64, f64)], (ax, ay): (f64, f64)| {
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for (x, y) in pts {
            let d = x * ax + y * ay;
            lo = lo.min(d);
            hi = hi.max(d);
        }
        (lo, hi)
    };
    let separated = |axis: (f64, f64)| {
        let (a0, a1) = project(poly, axis);
        let (b0, b1) = project(&corners, axis);
        a1 < b0 || b1 < a0
    };
    if separated((1.0, 0.0)) || separated((0.0, 1.0)) {
        return false;
    }
    for i in 0..poly.len() {
        let (x0, y0) = poly[i];
        let (x1, y1) = poly[(i + 1) % poly.len()];
        let (ex, ey) = (x1 - x0, y1 - y0);
        let len = (ex * ex + ey * ey).sqrt();
        if len < 1e-12 {
            continue;
        }
        if separated((-ey / len, ex / len)) {
            return false;
        }
    }
    true
}

/// Whether two convex shapes overlap by more than a millimetre (for what is drawn: a face of
/// rock or a length of steel against the cart's section).
pub fn polygons_overlap(a: &[(f64, f64)], b: &[(f64, f64)]) -> bool {
    let apart = |of: &[(f64, f64)]| {
        (0..of.len()).any(|i| {
            let (p, q) = (of[i], of[(i + 1) % of.len()]);
            let (x, y) = (q.0 - p.0, q.1 - p.1);
            let len = x.hypot(y);
            if len < 1e-9 {
                return false;
            }
            let span = |s: &[(f64, f64)]| {
                s.iter()
                    .map(|p| (x * p.1 - y * p.0) / len)
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |m, d| {
                        (m.0.min(d), m.1.max(d))
                    })
            };
            let (m, n) = (span(a), span(b));
            m.1 <= n.0 + 1e-3 || n.1 <= m.0 + 1e-3
        })
    };
    !apart(a) && !apart(b)
}

/// Does any part of the cart's section hit `rect`?
pub fn polygons_hit_rect(parts: &[Vec<(f64, f64)>], rect: &Rect) -> bool {
    parts.iter().any(|p| polygon_hits_rect(p, rect))
}

/// Does the cart rolled by `phi` on the pivot rail at `pivot_x` hit `rect`?
pub fn cart_hits_rect(phi: f64, pivot_x: f64, rect: &Rect) -> bool {
    polygons_hit_rect(&cart_polygons(phi, pivot_x), rect)
}

/// The obstacle rectangle of a side obstacle in the cross-section: `side_sign` is +1 for the
/// right wall, −1 for the left; `inner` is the unsigned distance from the centre line to the
/// obstacle's inner face; it extends outward to `outer` (into the wall).
pub fn obstacle_rect(side_sign: f64, inner: f64, outer: f64, y_lo: f64, y_hi: f64) -> Rect {
    let (a, b) = (side_sign * inner, side_sign * outer);
    Rect {
        x0: a.min(b),
        x1: a.max(b),
        y0: y_lo,
        y1: y_hi,
    }
}

/// Where a side obstacle on `side_sign`'s wall may begin (SPEC §7.2): the smallest `inner`
/// (distance from the centre line to the obstacle's inner face) in the band `y_lo..y_hi` that
/// the cart rolled about the far rail (`pivot_x = -side_sign·b`) by any angle from `phi_dodge`
/// to `phi_dodge + slack` clears by `margin` (a steeper roll swings the lifted wheels up and
/// can lift them into a low beam, so the whole range the player may hold has to clear).
/// `None` when even the cart's own edge is not cleared, or when the resting cart would not hit
/// what is left (the obstacle would be thinner than `min_depth`).
#[allow(clippy::too_many_arguments)]
pub fn obstacle_inner(
    side_sign: f64,
    b: f64,
    phi_dodge: f64,
    slack: f64,
    y_lo: f64,
    y_hi: f64,
    margin: f64,
    min_depth: f64,
) -> Option<f64> {
    // Lifting the wheels on the obstacle's side: pivot on the far rail; positive φ lifts the
    // left wheels, so a right-wall obstacle (side +1) needs a negative roll.
    let pivot_x = -side_sign * b;
    let steps = (slack / 2.5_f64.to_radians()).ceil().max(1.0) as usize;
    let dodged: Vec<[Vec<(f64, f64)>; 2]> = (0..=steps)
        .map(|k| {
            cart_polygons(
                -side_sign * (phi_dodge + slack * k as f64 / steps as f64),
                pivot_x,
            )
        })
        .collect();
    let outer = SECTION_HALF_WIDTH + 3.0;
    let mut inner = 0.0;
    while inner <= SECTION_HALF_WIDTH {
        let rect = obstacle_rect(side_sign, inner - margin, outer, y_lo, y_hi);
        if !dodged.iter().any(|d| polygons_hit_rect(d, &rect)) {
            break;
        }
        inner += 0.01;
    }
    if inner > SECTION_HALF_WIDTH {
        return None;
    }
    let depth = SECTION_HALF_WIDTH - inner;
    if depth < min_depth {
        return None;
    }
    let rect = obstacle_rect(side_sign, inner, outer, y_lo, y_hi);
    let rest = cart_section();
    polygons_hit_rect(&rest, &rect).then_some(inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sat_overlap_and_separation() {
        let sq = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        assert!(polygon_hits_rect(
            &sq,
            &Rect {
                x0: 0.5,
                x1: 2.0,
                y0: 0.5,
                y1: 2.0
            }
        ));
        assert!(!polygon_hits_rect(
            &sq,
            &Rect {
                x0: 1.1,
                x1: 2.0,
                y0: 0.0,
                y1: 1.0
            }
        ));
        assert!(!polygon_hits_rect(
            &sq,
            &Rect {
                x0: 0.0,
                x1: 1.0,
                y0: 1.1,
                y1: 2.0
            }
        ));
        // A diamond misses a rectangle that its bounding box would hit.
        let diamond = vec![(1.0, 0.0), (2.0, 1.0), (1.0, 2.0), (0.0, 1.0)];
        assert!(!polygon_hits_rect(
            &diamond,
            &Rect {
                x0: 1.7,
                x1: 2.5,
                y0: 1.7,
                y1: 2.5
            }
        ));
        assert!(polygon_hits_rect(
            &diamond,
            &Rect {
                x0: 1.4,
                x1: 2.5,
                y0: 1.4,
                y1: 2.5
            }
        ));
    }

    /// A positive roll lifts the left side: the left top corner rises, the right one dips.
    #[test]
    fn roll_sign_matches_the_sim() {
        let b = 0.45;
        let parts = cart_polygons(20.0_f64.to_radians(), b);
        let left_top = parts[1][4];
        let right_top = parts[1][2];
        assert!(left_top.1 > 1.10, "{left_top:?}");
        assert!(right_top.1 < 1.10, "{right_top:?}");
        // The pivot rail's point stays put.
        let wheel_right_bottom = parts[0][1];
        assert!((wheel_right_bottom.0 - 0.5).abs() < 0.05 && wheel_right_bottom.1.abs() < 0.03);
    }

    /// SPEC §7.2: a beam high on the right wall sits inside the resting cart and outside the
    /// cart rolled 25° on the left rail; the mirror case holds on the left.
    #[test]
    fn beam_region_matches_the_spec_estimate() {
        let b = 0.45;
        let phi = 25.0_f64.to_radians();
        let slack = 15.0_f64.to_radians();
        let inner = obstacle_inner(1.0, b, phi, slack, 0.9, 1.1, 0.1, 0.15).expect("placeable");
        // The spec estimates the top edge moves ≈ 0.45 m inward at 25°; with the margin the
        // beam may start around x = 0.15.
        assert!(inner > 0.05 && inner < 0.30, "inner {inner}");
        let rect = obstacle_rect(1.0, inner, 3.0, 0.9, 1.1);
        assert!(cart_hits_rect(0.0, 0.0, &rect), "the resting cart hits it");
        assert!(
            !cart_hits_rect(-phi, -b, &rect),
            "the dodging cart clears it"
        );
        assert!(
            cart_hits_rect(-10.0_f64.to_radians(), -b, &rect),
            "a shallow dodge still hits"
        );
        assert!(
            !cart_hits_rect(-40.0_f64.to_radians(), -b, &rect),
            "a deeper dodge clears too"
        );
        // Lifting the wrong wheels (pivot on the right rail) tilts the cart into the beam.
        assert!(cart_hits_rect(phi, b, &rect));
        // Mirror.
        let inner_l = obstacle_inner(-1.0, b, phi, slack, 0.9, 1.1, 0.1, 0.15).expect("placeable");
        assert!((inner_l - inner).abs() < 1e-9);
        let rect_l = obstacle_rect(-1.0, inner_l, 3.0, 0.9, 1.1);
        assert!(!cart_hits_rect(phi, b, &rect_l));
        assert!(cart_hits_rect(0.0, 0.0, &rect_l));
        // A low rock on the rail side is cleared because the lifted wheels fly over it; it
        // has to start further out than a high beam, since the wheels rise before they move in.
        let inner_low =
            obstacle_inner(1.0, b, phi, slack, 0.08, 0.30, 0.1, 0.15).expect("placeable");
        assert!(inner_low > inner, "low {inner_low} vs high {inner}");
        let low = obstacle_rect(1.0, inner_low, 3.0, 0.08, 0.30);
        assert!(cart_hits_rect(0.0, 0.0, &low));
        assert!(!cart_hits_rect(-phi, -b, &low) && !cart_hits_rect(-phi - slack, -b, &low));
        // Clearing the whole range of dodge angles never lets a beam start further in than
        // clearing the exact angle does (the wheel swings up through low bands as the roll
        // steepens); a band at wheel-top height is too thin to place at all.
        let narrow = obstacle_inner(1.0, b, phi, 0.0, 0.85, 1.05, 0.1, 0.0).expect("placeable");
        let ranged = obstacle_inner(1.0, b, phi, slack, 0.85, 1.05, 0.1, 0.0).expect("placeable");
        assert!(
            ranged >= narrow - 1e-9,
            "ranged {ranged} vs narrow {narrow}"
        );
        // At the tub's waist the resting cart is too narrow to be hit by what the dodge leaves.
        assert!(obstacle_inner(1.0, b, phi, slack, 0.55, 0.75, 0.1, 0.15).is_none());
    }
}
