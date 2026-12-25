//! Hash-based RNG (SPEC §12): every draw is a mix of `(seed, stable_id, purpose)` with SplitMix
//! style finalisers, so generation order never matters and no stream is shared between
//! purposes. A [`Rng`] is a short counter-based stream keyed by one such triple, for the handful
//! of draws one decision needs (a candidate piece's kind and parameters, for example).

// The new mine's rock asks it: the same on every machine (clippy.toml).
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

/// SplitMix64 finaliser: a bijective 64-bit mix.
pub const fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// FNV-1a over a string, for naming purposes in code (`const`, so purposes are constants).
pub const fn fnv1a(s: &str) -> u64 {
    let bytes = s.as_bytes();
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    let mut i = 0;
    while i < bytes.len() {
        h ^= bytes[i] as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
        i += 1;
    }
    h
}

const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;

/// `hash(seed, id, purpose)`: the one function every generation decision is keyed by.
pub const fn hash3(seed: u64, id: u64, purpose: u64) -> u64 {
    let a = mix64(seed ^ GOLDEN);
    let b = mix64(id ^ a.rotate_left(17));
    mix64(purpose ^ b.rotate_left(29) ^ a)
}

/// `hash(parent, child_index)`: stable segment / node ids (SPEC §5.4 "Stable IDs").
pub const fn child_id(parent: u64, index: u64) -> u64 {
    hash3(parent, index, fnv1a("child"))
}

/// A small counter-based stream seeded from one `(seed, id, purpose)` key.
#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64, id: u64, purpose: u64) -> Self {
        Self::from_key(hash3(seed, id, purpose))
    }

    pub fn from_key(key: u64) -> Self {
        Self { state: key }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(GOLDEN);
        mix64(self.state)
    }

    /// Uniform in `[0, 1)` with 53 random bits.
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }

    /// Uniform in `[lo, hi)`.
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }

    /// Uniform integer in `[0, n)`.
    pub fn below(&mut self, n: u64) -> u64 {
        if n == 0 {
            return 0;
        }
        // Rejection-free scaled multiply; the bias is negligible for the small n used here.
        ((self.next_u64() as u128 * n as u128) >> 64) as u64
    }

    pub fn chance(&mut self, p: f64) -> bool {
        self.unit() < p
    }

    /// `+1.0` or `-1.0`.
    pub fn sign(&mut self) -> f64 {
        if self.next_u64() & 1 == 0 {
            1.0
        } else {
            -1.0
        }
    }

    /// Index drawn with the given (non-negative) weights. Returns 0 if all weights are zero.
    pub fn pick_weighted(&mut self, weights: &[f64]) -> usize {
        let total: f64 = weights.iter().filter(|w| **w > 0.0).sum();
        if total <= 0.0 {
            return 0;
        }
        let mut x = self.unit() * total;
        for (i, w) in weights.iter().enumerate() {
            if *w <= 0.0 {
                continue;
            }
            if x < *w {
                return i;
            }
            x -= w;
        }
        weights.len() - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_are_deterministic_and_distinct() {
        assert_eq!(hash3(1, 2, 3), hash3(1, 2, 3));
        assert_ne!(hash3(1, 2, 3), hash3(1, 3, 2));
        assert_ne!(hash3(1, 2, 3), hash3(2, 1, 3));
        assert_ne!(child_id(5, 0), child_id(5, 1));
        assert_ne!(fnv1a("a"), fnv1a("b"));
    }

    #[test]
    fn streams_do_not_depend_on_other_streams() {
        let mut a = Rng::new(7, 1, fnv1a("p"));
        let first = a.unit();
        let mut b = Rng::new(7, 2, fnv1a("p"));
        b.unit();
        b.unit();
        let mut a2 = Rng::new(7, 1, fnv1a("p"));
        assert_eq!(first, a2.unit());
    }

    #[test]
    fn unit_is_roughly_uniform() {
        let mut r = Rng::new(42, 0, 0);
        let n = 20_000;
        let mut buckets = [0u32; 10];
        let mut sum = 0.0;
        for _ in 0..n {
            let x = r.unit();
            assert!((0.0..1.0).contains(&x));
            buckets[(x * 10.0) as usize] += 1;
            sum += x;
        }
        assert!((sum / n as f64 - 0.5).abs() < 0.01);
        for b in buckets {
            assert!((b as f64 - n as f64 / 10.0).abs() < n as f64 * 0.01);
        }
        // Weighted picks respect the weights.
        let mut counts = [0u32; 3];
        for _ in 0..n {
            counts[r.pick_weighted(&[1.0, 0.0, 3.0])] += 1;
        }
        assert_eq!(counts[1], 0);
        assert!((counts[2] as f64 / counts[0] as f64 - 3.0).abs() < 0.3);
    }
}
