//! What a way is made of: its moves seen from above and in height, before they are pieces.

use super::*;

/// Straight behind a door before the first bend, metres.
pub(super) const AT_DOOR: f64 = 16.0;
pub(super) fn turned(a: f64) -> f64 {
    let a = a.rem_euclid(TAU);
    if a > TAU - 1e-7 {
        0.0
    } else {
        a
    }
}

/// One end of a way between stops: its first two or last two moves, where one is when those are
/// done (or before them), and which way that points.
#[derive(Clone, Copy, Debug)]
pub(super) struct Gate {
    pub moves: [Move; 2],
    pub at: Flat,
    pub dir: [f64; 2],
    pub len: f64,
}

/// The ways from one pose to another by a bend, a straight and a bend, seen from above.
pub(super) struct Way {
    /// The middles of the first bend's circle to the right and to the left, and of the last's.
    from: [[f64; 2]; 2],
    to: [[f64; 2]; 2],
    /// The headings; the plain arcs' radii; the straights that belong to the bends; the smallest
    /// angles.
    h: [f64; 2],
    r: [f64; 2],
    leads: (f64, f64),
    least: [f64; 2],
    flat: f64,
}

impl Way {
    pub(super) fn new(
        ((p0, h0), d0): (Flat, [f64; 2]),
        a: &Shape,
        ((p1, h1), d1): (Flat, [f64; 2]),
        b: &Shape,
        flat: f64,
    ) -> Way {
        let (ra, rb, la, lb) = (a.wide * flat, b.wide * flat, a.lead * flat, b.lead * flat);
        Way {
            from: [-1.0, 1.0].map(|sa| {
                [
                    p0[0] + la * d0[0] - sa * ra * d0[1],
                    p0[1] + la * d0[1] + sa * ra * d0[0],
                ]
            }),
            to: [-1.0, 1.0].map(|sb| {
                [
                    p1[0] - lb * d1[0] - sb * rb * d1[1],
                    p1[1] - lb * d1[1] + sb * rb * d1[0],
                ]
            }),
            h: [h0, h1],
            r: [ra, rb],
            leads: (la, lb),
            least: [a.least, b.least],
            flat,
        }
    }

    /// No straight between the bends is shorter than this.
    pub(super) fn least(&self) -> f64 {
        let (la, lb) = self.leads;
        SIDES
            .into_iter()
            .map(|(sa, sb)| {
                let c0 = self.from[usize::from(sa > 0.0)];
                let c1 = self.to[usize::from(sb > 0.0)];
                let d = [c1[0] - c0[0], c1[1] - c0[1]];
                let q = sb * self.r[1] - sa * self.r[0];
                let run = (d[0] * d[0] + d[1] * d[1] - q * q).max(0.0).sqrt() - la - lb;
                run / self.flat
            })
            .fold(f64::INFINITY, f64::min)
            - 1e-6
    }

    /// The angles and the straight between the pieces, bending these ways (+1 the way headings
    /// grow), if there is such a way with no longer a straight than `most`.
    pub(super) fn by(&self, sa: f64, sb: f64, most: f64) -> Option<(f64, f64, f64)> {
        let (la, lb) = self.leads;
        let c0 = self.from[usize::from(sa > 0.0)];
        let c1 = self.to[usize::from(sb > 0.0)];
        let d = [c1[0] - c0[0], c1[1] - c0[1]];
        let far = len2(d[0], d[1]);
        let q = sb * self.r[1] - sa * self.r[0];
        if far <= q.abs() + la + lb {
            return None;
        }
        let run = (far * far - q * q).sqrt() - la - lb;
        if run < 0.0 || run / self.flat > most {
            return None;
        }
        let th = atan2(d[1], d[0]) - asin(q / far);
        let (t0, t1) = (turned(sa * (th - self.h[0])), turned(sb * (self.h[1] - th)));
        (t0 >= self.least[0] && t1 >= self.least[1] && t0 < 5.2 && t1 < 5.2).then_some((
            t0,
            run / self.flat,
            t1,
        ))
    }
}

/// What a stretch of a way does beside its arc.
#[derive(Clone, Copy)]
enum Own<'a> {
    /// It falls with the line.
    Line,
    Fall(&'a Fall),
    /// A bend that may fall steeper or flatter, how far it turns, and the metres of it behind.
    Bend(Shape, f64, f64),
    /// The bend is over: so much deeper than the line would be.
    Done(f64),
    Figure(&'a Figure, f64),
}

/// Which ways the two bends of a way may go.
pub(super) const SIDES: [(f64, f64); 4] = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)];

