//! What a way is made of: its moves seen from above and in height, before they are pieces.

use super::*;

/// Straight behind a door before the first bend, metres.
const AT_DOOR: f64 = 16.0;
pub(super) fn turned(a: f64) -> f64 {
    let a = a.rem_euclid(TAU);
    if a > TAU - 1e-7 {
        0.0
    } else {
        a
    }
}

/// A bend, a straight and a bend from one pose to another, seen from above: the angles and
/// the straight between the pieces.
pub(super) fn way(
    (p0, h0): ([f64; 2], f64),
    (a, sa): (&Shape, f64),
    (p1, h1): ([f64; 2], f64),
    (b, sb): (&Shape, f64),
    flat: f64,
) -> Option<(f64, f64, f64)> {
    let (ra, rb, la, lb) = (a.wide * flat, b.wide * flat, a.lead * flat, b.lead * flat);
    let (d0, d1) = (dir(h0), dir(h1));
    let c0 = [
        p0[0] + la * d0[0] - sa * ra * d0[1],
        p0[1] + la * d0[1] + sa * ra * d0[0],
    ];
    let c1 = [
        p1[0] - lb * d1[0] - sb * rb * d1[1],
        p1[1] - lb * d1[1] + sb * rb * d1[0],
    ];
    let d = [c1[0] - c0[0], c1[1] - c0[1]];
    let far = len2(d[0], d[1]);
    let q = sb * rb - sa * ra;
    if far <= q.abs() + la + lb {
        return None;
    }
    let run = (far * far - q * q).sqrt() - la - lb;
    if run < 0.0 {
        return None;
    }
    let th = atan2(d[1], d[0]) - asin(q / far);
    let (t0, t1) = (turned(sa * (th - h0)), turned(sb * (h1 - th)));
    (t0 >= a.least && t1 >= b.least && t0 < 5.2 && t1 < 5.2).then_some((t0, run / flat, t1))
}

/// Whether a plunge is among these: a cart comes out of it faster than usual.
pub(super) fn plunges(moves: &[Move]) -> bool {
    moves.iter().any(|m| matches!(m, Move::Fall(0 | 1)))
}

