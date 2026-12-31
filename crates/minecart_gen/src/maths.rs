//! The one maths library (`libm`): the system's own `sin`, `cos` and `ln` differ between
//! Windows and Linux from about the twelfth digit, and the same seed must give the same mine
//! on both. Nothing in `mine/` calls the system's, nor do the pieces, the turtle and the speed
//! model it lays its lines with (`tests/mine.rs`, `the_same_mine_on_every_machine`).

use glam::{DQuat, DVec3};

pub fn sin(x: f64) -> f64 {
    libm::sin(x)
}
pub fn cos(x: f64) -> f64 {
    libm::cos(x)
}
pub fn tan(x: f64) -> f64 {
    libm::tan(x)
}
pub fn sin_cos(x: f64) -> (f64, f64) {
    (sin(x), cos(x))
}
pub fn atan(x: f64) -> f64 {
    libm::atan(x)
}
pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}
pub fn asin(x: f64) -> f64 {
    libm::asin(x)
}
pub fn exp(x: f64) -> f64 {
    libm::exp(x)
}
pub fn ln(x: f64) -> f64 {
    libm::log(x)
}
/// A turn of `angle` round `axis` (unit): `DQuat::from_axis_angle` calls the system's.
pub fn turn(axis: DVec3, angle: f64) -> DQuat {
    let (s, c) = sin_cos(0.5 * angle);
    let v = axis * s;
    DQuat::from_xyzw(v.x, v.y, v.z, c)
}
/// The length of (a, b): a square root is exact on every machine, `hypot` is not.
pub fn len2(a: f64, b: f64) -> f64 {
    (a * a + b * b).sqrt()
}
/// The direction of a heading in the plane (x, z).
pub fn dir(psi: f64) -> [f64; 2] {
    [cos(psi), sin(psi)]
}
/// `p.floor()`, digit for digit, for numbers of less than 2^52: without the instruction for it, which
/// a program for every PC may not use, that is three calls of the system's library.
#[inline]
pub fn floor3(p: DVec3) -> DVec3 {
    let one = |x: f64| {
        let t = x as i64 as f64;
        t - f64::from(u8::from(t > x))
    };
    DVec3::new(one(p.x), one(p.y), one(p.z))
}
/// `p.round()`, in the same way.
#[inline]
pub fn round3(p: DVec3) -> [i64; 3] {
    let one = |x: f64| {
        let t = x as i64;
        // (Exact: they lie less than 1 apart.)
        let off = x - t as f64;
        t + i64::from(off >= 0.5) - i64::from(off <= -0.5)
    };
    [one(p.x), one(p.y), one(p.z)]
}
/// Rounded to a millionth: takes the last digits off a number that older code worked out with
/// the system's functions.
pub fn settled(x: f64) -> f64 {
    (x * 1e6).round() / 1e6
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_numbers_come_out_as_the_system_has_them() {
        let half = 0.5f64;
        let edge = [
            half,
            half.next_down(),
            half.next_up(),
            0.0,
            1.0f64.next_down(),
        ];
        let near = (-40..40).flat_map(|k| edge.map(|e| f64::from(k) + e));
        let far = (0..20_000u64).map(|k| {
            let k = crate::rng::mix64(k);
            (k as i64 as f64) / 2f64.powi(11 + (k % 50) as i32)
        });
        for x in near.chain(far) {
            for x in [x, -x] {
                let p = DVec3::new(x, -x, x * 0.37);
                assert_eq!(floor3(p), p.floor());
                assert_eq!(round3(p), p.round().as_i64vec3().to_array());
            }
        }
    }
}
