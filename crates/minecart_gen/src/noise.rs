//! Hash-based gradient noise and fbm (SPEC §6.1 `wall_noise`), f64, deterministic from a seed
//! and the lattice point alone (no tables, no shared state), so a density sample depends only on
//! its world position.

// The new mine's rock asks it: the same on every machine (clippy.toml).
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

use std::cell::Cell;

use glam::DVec3;

use crate::maths::floor3;
use crate::rng::mix64;

/// A unit-ish gradient for a lattice point: one of 12 edge directions of a cube, picked by a hash
/// (the classic Perlin set, which avoids the axis-aligned bias of random gradients).
const GRADIENTS: [DVec3; 12] = [
    DVec3::new(1.0, 1.0, 0.0),
    DVec3::new(-1.0, 1.0, 0.0),
    DVec3::new(1.0, -1.0, 0.0),
    DVec3::new(-1.0, -1.0, 0.0),
    DVec3::new(1.0, 0.0, 1.0),
    DVec3::new(-1.0, 0.0, 1.0),
    DVec3::new(1.0, 0.0, -1.0),
    DVec3::new(-1.0, 0.0, -1.0),
    DVec3::new(0.0, 1.0, 1.0),
    DVec3::new(0.0, -1.0, 1.0),
    DVec3::new(0.0, 1.0, -1.0),
    DVec3::new(0.0, -1.0, -1.0),
];

/// Which gradients the eight corners of a lattice cell have, four bits each, the first of x,
/// y, z the lowest; and a mark that there is anything at all.
type Cell8 = ((u64, i64, i64, i64), u64);
const THERE: u64 = 1 << 63;

thread_local! {
    /// The cells asked lately: spots are asked close to one another, and rolling a cell's
    /// gradients is most of the work. What is remembered never changes an answer.
    static LATELY: [Cell<Cell8>; 256] = const { [const { Cell::new(((0, 0, 0, 0), 0)) }; 256] };
}

/// The gradients of the lattice cell from `(i, j, k)` up.
#[inline]
fn gradients(seed: u64, i: i64, j: i64, k: i64) -> u64 {
    const BY: [u64; 3] = [
        0x9E37_79B9_7F4A_7C15,
        0xC2B2_AE3D_27D4_EB4F,
        0x1656_67B1_9E37_79F9,
    ];
    let (x, y, z) = (
        (i as u64).wrapping_mul(BY[0]),
        (j as u64).wrapping_mul(BY[1]),
        (k as u64).wrapping_mul(BY[2]),
    );
    let h = seed ^ x ^ y ^ z;
    LATELY.with(|lately| {
        let one = &lately[((h ^ (h >> 29)) & 255) as usize];
        let (of, all) = one.get();
        if all != 0 && of == (seed, i, j, k) {
            return all;
        }
        let corner = |n: u64| {
            let x = if n & 1 > 0 { x.wrapping_add(BY[0]) } else { x };
            let y = if n & 2 > 0 { y.wrapping_add(BY[1]) } else { y };
            let z = if n & 4 > 0 { z.wrapping_add(BY[2]) } else { z };
            (mix64(seed ^ x ^ y ^ z) % 12) << (4 * n)
        };
        let all = (0..8).fold(THERE, |all, n| all | corner(n));
        one.set(((seed, i, j, k), all));
        all
    })
}