impl Work<'_> {
    /// The first and last moves of a line and the poses between them.
    pub(super) fn ends(
        &self,
        from: &Pose,
        to: &Pose,
        sides: (f64, f64),
    ) -> (Vec<Move>, Vec<Move>, Flat, Flat) {
        let f = &self.shapes.fork;
        let (mut p0, mut h0) = ([from.p.x, from.p.z], from.psi);
        let mut head = Vec::new();
        let mut on = EASE;
        if let End::On(..) = from.end {
            let (d, s) = (dir(h0), sides.0);
            let (x, y) = (f.on * self.flat, s * f.side * self.flat);
            p0 = [p0[0] + x * d[0] - y * d[1], p0[1] + x * d[1] + y * d[0]];
            h0 += s * f.angle;
            head.extend([Move::Fork(s), Move::Slope]);
        } else {
            head.extend([Move::Slope, Move::Run(AT_DOOR - EASE)]);
            on = AT_DOOR;
        }
        let d = dir(h0);
        p0 = [p0[0] + on * self.flat * d[0], p0[1] + on * self.flat * d[1]];
        let (mut p1, mut h1) = ([to.p.x, to.p.z], to.psi);
        let mut tail = Vec::new();
        let mut back = EASE;
        if let End::On(..) = to.end {
            let s = sides.1;
            h1 -= s * f.angle;
            let d = dir(h1);
            let (x, y) = (f.on * self.flat, s * f.side * self.flat);
            p1 = [p1[0] - x * d[0] + y * d[1], p1[1] - x * d[1] - y * d[0]];
            tail.extend([Move::Slope, Move::Fork(s)]);
        } else {
            tail.extend([Move::Run(AT_DOOR - EASE), Move::Slope]);
            back = AT_DOOR;
        }
        let d = dir(h1);
        p1 = [
            p1[0] - back * self.flat * d[0],
            p1[1] - back * self.flat * d[1],
        ];
        (head, tail, (p0, h0), (p1, h1))
    }

    pub(super) fn len_of(&self, moves: &[Move]) -> f64 {
        moves
            .iter()
            .map(|m| match m {
                Move::Run(l) => *l,
                Move::Turn(s, a) => s.len(*a),
                Move::Fork(_) => self.shapes.fork.len,
                Move::Slope => EASE,
                Move::Fall(i) => self.shapes.falls[*i].len,
            })
            .sum()
    }

    pub(super) fn winds_of(moves: &[Move], len: f64) -> f64 {
        let t: f64 = moves
            .iter()
            .map(|m| {
                if let Move::Turn(_, a) = m {
                    a.abs()
                } else {
                    0.0
                }
            })
            .sum();
        t.to_degrees() / len * 1000.0
    }

    /// The lengths a line may have for its fall: its slope a little gentler than usual to a
    /// good deal steeper, because bends cost speed.
    pub(super) fn lens(&self, fall: f64) -> (f64, f64) {
        (
            fall / sin((self.slope + 1.9).to_radians()),
            fall / sin((self.slope - 0.4).to_radians()),
        )
    }

    /// How far down the plunges among these moves come, and how long they are.
    pub(super) fn dropped(&self, moves: &[Move]) -> (f64, f64) {
        moves.iter().fold((0.0, 0.0), |a, m| match m {
            Move::Fall(i) => {
                let f = &self.shapes.falls[*i];
                (a.0 + f.end().1, a.1 + f.len)
            }
            _ => a,
        })
    }

    /// Where one is after some moves, seen from above.
    pub(super) fn after(&self, (mut p, mut h): Flat, moves: &[Move]) -> Flat {
        for m in moves {
            let (on, side, turn) = match m {
                Move::Run(l) => (l * self.flat, 0.0, 0.0),
                Move::Slope => (EASE * self.flat, 0.0, 0.0),
                Move::Fall(i) => (self.shapes.falls[*i].end().0, 0.0, 0.0),
                Move::Fork(s) => {
                    let f = &self.shapes.fork;
                    (f.on * self.flat, s * f.side * self.flat, s * f.angle)
                }
                Move::Turn(s, a) => {
                    let (w, l, t) = (s.wide * self.flat, s.lead * self.flat, a.abs());
                    (
                        l + w * sin(t) + l * cos(t),
                        a.signum() * (w * (1.0 - cos(t)) + l * sin(t)),
                        *a,
                    )
                }
            };
            let d = dir(h);
            p = [
                p[0] + on * d[0] - side * d[1],
                p[1] + on * d[1] + side * d[0],
            ];
            h += turn;
        }
        (p, h)
    }

    /// Where a spot `s` metres along these moves lies once they have been stretched.
    pub(super) fn moved(&self, s: f64, old: &[Move], new: &[Move]) -> f64 {
        let (mut a, mut b) = (0.0, 0.0);
        for (x, y) in old.iter().zip(new) {
            let len = self.len_of(std::slice::from_ref(x));
            if a + len > s + 1e-6 {
                break;
            }
            a += len;
            b += self.len_of(std::slice::from_ref(y));
        }
        b + s - a
    }

    /// The way from above and in height, every [`STEP`] metres.
    pub(super) fn trace(&self, r: &Rough) -> Vec<Spot> {
        let mut out = Vec::new();
        let (mut p, mut h) = ([r.from.p.x, r.from.p.z], r.from.psi);
        let (mut s, mut next) = (0.0, 0.0);
        let (drop, dropped) = self.dropped(&r.moves);
        let fall = (r.from.p.y - r.to.p.y - drop) / (r.len - dropped);
        // How far down the plunges behind have come beyond the line's own slope.
        let mut deeper = 0.0;
        // An arc or a straight of `len` metres of track, `plan` metres from above.
        let mut go =
            |k: f64, plan: f64, len: f64, p: &mut [f64; 2], h: &mut f64, f: Option<&Fall>| {
                let at = |t: f64| {
                    if k == 0.0 {
                        let d = dir(*h);
                        ([p[0] + t * d[0], p[1] + t * d[1]], *h)
                    } else {
                        let h1 = *h + k * t;
                        let (a, b) = (dir(*h), dir(h1));
                        ([p[0] + (b[1] - a[1]) / k, p[1] - (b[0] - a[0]) / k], h1)
                    }
                };
                if let Some(f) = f {
                    let d = dir(*h);
                    while next <= s + len {
                        let (on, down) = f.at(next - s);
                        out.push(Spot {
                            p: DVec3::new(
                                p[0] + on * d[0],
                                r.from.p.y - fall * s - deeper - down,
                                p[1] + on * d[1],
                            ),
                            s: next,
                        });
                        next += STEP;
                    }
                    deeper += f.end().1 - fall * len;
                }
                while next <= s + len {
                    let q = at((next - s) / len.max(1e-9) * plan).0;
                    out.push(Spot {
                        p: DVec3::new(q[0], r.from.p.y - fall * next - deeper, q[1]),
                        s: next,
                    });
                    next += STEP;
                }
                s += len;
                (*p, *h) = at(plan);
            };
        for m in &r.moves {
            match *m {
                Move::Run(l) => go(0.0, l * self.flat, l, &mut p, &mut h, None),
                Move::Slope => go(0.0, EASE * self.flat, EASE, &mut p, &mut h, None),
                Move::Fall(i) => {
                    let f = &self.shapes.falls[i];
                    go(0.0, f.end().0, f.len, &mut p, &mut h, Some(f));
                }
                Move::Fork(side) => {
                    let f = &self.shapes.fork;
                    let k = side * f.angle / (f.len * self.flat);
                    go(k, f.len * self.flat, f.len, &mut p, &mut h, None);
                }
                Move::Turn(sh, a) => {
                    let (r, l) = (sh.wide * self.flat, sh.lead * self.flat);
                    let whole = 2.0 * l + r * a.abs();
                    let part = sh.len(a) / whole;
                    go(0.0, l, l * part, &mut p, &mut h, None);
                    go(
                        a.signum() / r,
                        r * a.abs(),
                        r * a.abs() * part,
                        &mut p,
                        &mut h,
                        None,
                    );
                    go(0.0, l, l * part, &mut p, &mut h, None);
                }
            }
        }
        out
    }
}
