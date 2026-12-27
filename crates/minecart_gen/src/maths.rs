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
/// Rounded to a millionth: takes the last digits off a number that older code worked out with
/// the system's functions.
pub fn settled(x: f64) -> f64 {
    (x * 1e6).round() / 1e6
}