/// Whether a plunge is among these: a cart comes out of it faster than usual.
pub(super) fn plunges(moves: &[Move]) -> bool {
    moves.iter().any(|m| matches!(m, Move::Fall(0 | 1)))
}

impl Work<'_> {
    /// The first moves of a line that leaves here, and where they end; of a switch, by its right
    /// and by its left.
    pub(super) fn leaving(&self, from: &Pose) -> [Gate; 2] {
        [-1.0, 1.0].map(|s| {
            let f = &self.shapes.fork;
            let (mut p, mut h) = ([from.p.x, from.p.z], from.psi);
            let (moves, on);
            if let End::On(..) = from.end {
                let d = dir(h);
                let (x, y) = (f.on * self.flat, s * f.side * self.flat);
                p = [p[0] + x * d[0] - y * d[1], p[1] + x * d[1] + y * d[0]];
                h += s * f.angle;
                (moves, on) = ([Move::Fork(s), Move::Slope], EASE);
            } else {
                (moves, on) = ([Move::Slope, Move::Run(self.at_door - EASE)], self.at_door);
            }
            let d = dir(h);
            let p = [p[0] + on * self.flat * d[0], p[1] + on * self.flat * d[1]];
            self.gate(moves, (p, h), d)
        })
    }
    /// The last moves of a line that ends here, and where they begin, likewise.
    pub(super) fn coming(&self, to: &Pose) -> [Gate; 2] {
        [-1.0, 1.0].map(|s| {
            let f = &self.shapes.fork;
            let (mut p, mut h) = ([to.p.x, to.p.z], to.psi);
            let (moves, back);
            if let End::On(..) = to.end {
                h -= s * f.angle;
                let d = dir(h);
                let (x, y) = (f.on * self.flat, s * f.side * self.flat);
                p = [p[0] - x * d[0] + y * d[1], p[1] - x * d[1] - y * d[0]];
                (moves, back) = ([Move::Slope, Move::Fork(s)], EASE);
            } else {
                (moves, back) = ([Move::Run(self.at_door - EASE), Move::Slope], self.at_door);
            }
            let d = dir(h);
            let p = [
                p[0] - back * self.flat * d[0],
                p[1] - back * self.flat * d[1],
            ];
            self.gate(moves, (p, h), d)
        })
    }
    fn gate(&self, moves: [Move; 2], at: Flat, dir: [f64; 2]) -> Gate {
        let len = self.len_of(&moves);
        Gate {
            moves,
            at,
            dir,
            len,
        }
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
                Move::Figure(i, _) => self.figures[*i].len,
            })
            .sum()
    }

    pub(super) fn winds_of(&self, moves: &[Move], len: f64) -> f64 {
        let t: f64 = moves
            .iter()
            .map(|m| match m {
                Move::Turn(_, a) => a.abs(),
                Move::Figure(i, _) => self.figures[*i].turns,
                _ => 0.0,
            })
            .sum();
        t.to_degrees() / len * 1000.0
    }

    /// The lengths a line may have for its fall: its slope a little gentler than usual to a
    /// good deal steeper, because bends cost speed.
    pub(super) fn lens(&self, fall: f64) -> (f64, f64) {
        (fall / self.steep.0, fall / self.steep.1)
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

    /// How far deeper the bends and figures among these moves come that fall steeper than the
    /// line (less than nothing: flatter).
    pub(super) fn deeper(&self, moves: &[Move]) -> f64 {
        moves
            .iter()
            .map(|m| match m {
                Move::Turn(s, a) => s.deeper(*a, f64::INFINITY),
                Move::Figure(i, _) => self.figures[*i].end.0[2],
                _ => 0.0,
            })
            .sum()
    }

    /// The slope a way has between its falls, its dips and its figures: its sine.
    pub(super) fn rest(&self, r: &Rough) -> f64 {
        let (drop, dropped) = self.dropped(&r.moves);
        (r.from.p.y - r.to.p.y - drop - self.deeper(&r.moves)) / (r.len - dropped)
    }

    /// Where one is after some moves, seen from above.
    pub(super) fn after(&self, (mut p, mut h): Flat, moves: &[Move]) -> Flat {
        for m in moves {
            let (on, side, turn) = match m {
                Move::Run(l) => (l * self.flat, 0.0, 0.0),
                Move::Slope => (EASE * self.flat, 0.0, 0.0),
                Move::Fall(i) => (self.shapes.falls[*i].end().0, 0.0, 0.0),
                Move::Figure(i, hand) => {
                    let ([on, right, _], turn) = self.figures[*i].end;
                    (on, hand * right, hand * turn)
                }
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

    /// The way from above and in height, every [`STEP`] metres, put into `out`: for as long as
    /// what there is of it is `fine` (asked after every move). Whether all of it was.
    pub(super) fn trace(
        &self,
        r: &Rough,
        out: &mut Vec<Spot>,
        mut fine: impl FnMut(&[Spot]) -> bool,
    ) -> bool {
        out.clear();
        let (mut p, mut h) = ([r.from.p.x, r.from.p.z], r.from.psi);
        // Which way `h` points: worked out again only where it turns.
        let mut d = dir(h);
        let (mut s, mut next) = (0.0, 0.0);
        let fall = self.rest(r);
        // How far down the plunges behind have come beyond the line's own slope.
        let mut deeper = 0.0;
        // An arc or a straight of `len` metres of track, `plan` metres from above.
        let mut go = |k: f64, plan: f64, len: f64, own: Own, out: &mut Vec<Spot>| {
            let at = |t: f64| {
                if k == 0.0 {
                    ([p[0] + t * d[0], p[1] + t * d[1]], h, d)
                } else {
                    let h1 = h + k * t;
                    let (a, b) = (d, dir(h1));
                    ([p[0] + (b[1] - a[1]) / k, p[1] - (b[0] - a[0]) / k], h1, b)
                }
            };
            if let Own::Figure(f, hand) = own {
                let ([on, right, down], turn) = f.end;
                let put = |on: f64, right: f64| {
                    let side = hand * right;
                    [
                        p[0] + on * d[0] - side * d[1],
                        p[1] + on * d[1] + side * d[0],
                    ]
                };
                while next <= s + len {
                    let [on, right, down] = f.at(next - s);
                    let q = put(on, right);
                    out.push(Spot {
                        p: DVec3::new(q[0], r.from.p.y - fall * next - deeper - down, q[1]),
                        s: next,
                    });
                    next += STEP;
                }
                p = put(on, right);
                h += hand * turn;
                d = dir(h);
                s += len;
                deeper += down;
                return;
            }
            if let Own::Done(down) = own {
                deeper += down;
                return;
            }
            if let Own::Fall(f) = own {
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
                let more = match own {
                    Own::Bend(sh, a, behind) => sh.deeper(a, behind + next - s),
                    _ => 0.0,
                };
                out.push(Spot {
                    p: DVec3::new(q[0], r.from.p.y - fall * next - deeper - more, q[1]),
                    s: next,
                });
                next += STEP;
            }
            s += len;
            (p, h, d) = at(plan);
        };
        for m in &r.moves {
            match *m {
                Move::Run(l) => go(0.0, l * self.flat, l, Own::Line, out),
                Move::Slope => go(0.0, EASE * self.flat, EASE, Own::Line, out),
                Move::Fall(i) => {
                    let f = &self.shapes.falls[i];
                    go(0.0, f.end().0, f.len, Own::Fall(f), out);
                }
                Move::Figure(i, hand) => {
                    let f = &self.figures[i];
                    go(0.0, 0.0, f.len, Own::Figure(f, hand), out);
                }
                Move::Fork(side) => {
                    let f = &self.shapes.fork;
                    let k = side * f.angle / (f.len * self.flat);
                    go(k, f.len * self.flat, f.len, Own::Line, out);
                }
                Move::Turn(sh, a) => {
                    let (r, l) = (sh.wide * self.flat, sh.lead * self.flat);
                    let whole = 2.0 * l + r * a.abs();
                    let part = sh.len(a) / whole;
                    let arc = r * a.abs();
                    let own = |on: f64| Own::Bend(sh, a, on * part);
                    go(0.0, l, l * part, own(0.0), out);
                    go(a.signum() / r, arc, arc * part, own(l), out);
                    go(0.0, l, l * part, own(l + arc), out);
                    // (What a bend that falls otherwise came deeper by stays.)
                    go(0.0, 0.0, 0.0, Own::Done(sh.deeper(a, f64::INFINITY)), out);
                }
            }
            if !fine(out) {
                return false;
            }
        }
        true
    }
}
