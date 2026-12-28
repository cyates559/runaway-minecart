//! The lines of a place, kept in a file (round `mine-roof`): they take 8 to 100 s to find, and
//! a tool that only digs the rock round them another way need not find them again. The file's
//! name goes by the code that lays them, so a change there finds them anew.

use std::fmt::Write as _;
use std::path::PathBuf;

use glam::DVec3;
use minecart_gen::mine::{Dug, End, Id, Line, Places, Settings};
use minecart_gen::track::{Piece, TurtleState};

const CODE: [&str; 17] = [
    include_str!("../../src/mine/lines.rs"),
    include_str!("../../src/mine/lines/apart.rs"),
    include_str!("../../src/mine/lines/clear.rs"),
    include_str!("../../src/mine/lines/find.rs"),
    include_str!("../../src/mine/lines/hops.rs"),
    include_str!("../../src/mine/lines/lay.rs"),
    include_str!("../../src/mine/lines/links.rs"),
    include_str!("../../src/mine/lines/moves.rs"),
    include_str!("../../src/mine/lines/road.rs"),
    include_str!("../../src/mine/places.rs"),
    include_str!("../../src/mine/shapes.rs"),
    include_str!("../../src/mine/highlights.rs"),
    include_str!("../../src/mine/small.rs"),
    include_str!("../../src/mine/vary.rs"),
    include_str!("../../src/track/piece.rs"),
    include_str!("../../src/track/turtle.rs"),
    include_str!("../../src/maths.rs"),
];

type Words<'a> = std::str::SplitWhitespace<'a>;

/// Numbers to words and back, to the last bit.
trait Kept: Sized {
    fn put(&self, to: &mut String);
    fn get(from: &mut Words) -> Self;
}
impl Kept for f64 {
    fn put(&self, to: &mut String) {
        write!(to, " {:x}", self.to_bits()).unwrap();
    }
    fn get(from: &mut Words) -> Self {
        f64::from_bits(u64::from_str_radix(from.next().unwrap(), 16).unwrap())
    }
}
impl Kept for (f64, f64) {
    fn put(&self, to: &mut String) {
        self.0.put(to);
        self.1.put(to);
    }
    fn get(from: &mut Words) -> Self {
        (f64::get(from), f64::get(from))
    }
}

macro_rules! pieces {
    ($($name:ident { $($f:ident),* }),* $(,)?) => {
        fn put_piece(p: &Piece, to: &mut String) {
            match p {
                $(Piece::$name { $($f),* } => {
                    write!(to, " {}", stringify!($name)).unwrap();
                    $($f.put(to);)*
                })*
            }
        }
        fn get_piece(from: &mut Words) -> Piece {
            match from.next().unwrap() {
                $(stringify!($name) => Piece::$name { $($f: Kept::get(from)),* },)*
                other => panic!("no piece {other}"),
            }
        }
    };
}
pieces!(
    Straight { len },
    Arc {
        radius,
        angle,
        bank_in
    },
    Drop {
        drop_angle,
        ramp_len,
        hold_len
    },
    SBend {
        radius,
        angle,
        straight_len
    },
    BankedSweeper {
        radius,
        angle,
        bank,
        bank_ease
    },
    AdverseBank {
        radius,
        angle,
        bank_out
    },
    Helix {
        radius,
        angle,
        pitch_delta,
        bank,
        ramp_len
    },
    Crest {
        angle,
        up_len,
        over_len,
        runout_len
    },
    Grade { len, pitch_delta },
    Fork {
        side,
        radius,
        angle
    },
    Bend {
        radius,
        angle,
        bank,
        pull,
        ease,
        lead_len,
        lead_radius
    },
    Sweep {
        radii,
        angle,
        banks,
        side,
        ease,
        dip,
        ramp
    },
    Jump {
        lip_angle,
        lip_len,
        gap_len,
        runout_len
    },
    Shift { len, across },
    Plane { len, from, to },
    Roll {
        len,
        slope,
        bank,
        bend
    },
    Plunge {
        from,
        steep,
        to,
        speed,
        lip_len,
        hold_len,
        foot_len
    },
);

