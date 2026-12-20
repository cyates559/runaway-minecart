//! Where the mine opens up (R10, SPEC §18 R10 "a planner space mode until biomes arrive in
//! R11"): along the ridden arc length `s` the layout places **caverns** (a hall the track
//! crosses on a trestle), **sky cuts** (a canyon with the ceiling gone) and **timbered
//! stretches** (tunnel lined with timber frames). It is a pure function of the run seed and
//! `s`, so the planner (no switch node or side obstacle in an open span), the carve (the
//! section widens into the hall or the canyon) and the app (trestles, frames, the sky light)
//! all read the same layout without passing anything around.
//!
//! Decisions (user, 2026-12-16, grilled): a cavern every 500–900 m of track, 80–160 m long,
//! 20–40 m across, the track 5–15 m above its floor; a canyon cut every 1.2–2 km, 100–200 m
//! long; timbered stretches 150–400 m long over about a third of the tunnel; no switch node
//! inside a cavern span (so every stub ends in rock); gaps may sit on a bridge, side
//! obstacles may not.

use crate::rng::{fnv1a, hash3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpaceKind {
    Tunnel,
    Cavern,
    Sky,
}

impl SpaceKind {
    pub fn name(self) -> &'static str {
        match self {
            SpaceKind::Tunnel => "tunnel",
            SpaceKind::Cavern => "cavern",
            SpaceKind::Sky => "sky",
        }
    }
}

/// One open span (a cavern or a sky cut) along the ridden arc length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub kind: SpaceKind,
    pub s0: f64,
    pub s1: f64,
    /// The span's index in its own sequence (caverns count separately from sky cuts); the
    /// hash key of its shape.
    pub index: u64,
}

impl Span {
    pub fn contains(&self, s: f64) -> bool {
        s >= self.s0 && s <= self.s1
    }

    pub fn len(&self) -> f64 {
        self.s1 - self.s0
    }

    pub fn is_empty(&self) -> bool {
        self.s1 <= self.s0
    }
}

/// A timbered stretch of tunnel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stretch {
    pub s0: f64,
    pub s1: f64,
    pub index: u64,
}

