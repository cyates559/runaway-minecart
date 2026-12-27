//! What the corners of the drawn grid of a rock are, once it is dug: most lumps are all rock or
//! all air, and only of the others is every corner kept. A place's grid is some 30 MB written out.

use std::sync::atomic::{AtomicU8, Ordering};

use super::{corners_of, dig, ALONG};

const EACH: usize = ALONG * ALONG * ALONG;
/// From here on a lump's number is not where its corners are, but what they all are.
const ALL: u32 = u32::MAX - u8::MAX as u32;

/// A row of corners, as [`super::Rock::known`] has them.
#[derive(Default)]
pub(super) struct Kept {
    lumps: Vec<u32>,
    corners: Vec<AtomicU8>,
}

/// One corner: what it is, and where that can be written down if it is not settled yet.
pub(super) struct Corner<'a>(u8, Option<&'a AtomicU8>);

impl Corner<'_> {
    pub fn is(&self) -> u8 {
        self.0
    }
    pub fn learn(&self, v: u8) {
        if let Some(at) = self.1 {
            at.store(v, Ordering::Relaxed);
        }
    }
}

impl<'a> From<&'a AtomicU8> for Corner<'a> {
    fn from(at: &'a AtomicU8) -> Self {
        Self(at.load(Ordering::Relaxed), Some(at))
    }
}

impl Kept {
    /// `known`: every corner of a grid of `m`. Only what is settled for good (1, 2) is kept
    /// lump by lump.
    pub fn of(m: [usize; 3], known: &[AtomicU8]) -> Self {
        let mut out = Self::default();
        for l in 0..dig::NX * dig::NY * dig::NX {
            let of = |i: usize| known[i].load(Ordering::Relaxed);
            let first = corners_of(m, l).next().map_or(0, of);
            if (first == 1 || first == 2) && corners_of(m, l).all(|i| of(i) == first) {
                out.lumps.push(ALL + u32::from(first));
            } else {
                out.lumps.push((out.corners.len() / EACH) as u32);
                let all = corners_of(m, l).map(|i| AtomicU8::new(of(i)));
                out.corners.extend(all);
            }
        }
        out.corners.shrink_to_fit();
        out
    }

    pub fn is_empty(&self) -> bool {
        self.lumps.is_empty()
    }

    /// The corner so many along each side of the grid.
    pub fn at(&self, [x, y, z]: [usize; 3]) -> Corner<'_> {
        let l = self.lumps[dig::id(x / ALONG, y / ALONG, z / ALONG)];
        if l >= ALL {
            return Corner((l - ALL) as u8, None);
        }
        // (As `corners_of` counts them.)
        let k = (y % ALONG * ALONG + z % ALONG) * ALONG + x % ALONG;
        (&self.corners[l as usize * EACH + k]).into()
    }

    pub fn weighs(&self) -> usize {
        4 * self.lumps.capacity() + self.corners.capacity()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_corner_comes_out_as_it_went_in() {
        let m = [dig::NX * ALONG, dig::NY * ALONG, dig::NX * ALONG];
        let lump = |x: usize, y: usize, z: usize| dig::id(x / ALONG, y / ALONG, z / ALONG);
        let what = |x: usize, y: usize, z: usize| match lump(x, y, z) % 5 {
            0 | 1 => 1,
            2 => 2,
            // (All alike, but not settled.)
            3 => 4,
            _ => [0, 1, 2, 4][(x * 7 + y * 3 + z) % 4],
        };
        let all = || {
            let of = |i: usize| (i % m[0], i / (m[0] * m[2]), i / m[0] % m[2]);
            (0..m[0] * m[1] * m[2]).map(of)
        };
        let known: Vec<AtomicU8> = all().map(|(x, y, z)| what(x, y, z).into()).collect();
        let kept = Kept::of(m, &known);
        assert!(kept.weighs() < known.len() / 2);
        for (x, y, z) in all() {
            assert_eq!(kept.at([x, y, z]).is(), what(x, y, z));
        }
        // What is found out later is remembered, there and nowhere else.
        let open = all().find(|&(x, y, z)| what(x, y, z) == 0).unwrap();
        kept.at([open.0, open.1, open.2]).learn(2);
        assert_eq!(kept.at([open.0, open.1, open.2]).is(), 2);
        let other = all().filter(|&(x, y, z)| (x, y, z) != open);
        assert!(other
            .take(1 << 20)
            .all(|(x, y, z)| kept.at([x, y, z]).is() == what(x, y, z)));
    }
}