fn put_end(e: End, to: &mut String) {
    match e {
        End::Door(d) => write!(to, " D {d}").unwrap(),
        End::On(m, s) => {
            write!(to, " O {m}").unwrap();
            s.put(to);
        }
        End::Lane(s) => {
            to.push_str(" L");
            s.put(to);
        }
        End::Nowhere => to.push_str(" N"),
    }
}
fn get_end(from: &mut Words) -> End {
    let n = |from: &mut Words| from.next().unwrap().parse().unwrap();
    match from.next().unwrap() {
        "D" => End::Door(n(from)),
        "O" => End::On(n(from), f64::get(from)),
        "N" => End::Nowhere,
        _ => End::Lane(f64::get(from)),
    }
}

/// A place with what the rock asks of its lines, from its file or laid now: its shape, and of
/// each line its ends and its pieces. The rest is empty.
pub fn dig(places: &Places, id: Id) -> Dug {
    let mix = |h: u64, b: u8| (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
    let code = CODE
        .iter()
        .flat_map(|c| c.bytes())
        // (Lines laid by another weight are others.)
        .chain(
            std::env::var("MINECART_LINES")
                .unwrap_or_default()
                .into_bytes(),
        )
        .fold(0xcbf2_9ce4_8422_2325, mix);
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/lines");
    let name = format!("{}-{}-{}-{}-{code:x}.txt", places.seed, id.0, id.1, id.2);
    let file = dir.join(name);
    let text = std::fs::read_to_string(&file).unwrap_or_else(|_| {
        let dug = places.dig(id, &Settings::default());
        let mut t = String::new();
        dug.ring.put(&mut t);
        write!(t, " {}", dug.lines.len()).unwrap();
        for l in &dug.lines {
            put_end(l.from, &mut t);
            put_end(l.to, &mut t);
            let a = &l.start;
            for v in [
                a.pos.x, a.pos.y, a.pos.z, a.yaw, a.pitch, a.bank, a.s, l.len,
            ] {
                v.put(&mut t);
            }
            write!(t, " {}", l.pieces.len()).unwrap();
            l.pieces.iter().for_each(|p| put_piece(p, &mut t));
        }
        std::fs::create_dir_all(&dir).expect("target/lines");
        // (Written whole, then named: another run may be reading.)
        let part = file.with_extension(format!("{}", std::process::id()));
        std::fs::write(&part, &t).expect("the lines' file");
        std::fs::rename(&part, &file).expect("the lines' file");
        t
    });
    let from = &mut text.split_whitespace();
    let count = |from: &mut Words| -> usize { from.next().unwrap().parse().unwrap() };
    let ring = f64::get(from);
    let lines = (0..count(from))
        .map(|_| {
            let (a, b) = (get_end(from), get_end(from));
            let v: Vec<f64> = (0..8).map(|_| f64::get(from)).collect();
            Line {
                from: a,
                to: b,
                start: TurtleState {
                    pos: DVec3::new(v[0], v[1], v[2]),
                    yaw: v[3],
                    pitch: v[4],
                    bank: v[5],
                    s: v[6],
                },
                pieces: (0..count(from)).map(|_| get_piece(from)).collect(),
                len: v[7],
                way: Vec::new(),
                slope: 0.0,
                winds: 0.0,
                speed: (0.0, 0.0),
                ends: (0.0, 0.0),
                highlight: None,
                small: Vec::new(),
                change: false,
            }
        })
        .collect();
    let kind = places.kind(id);
    Dug {
        id,
        kind,
        heart: places.heart(&places.cell(id), kind),
        highlight: None,
        ring,
        doors: Vec::new(),
        lines,
        lanes: Vec::new(),
        stops: Vec::new(),
        dead: Vec::new(),
        in_way: Vec::new(),
        unserved: Vec::new(),
        crew: 0,
        rounds: 0,
    }
}
