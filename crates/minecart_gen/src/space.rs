//! Where the test yard opens up (R10, W1b): along the ridden arc length `s` its fixed lap has
//! **caverns** (a hollow the track crosses on a support) and one **timbered stretch** (tunnel
//! lined with timber frames). The carve (the section widens into the hollow) and the app
//! (supports, frames) read the same layout without passing anything around. With
//! [`SpaceParams::yard`] off there is only tunnel: the endless mine brings its own hollows.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpaceKind {
    Tunnel,
    Cavern,
}

impl SpaceKind {
    pub fn name(self) -> &'static str {
        match self {
            SpaceKind::Tunnel => "tunnel",
            SpaceKind::Cavern => "cavern",
        }
    }
}

/// One open span (a cavern) along the ridden arc length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub kind: SpaceKind,
    pub s0: f64,
    pub s1: f64,
    /// The span's index in the lap.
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
    /// The test yard's hollows and its timbered stretch (`crate::yard`, W1b). Off: plain tunnel
    /// everywhere.
    pub yard: bool,
    /// Length of the mouth at each end of an open span over which the section blends.
    pub mouth: f64,
    /// A timbered stretch is carved to this radius (user, 2026-12-17: "make the mine bigger
    /// for ... supported sections ... this way the supported sections go above the camera"),
    /// swelling from the tunnel radius over `timber_ramp` metres before and after it.
    pub timber_radius: f64,
    pub timber_ramp: f64,
}

impl Default for SpaceParams {
    fn default() -> Self {
        Self {
            yard: false,
            mouth: 15.0,
            timber_radius: 3.75,
            timber_ramp: 10.0,
        }
    }
}

impl SpaceParams {
    /// A hash of every value (the terrain rebuilds when one changes).
    pub fn hash(&self) -> u64 {
        let mut h = 0x5BAC_u64;
        for v in [
            self.yard as u8 as f64,
            self.mouth,
            self.timber_radius,
            self.timber_ramp,
        ] {
            h = crate::rng::mix64(h ^ (v * 1e4).round() as i64 as u64);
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
    /// Lateral offset of the hall's centre line from the track, metres (+ right).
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

#[derive(Clone, Copy, Debug, Default)]
pub struct SpaceLayout {
    pub params: SpaceParams,
}

fn smoothstep(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl SpaceLayout {
    pub fn new(params: SpaceParams) -> Self {
        Self { params }
    }

    /// Every open span that overlaps `[s_lo, s_hi]`, in order.
    pub fn open_spans(&self, s_lo: f64, s_hi: f64) -> Vec<Span> {
        if self.params.yard {
            crate::yard::open_spans(s_lo, s_hi)
        } else {
            Vec::new()
        }
    }

    /// The open span containing `s`, if any.
    pub fn open_at(&self, s: f64) -> Option<Span> {
        self.open_spans(s, s).into_iter().find(|sp| sp.contains(s))
    }

    /// The section at `s`: the tunnel, or an open span's shape with its blend `t` eased
    /// over the mouth at each end.
    pub fn section_at(&self, s: f64) -> Section {
        let Some(span) = self.open_at(s) else {
            return Section::TUNNEL;
        };
        // A crossing opens at once: its walls are rock put back fore and aft.
        let mouth = crate::yard::mouth_of(span.index)
            .unwrap_or(self.params.mouth)
            .max(1e-3);
        let hollow = crate::yard::hollow_of(span.index);
        Section {
            kind: span.kind,
            t: smoothstep(((s - span.s0) / mouth).min((span.s1 - s) / mouth)),
            half_width: hollow.half_width,
            depth: hollow.depth,
            height: hollow.height,
            x_off: hollow.x_off,
            span: Some(span),
        }
    }

    /// The timbered stretch round `s`, open spans ignored.
    fn stretch_at(&self, s: f64) -> Option<Stretch> {
        if !self.params.yard || s < 0.0 {
            return None;
        }
        crate::yard::stretch_at(s)
    }

    /// The timbered stretch containing `s`, if the tunnel is timbered there (an open span
    /// is never timbered; its mouths are).
    pub fn timbered_at(&self, s: f64) -> Option<Stretch> {
        if self.open_at(s).is_some() {
            return None;
        }
        self.stretch_at(s)
    }

    /// How far the carve is swollen toward `timber_radius` at `s`, in `[0, 1]` (R10 fix,
    /// user 2026-12-17): 1 through a timbered stretch, easing in over `timber_ramp` metres
    /// before it and out after it, and fading with the open-span blend at a mouth, where the
    /// hall's own section takes over.
    pub fn timber_blend(&self, s: f64) -> f64 {
        if !self.params.yard {
            return 0.0;
        }
        let ramp = self.params.timber_ramp.max(1e-3);
        let mut b: f64 = 0.0;
        for probe in [s - ramp, s, s + ramp] {
            if let Some(st) = self.stretch_at(probe) {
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

    fn yard() -> SpaceLayout {
        SpaceLayout::new(crate::track::PlanParams::yard().space)
    }

    #[test]
    fn the_section_blends_over_the_mouth() {
        let layout = yard();
        let sp = (layout.open_spans(0.0, 5000.0).into_iter())
            .find(|sp| crate::yard::mouth_of(sp.index).is_none() && sp.len() > 40.0)
            .unwrap();
        assert_eq!(layout.section_at(sp.s0 - 0.01).t, 0.0);
        assert_eq!(layout.section_at(sp.s0).t, 0.0);
        assert!((layout.section_at(sp.s0 + 7.5).t - 0.5).abs() < 1e-9);
        assert_eq!(layout.section_at(sp.s0 + 20.0).t, 1.0);
    }

    /// The carve swells toward `timber_radius` before a timbered stretch, is full along the
    /// stretch and eases back over the ramp outside it.
    #[test]
    fn the_timber_swell_eases_in_before_a_stretch() {
        let layout = yard();
        let ramp = layout.params.timber_ramp;
        let st = (0..3000)
            .find_map(|s| layout.timbered_at(s as f64))
            .unwrap();
        assert!((layout.timber_blend(st.s0 + 1.0) - 1.0).abs() < 1e-9);
        assert!((layout.timber_blend(st.s0 + ramp * 0.5) - 1.0).abs() < 1e-9);
        assert_eq!(layout.timber_blend(st.s0 - ramp - 1.0), 0.0);
        let half = layout.timber_blend(st.s0 - ramp * 0.5);
        assert!(half > 0.2 && half < 0.8, "half-ramp blend {half}");
        assert!(layout.timber_blend(st.s0 - ramp * 0.75) < half);
    }

    #[test]
    fn without_the_yard_there_is_only_tunnel() {
        let layout = SpaceLayout::default();
        assert!(layout.open_spans(0.0, 1.0e5).is_empty());
        for s in 0..3000 {
            let s = s as f64;
            assert_eq!(layout.section_at(s), Section::TUNNEL);
            assert!(layout.timbered_at(s).is_none());
            assert_eq!(layout.timber_blend(s), 0.0);
        }
    }
}