/// Quintic fade, so the gradient of the noise is continuous across lattice cells.
#[inline]
fn fade(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// Gradient (Perlin) noise at `p`, in about `[-1, 1]`, lattice spacing 1.
pub fn gradient_noise(seed: u64, p: DVec3) -> f64 {
    let f = floor3(p);
    let (i, j, k) = (f.x as i64, f.y as i64, f.z as i64);
    let d = p - f;
    let (u, v, w) = (fade(d.x), fade(d.y), fade(d.z));
    let all = gradients(seed, i, j, k);
    let corner = |di: i64, dj: i64, dk: i64| -> f64 {
        let g = GRADIENTS[(all >> (4 * (di + 2 * dj + 4 * dk)) & 15) as usize];
        g.dot(d - DVec3::new(di as f64, dj as f64, dk as f64))
    };
    let lerp = |a: f64, b: f64, t: f64| a + (b - a) * t;
    let x00 = lerp(corner(0, 0, 0), corner(1, 0, 0), u);
    let x10 = lerp(corner(0, 1, 0), corner(1, 1, 0), u);
    let x01 = lerp(corner(0, 0, 1), corner(1, 0, 1), u);
    let x11 = lerp(corner(0, 1, 1), corner(1, 1, 1), u);
    let y0 = lerp(x00, x10, v);
    let y1 = lerp(x01, x11, v);
    // The 12-gradient set peaks at ±√2·(3/4)·… ≈ 1.03 in the worst cell; scale into [-1, 1].
    lerp(y0, y1, w) * 0.97
}

/// Fractal sum of `octaves` gradient-noise octaves starting at wavelength `scale` metres, each
/// further octave at half the wavelength and `gain` times the amplitude; normalised so the sum
/// stays in about `[-1, 1]`.
pub fn fbm(seed: u64, p: DVec3, scale: f64, octaves: u32, gain: f64) -> f64 {
    let mut sum = 0.0;
    let mut amp = 1.0;
    let mut norm = 0.0;
    let mut freq = 1.0 / scale.max(1e-6);
    for o in 0..octaves.max(1) {
        // A different seed per octave, and an offset so the lattices never line up.
        let q = p * freq + DVec3::splat(o as f64 * 17.37);
        sum += amp * gradient_noise(seed.wrapping_add(o as u64 * 0x51ED_270B), q);
        norm += amp;
        amp *= gain;
        freq *= 2.0;
    }
    sum / norm
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_is_bounded_zero_at_lattice_points_and_deterministic() {
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        let mut sum = 0.0;
        let n = 40;
        for i in 0..n {
            for j in 0..n {
                for k in 0..n {
                    let p = DVec3::new(
                        i as f64 * 0.37 + 0.11,
                        j as f64 * 0.29 - 3.3,
                        k as f64 * 0.41 + 100.0,
                    );
                    let v = gradient_noise(7, p);
                    assert_eq!(v, gradient_noise(7, p));
                    lo = lo.min(v);
                    hi = hi.max(v);
                    sum += v;
                }
            }
        }
        assert!(lo >= -1.0 && hi <= 1.0, "{lo} .. {hi}");
        assert!(hi > 0.4 && lo < -0.4, "{lo} .. {hi}: too flat");
        assert!(
            (sum / (n * n * n) as f64).abs() < 0.05,
            "mean {}",
            sum / (n * n * n) as f64
        );
        // Zero at every lattice point (the gradient dotted with a zero offset).
        assert_eq!(gradient_noise(7, DVec3::new(3.0, -2.0, 11.0)), 0.0);
        let f = fbm(3, DVec3::new(1.2, 3.4, 5.6), 6.0, 3, 0.5);
        assert!(f.abs() <= 1.0);
        assert_ne!(f, fbm(4, DVec3::new(1.2, 3.4, 5.6), 6.0, 3, 0.5));
    }

    /// Remembered cells or not, the noise is the same: spots all over the place, of several
    /// seeds at once, against gradients that are rolled for each.
    #[test]
    fn a_remembered_cell_has_its_own_gradients() {
        let mut key = 1;
        let mut next = || {
            key = mix64(key + 1);
            key
        };
        let mut again = 0;
        for _ in 0..200_000 {
            // (The first three are remembered in the same slot.)
            let seed = [7, 7 + (1 << 8), 7 + (1 << 20), 99][(next() % 4) as usize];
            let mut at = || (next() % 12) as i64 - 6;
            let (i, j, k) = (at(), at(), at());
            let all = gradients(seed, i, j, k);
            again += usize::from(gradients(seed, i, j, k) == all);
            for n in 0..8 {
                let (x, y, z) = (i + (n & 1), j + (n >> 1 & 1), k + (n >> 2));
                let h = seed
                    ^ (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                    ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
                    ^ (z as u64).wrapping_mul(0x1656_67B1_9E37_79F9);
                assert_eq!(all >> (4 * n) & 15, mix64(h) % 12);
            }
        }
        assert_eq!(again, 200_000);
    }
}