impl Stretch {
    pub fn contains_s(&self, s: f64) -> bool {
        s >= self.s0 && s < self.s1
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceParams {
    /// Off: plain tunnel everywhere (the R8/R9 mine).
    pub enabled: bool,
    /// Caverns and sky cuts along the arc length (off once the world's halls take over, R10.5;
    /// the timbered stretches stay).
    pub open: bool,
    /// No cavern starts before this arc length (the opening stays a tunnel).
    pub first_cavern_s: f64,
    /// Tunnel between the previous open span's end and the next cavern, metres.
    pub cavern_gap: (f64, f64),
    pub cavern_len: (f64, f64),
    /// Half-width of the hall at the rails, metres.
    pub cavern_half_width: (f64, f64),
    /// The rails' height above the cavern floor, metres.
    pub cavern_depth: (f64, f64),
    /// The hall's crown above the rails, metres.
    pub cavern_height: (f64, f64),
    /// No sky cut before this arc length.
    pub first_sky_s: f64,
    /// Tunnel (and caverns) between one sky cut's end and the next, metres.
    pub sky_gap: (f64, f64),
    pub sky_len: (f64, f64),
    /// Half-width of the canyon at the rails, metres, and how much it widens per metre of
    /// height (the walls flare out).
    pub sky_half_width: f64,
    pub sky_flare: f64,
    /// The canyon walls are carved (and meshed) up to this height over the rails; above it
    /// is open sky.
    pub sky_wall_height: f64,
    /// Length of the mouth at each end of an open span over which the section blends.
    pub mouth: f64,
    /// Timbered stretches: length range and the fraction of tunnel that is timbered.
    pub timber_len: (f64, f64),
    pub timber_fraction: f64,
    /// A timbered stretch is carved to this radius (user, 2026-12-17: "make the mine bigger
    /// for ... supported sections ... this way the supported sections go above the camera"),
    /// swelling from the tunnel radius over `timber_ramp` metres before and after it.
    pub timber_radius: f64,
    pub timber_ramp: f64,
    /// No switch node from this far before an open span to its end: the longest stub
    /// (`stub_len` 120 m) plus the mouth must still end in rock.
    pub switch_lead: f64,
    /// The test yard (`crate::yard`, W1b): its fixed hollows and its one timbered stretch in
    /// place of the seed's caverns, sky cuts and timber draw. Off in every seed's mine.
    pub yard: bool,
}

impl Default for SpaceParams {
    fn default() -> Self {
        Self {
            enabled: true,
            open: true,
            first_cavern_s: 600.0,
            cavern_gap: (500.0, 900.0),
            cavern_len: (80.0, 160.0),
            cavern_half_width: (10.0, 20.0),
            cavern_depth: (5.0, 15.0),
            cavern_height: (8.0, 18.0),
            first_sky_s: 1500.0,
            sky_gap: (1200.0, 2000.0),
            sky_len: (100.0, 200.0),
            sky_half_width: 6.0,
            sky_flare: 0.4,
            sky_wall_height: 45.0,
            mouth: 15.0,
            timber_len: (150.0, 400.0),
            timber_fraction: 0.33,
            timber_radius: 3.75,
            timber_ramp: 10.0,
            switch_lead: 140.0,
            yard: false,
        }
    }
}

impl SpaceParams {
    /// A hash of every value (the terrain rebuilds when one changes).
    pub fn hash(&self) -> u64 {
        let mut h = 0x5BAC_u64;
        let mut mix = |x: f64| {
            h = crate::rng::mix64(h ^ (x * 1e4).round() as i64 as u64);
        };
        mix(self.enabled as u8 as f64);
        for (a, b) in [
            self.cavern_gap,
            self.cavern_len,
            self.cavern_half_width,
            self.cavern_depth,
            self.cavern_height,
            self.sky_gap,
            self.sky_len,
            self.timber_len,
        ] {
            mix(a);
            mix(b);
        }
        for v in [
            self.first_cavern_s,
            self.first_sky_s,
            self.sky_half_width,
            self.sky_flare,
            self.sky_wall_height,
            self.mouth,
            self.timber_fraction,
            self.timber_radius,
            self.timber_ramp,
            self.switch_lead,
        ] {
            mix(v);
        }
        if self.yard {
            mix(1.0);
        }
        h
    }
}

/// The cross-section of the carve at one arc length, blended over the mouths.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Section {
    pub kind: SpaceKind,
    /// 0 in plain tunnel, 1 in the middle of the span, eased over the mouth.
    pub t: f64,
    /// The span's full shape (the blend is the carve's business): half-width at the rails,
    /// the rails' height above the floor, the crown's height above the rails.
    pub half_width: f64,
    pub depth: f64,
    pub height: f64,
    /// Lateral offset of the hall's centre line from the track, metres (+ right): the track
    /// hugs one wall and then the other.
    pub x_off: f64,
    pub span: Option<Span>,
}

impl Section {
    pub const TUNNEL: Section = Section {
        kind: SpaceKind::Tunnel,
        t: 0.0,
        half_width: 0.0,
        depth: 0.0,
        height: 0.0,
        x_off: 0.0,
        span: None,
    };
}

const PURPOSE_CAVERN: u64 = fnv1a("cavern");
const PURPOSE_SKY: u64 = fnv1a("sky cut");
const PURPOSE_TIMBER: u64 = fnv1a("timbered stretch");
/// Tunnel kept between two open spans whatever the gaps say.
const MIN_BETWEEN: f64 = 150.0;
/// How far the layout is laid out at most (a run never gets there).
const MAX_S: f64 = 1.0e6;

#[derive(Clone, Copy, Debug)]
pub struct SpaceLayout {
    seed: u64,
    pub params: SpaceParams,
}

fn smoothstep(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl SpaceLayout {
    pub fn new(seed: u64, params: SpaceParams) -> Self {
        Self { seed, params }
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Uniform in `[0, 1)` for draw `n` of item `k` of a purpose.
    fn unit(&self, purpose: u64, k: u64, n: u64) -> f64 {
        (hash3(self.seed, k.wrapping_mul(97).wrapping_add(n), purpose) >> 11) as f64
            / (1u64 << 53) as f64
    }

    fn draw(&self, purpose: u64, k: u64, n: u64, range: (f64, f64)) -> f64 {
        range.0 + (range.1 - range.0) * self.unit(purpose, k, n)
    }

    /// Every open span (caverns and sky cuts) that overlaps `[s_lo, s_hi]`, in order.
    pub fn open_spans(&self, s_lo: f64, s_hi: f64) -> Vec<Span> {
        let mut out = Vec::new();
        if !self.params.enabled || !self.params.open {
            return out;
        }
        if self.params.yard {
            return crate::yard::open_spans(s_lo, s_hi);
        }
        let p = &self.params;
        let s_hi = s_hi.min(MAX_S);
        // Two sequences, merged in order; each start is pushed past the other kind's last
        // span plus the tunnel kept between them.
        let mut c_k: u64 = 0;
        let mut c_start = p.first_cavern_s + self.draw(PURPOSE_CAVERN, 0, 9, (0.0, 300.0));
        let mut k_k: u64 = 0;
        let mut k_start = p.first_sky_s + self.draw(PURPOSE_SKY, 0, 9, (0.0, 500.0));
        let mut last_end = f64::NEG_INFINITY;
        loop {
            let (kind, k, start, len) = if k_start < c_start {
                (
                    SpaceKind::Sky,
                    k_k,
                    k_start,
                    self.draw(PURPOSE_SKY, k_k, 1, p.sky_len),
                )
            } else {
                (
                    SpaceKind::Cavern,
                    c_k,
                    c_start,
                    self.draw(PURPOSE_CAVERN, c_k, 1, p.cavern_len),
                )
            };
            let start = start.max(last_end + MIN_BETWEEN);
            if start > s_hi {
                break;
            }
            let span = Span {
                kind,
                s0: start,
                s1: start + len,
                index: k,
            };
            if span.s1 >= s_lo {
                out.push(span);
            }
            last_end = span.s1;
            match kind {
                SpaceKind::Sky => {
                    k_k += 1;
                    k_start = span.s1 + self.draw(PURPOSE_SKY, k_k, 0, p.sky_gap);
                }
                _ => {
                    c_k += 1;
                    c_start = span.s1 + self.draw(PURPOSE_CAVERN, c_k, 0, p.cavern_gap);
                }
            }
        }
        out
    }

    /// The open span containing `s`, if any.
    pub fn open_at(&self, s: f64) -> Option<Span> {
        self.open_spans(s, s).into_iter().find(|sp| sp.contains(s))
    }

    /// May a switch node sit at `s`? Not from `switch_lead` before a sky cut to its end, so the
    /// node, its stubs and a Trap's dead end stay out of the canyon. Halls allow forks (R10
    /// item 16, user 2026-12-17: "forks are allowed inside halls"): each branch rides its own
    /// bents through the world hall (`crate::halls`).
    pub fn allows_switch(&self, s: f64) -> bool {
        self.open_spans(s - 1.0, s + self.params.switch_lead + 1.0)
            .iter()
            .filter(|sp| sp.kind == SpaceKind::Sky)
            .all(|sp| s < sp.s0 - self.params.switch_lead || s > sp.s1)
    }

    /// May a Trap's rails end at `s`? Not in a hall or its mouths, with room for the pocket
    /// that holds the rubble pile or the buffer stop (user, 2026-12-18: "we can try removing
    /// dead ends from halls": over a hall's floor the pile lay far below the rails and the
    /// stop stood on tall posts). By arc length, like every planner rule: a dead end inside
    /// another track's world hall is not seen here.
    pub fn allows_dead_end(&self, s: f64) -> bool {
        let pad = self.params.mouth + 10.0;
        self.open_spans(s - pad, s + pad)
            .iter()
            .filter(|sp| sp.kind == SpaceKind::Cavern)
            .all(|sp| s < sp.s0 - pad || s > sp.s1 + pad)
    }

    /// May a side obstacle (a beam or a rock spur on the wall) occupy `[s0, s1]`? Not where
    /// there is no wall: an open span, its mouths included, with a few metres of margin.
    pub fn allows_side_obstacle(&self, s0: f64, s1: f64) -> bool {
        let pad = self.params.mouth + 5.0;
        self.open_spans(s0 - pad, s1 + pad)
            .iter()
            .all(|sp| s1 < sp.s0 - pad || s0 > sp.s1 + pad)
    }

    /// The shape of the open span: half-width, depth, height and the lateral wander.
    fn shape(&self, span: &Span, s: f64) -> (f64, f64, f64, f64) {
        let p = &self.params;
        if p.yard {
            let h = crate::yard::hollow_of(span.index);
            return (h.half_width, h.depth, h.height, h.x_off);
        }
        match span.kind {
            SpaceKind::Cavern => {
                let hw = self.draw(PURPOSE_CAVERN, span.index, 2, p.cavern_half_width);
                let depth = self.draw(PURPOSE_CAVERN, span.index, 3, p.cavern_depth);
                let height = self.draw(PURPOSE_CAVERN, span.index, 4, p.cavern_height);
                // The hall's centre line wanders by up to half the spare width over 60–120 m.
                let wave_len = self.draw(PURPOSE_CAVERN, span.index, 5, (60.0, 120.0));
                let phase = self.draw(PURPOSE_CAVERN, span.index, 6, (0.0, std::f64::consts::TAU));
                let spare = (hw - 6.0).max(0.0);
                let x_off =
                    0.5 * spare * (std::f64::consts::TAU * (s - span.s0) / wave_len + phase).sin();
                (hw, depth, height, x_off)
            }
            SpaceKind::Sky => (p.sky_half_width, 0.0, p.sky_wall_height, 0.0),
            SpaceKind::Tunnel => (0.0, 0.0, 0.0, 0.0),
        }
    }

    /// The section at `s`: the tunnel, or an open span's shape with its blend `t` eased
    /// over the mouth at each end.
    pub fn section_at(&self, s: f64) -> Section {
        let Some(span) = self.open_at(s) else {
            return Section::TUNNEL;
        };
        // A crossing of the test yard opens at once: its walls are rock put back fore and aft.
        let mouth = if self.params.yard {
            crate::yard::mouth_of(span.index).unwrap_or(self.params.mouth)
        } else {
            self.params.mouth
        }
        .max(1e-3);
        let t = smoothstep(((s - span.s0) / mouth).min((span.s1 - s) / mouth));
        let (half_width, depth, height, x_off) = self.shape(&span, s);
        Section {
            kind: span.kind,
            t,
            half_width,
            depth,
            height,
            x_off,
            span: Some(span),
        }
    }

    /// The stretch of the timber draw containing `s` (open spans ignored) and whether it is
    /// timbered.
    fn stretch_at(&self, s: f64) -> Option<(Stretch, bool)> {
        if !self.params.enabled || s < 0.0 {
            return None;
        }
        if self.params.yard {
            return crate::yard::stretch_at(s);
        }
        let p = &self.params;
        let mut start = 0.0;
        let mut k: u64 = 0;
        while start <= s.min(MAX_S) {
            let len = self.draw(PURPOSE_TIMBER, k, 0, p.timber_len);
            if s < start + len {
                let timbered = self.unit(PURPOSE_TIMBER, k, 1) < p.timber_fraction;
                return Some((
                    Stretch {
                        s0: start,
                        s1: start + len,
                        index: k,
                    },
                    timbered,
                ));
            }
            start += len;
            k += 1;
        }
        None
    }

    /// The timbered stretch containing `s`, if the tunnel is timbered there (an open span
    /// is never timbered; its mouths are).
    pub fn timbered_at(&self, s: f64) -> Option<Stretch> {
        if self.open_at(s).is_some() {
            return None;
        }
        self.stretch_at(s)
            .and_then(|(st, timbered)| timbered.then_some(st))
    }

    /// How far the carve is swollen toward `timber_radius` at `s`, in `[0, 1]` (R10 fix,
    /// user 2026-12-17): 1 through a timbered stretch, easing in over `timber_ramp` metres
    /// before it and out after it, and fading with the open-span blend at a mouth, where the
    /// hall's own section takes over.
    pub fn timber_blend(&self, s: f64) -> f64 {
        if !self.params.enabled {
            return 0.0;
        }
        let ramp = self.params.timber_ramp.max(1e-3);
        let mut b: f64 = 0.0;
        for probe in [s - ramp, s, s + ramp] {
            if let Some((st, true)) = self.stretch_at(probe) {
                let d = if s < st.s0 {
                    st.s0 - s
                } else if s >= st.s1 {
                    s - st.s1
                } else {
                    0.0
                };
                b = b.max(smoothstep(1.0 - (d / ramp).clamp(0.0, 1.0)));
            }
        }
        b * (1.0 - self.section_at(s).t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_spans_are_ordered_separated_and_in_range() {
        for seed in 1..=40u64 {
            let layout = SpaceLayout::new(seed, SpaceParams::default());
            let spans = layout.open_spans(0.0, 20_000.0);
            assert!(
                spans.len() >= 15,
                "seed {seed}: {} spans in 20 km",
                spans.len()
            );
            let mut prev_end = f64::NEG_INFINITY;
            let (mut caverns, mut skies) = (0, 0);
            for sp in &spans {
                assert!(
                    sp.s0 >= prev_end + MIN_BETWEEN - 1e-9,
                    "seed {seed}: {sp:?}"
                );
                prev_end = sp.s1;
                match sp.kind {
                    SpaceKind::Cavern => {
                        caverns += 1;
                        assert!(sp.len() >= 80.0 && sp.len() <= 160.0);
                        assert!(sp.s0 >= 600.0);
                    }
                    SpaceKind::Sky => {
                        skies += 1;
                        assert!(sp.len() >= 100.0 && sp.len() <= 200.0);
                        assert!(sp.s0 >= 1500.0);
                    }
                    SpaceKind::Tunnel => unreachable!(),
                }
            }
            assert!(caverns >= 12, "seed {seed}: {caverns} caverns in 20 km");
            assert!(
                (6..=14).contains(&skies),
                "seed {seed}: {skies} sky cuts in 20 km"
            );
            // The same spans come out of a windowed query.
            for sp in &spans {
                let mid = (sp.s0 + sp.s1) * 0.5;
                assert_eq!(layout.open_at(mid), Some(*sp));
                assert_eq!(layout.open_spans(mid, mid), vec![*sp]);
            }
        }
    }

    #[test]
    fn switch_and_obstacle_gates_follow_the_spans() {
        let layout = SpaceLayout::new(7, SpaceParams::default());
        // A hall allows forks (R10 item 16); a sky cut does not.
        let hall = layout
            .open_spans(0.0, 5000.0)
            .into_iter()
            .find(|sp| sp.kind == SpaceKind::Cavern)
            .unwrap();
        assert!(
            layout.allows_switch(hall.s0 + 1.0)
                || layout.open_at(hall.s0 + 1.0).map(|s| s.kind) == Some(SpaceKind::Sky)
        );
        let sp = layout
            .open_spans(0.0, 5000.0)
            .into_iter()
            .find(|sp| sp.kind == SpaceKind::Sky)
            .unwrap();
        assert!(
            layout.allows_switch(sp.s0 - 141.0)
                || layout
                    .open_spans(sp.s0 - 300.0, sp.s0 - 141.0)
                    .iter()
                    .any(|o| o.kind == SpaceKind::Sky)
        );
        assert!(!layout.allows_switch(sp.s0 - 139.0));
        assert!(!layout.allows_switch(sp.s0 + 1.0));
        assert!(!layout.allows_switch(sp.s1 - 1.0));
        assert!(layout.allows_switch(sp.s1 + 1.0));
        assert!(layout.allows_side_obstacle(sp.s0 - 40.0, sp.s0 - 30.0));
        assert!(!layout.allows_side_obstacle(sp.s0 - 25.0, sp.s0 - 15.0));
        assert!(!layout.allows_side_obstacle(sp.s0 + 10.0, sp.s0 + 20.0));
        assert!(layout.allows_side_obstacle(sp.s1 + 25.0, sp.s1 + 40.0));
    }

    #[test]
    fn the_section_blends_over_the_mouth_and_the_hall_wanders() {
        let layout = SpaceLayout::new(11, SpaceParams::default());
        let sp = layout
            .open_spans(0.0, 5000.0)
            .into_iter()
            .find(|sp| sp.kind == SpaceKind::Cavern)
            .unwrap();
        assert_eq!(layout.section_at(sp.s0 - 1.0), Section::TUNNEL);
        let a = layout.section_at(sp.s0);
        assert_eq!(a.t, 0.0);
        let b = layout.section_at(sp.s0 + 7.5);
        assert!((b.t - 0.5).abs() < 1e-9);
        let c = layout.section_at(sp.s0 + 40.0);
        assert_eq!(c.t, 1.0);
        assert!((10.0..=20.0).contains(&c.half_width));
        assert!((5.0..=15.0).contains(&c.depth));
        assert!((8.0..=18.0).contains(&c.height));
        let offs: Vec<f64> = (0..20)
            .map(|i| layout.section_at(sp.s0 + i as f64 * 5.0).x_off)
            .collect();
        let range = offs.iter().cloned().fold(f64::NEG_INFINITY, f64::max)
            - offs.iter().cloned().fold(f64::INFINITY, f64::min);
        assert!(range > 1.0 || c.half_width < 8.0, "no wander: {offs:?}");
        assert!(offs
            .iter()
            .all(|x| x.abs() <= 0.5 * (c.half_width - 6.0) + 1e-9));
    }

    #[test]
    fn about_a_third_of_the_tunnel_is_timbered_and_no_open_span_is() {
        let mut timbered = 0.0;
        let mut total = 0.0;
        for seed in 1..=20u64 {
            let layout = SpaceLayout::new(seed, SpaceParams::default());
            let mut s = 0.0;
            while s < 10_000.0 {
                if layout.open_at(s).is_none() {
                    total += 1.0;
                    if let Some(st) = layout.timbered_at(s) {
                        timbered += 1.0;
                        assert!(st.contains_s(s));
                        assert!(st.s1 - st.s0 >= 150.0 && st.s1 - st.s0 <= 400.0);
                    }
                } else {
                    assert!(layout.timbered_at(s).is_none());
                }
                s += 10.0;
            }
        }
        let frac = timbered / total;
        assert!((0.25..=0.42).contains(&frac), "timbered fraction {frac}");
    }

    #[test]
    fn disabled_means_tunnel_everywhere() {
        let layout = SpaceLayout::new(
            3,
            SpaceParams {
                enabled: false,
                ..SpaceParams::default()
            },
        );
        assert!(layout.open_spans(0.0, 1.0e5).is_empty());
        assert!(layout.timbered_at(1234.0).is_none());
    }

    /// R10 fix (user, 2026-12-17): the carve swells to the timber radius through a timbered
    /// stretch and eases back over the ramp outside it.
    #[test]
    fn the_timber_swell_eases_in_before_a_stretch() {
        let layout = SpaceLayout::new(7, SpaceParams::default());
        let ramp = layout.params.timber_ramp;
        // A timbered stretch that starts in plain tunnel with no open span near its start.
        let mut s = 100.0;
        let st = loop {
            assert!(s < 50_000.0, "no clean stretch start");
            if let Some(st) = layout.timbered_at(s) {
                if layout.timbered_at(st.s0 - 1.0).is_none()
                    && layout
                        .open_spans(st.s0 - ramp - 2.0, st.s0 + ramp + 2.0)
                        .is_empty()
                {
                    break st;
                }
                s = st.s1 + 1.0;
            } else {
                s += 10.0;
            }
        };
        assert!((layout.timber_blend(st.s0 + 1.0) - 1.0).abs() < 1e-9);
        assert!((layout.timber_blend(st.s0 + ramp * 0.5) - 1.0).abs() < 1e-9);
        assert_eq!(layout.timber_blend(st.s0 - ramp - 1.0), 0.0);
        let half = layout.timber_blend(st.s0 - ramp * 0.5);
        assert!(half > 0.2 && half < 0.8, "half-ramp blend {half}");
        let quarter = layout.timber_blend(st.s0 - ramp * 0.75);
        assert!(quarter < half);
        let off = SpaceLayout::new(
            7,
            SpaceParams {
                enabled: false,
                ..SpaceParams::default()
            },
        );
        assert_eq!(off.timber_blend(st.s0 + 1.0), 0.0);
        assert!(layout.allows_switch(1234.0));
        assert_eq!(layout.section_at(1234.0), Section::TUNNEL);
    }
}
