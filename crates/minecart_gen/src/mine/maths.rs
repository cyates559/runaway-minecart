//! The one maths library of the mine (`libm`): the system's own `sin`, `cos` and `ln` differ
//! between Windows and Linux from about the twelfth digit, and the same seed must give the
//! same mine on both. Nothing in this folder calls the system's.

pub fn sin(x: f64) -> f64 {
    libm::sin(x)
}
pub fn cos(x: f64) -> f64 {
    libm::cos(x)
}
pub fn tan(x: f64) -> f64 {
    libm::tan(x)
}
pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}
pub fn asin(x: f64) -> f64 {
    libm::asin(x)
}
pub fn ln(x: f64) -> f64 {
    libm::log(x)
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
