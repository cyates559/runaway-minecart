//! Hash-based gradient noise and fbm (SPEC §6.1 `wall_noise`), f64, deterministic from a seed
//! and the lattice point alone (no tables, no shared state), so a density sample depends only on
//! its world position.

// The new mine's rock asks it: the same on every machine (clippy.toml).
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

use glam::DVec3;

use crate::rng::mix64;

/// A unit-ish gradient for lattice point `(i, j, k)`: one of 12 edge directions of a cube, picked
/// by a hash (the classic Perlin set, which avoids the axis-aligned bias of random gradients).
#[inline]
fn gradient(seed: u64, i: i64, j: i64, k: i64) -> DVec3 {
    const G: [DVec3; 12] = [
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
    let h = mix64(
        seed ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (j as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
            ^ (k as u64).wrapping_mul(0x1656_67B1_9E37_79F9),
    );
    G[(h % 12) as usize]
}

/// Quintic fade, so the gradient of the noise is continuous across lattice cells.
#[inline]
fn fade(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// Gradient (Perlin) noise at `p`, in about `[-1, 1]`, lattice spacing 1.
pub fn gradient_noise(seed: u64, p: DVec3) -> f64 {
    let f = p.floor();
    let (i, j, k) = (f.x as i64, f.y as i64, f.z as i64);
    let d = p - f;
    let (u, v, w) = (fade(d.x), fade(d.y), fade(d.z));
    let corner = |di: i64, dj: i64, dk: i64| -> f64 {
        let g = gradient(seed, i + di, j + dj, k + dk);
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
}
