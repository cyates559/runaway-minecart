//! World halls (R10 item 16, user 2026-12-17: "the sibling hall that opened into the timbered
//! tunnel"). A cavern span of the layout is an arc-length interval, the same on every branch;
//! before this, every branch passing that interval carved a hall of its own around its own rails,
//! so two branches built two overlapping halls and a sibling could open one into a tunnel the
//! player had already seen. A **world hall** is the volume the first piece of track planned
//! through the span placed (its rails, the hall's wander, floor, crown and half-width), anchored
//! in world space: any other track whose rails lie inside that volume (2 m or more above its
//! floor, under its crown, clear of its walls) gets the hall treatment (no carve of its own, a
//! trestle, the hall's lamps); a track that runs under the floor or over the crown, or skirts
//! the walls, stays a tunnel; a track far outside every hall of the span places a hall of its
//! own.
//!
//! Plan order decides (the track keeps its segments in the order they were planned), so the
//! streaming game and a field built from a whole track agree. A hall is never removed while its
//! slices are within reach: when its owner branch is cut the hall stays (its pills keep carving,
//! `CarveList::discard_segment`) and the other branch keeps its trestle.
//!
//! Bevy-free (SPEC §14).

use glam::DVec3;

use crate::density::level_basis;
use crate::space::{Section, SpaceKind, SpaceLayout, Span};
use crate::track::{Segment, SegmentId, Track};

/// How many hall changes [`HallMap::changes`] remembers.
pub const MAX_CHANGES: usize = 256;

/// Slices along the owner's rails every this many metres.
pub const SLICE_SPACING: f64 = 2.0;
/// A non-owner's rails need this much hall floor under them to be in the hall.
pub const MIN_ABOVE_FLOOR: f64 = 2.0;
/// For the dressing ([`HallMap::dress_hall`]): rails this far into a hall's air are in the hall,
/// and its floor this much lower than a tunnel's floor is no floor for a bed or a crib.
pub const RAILS_IN_AIR: f64 = 0.5;
pub const FLOOR_GONE: f64 = 0.3;
/// A piece meets its own hall again (not just runs on through it) when the hall's slice there
/// is this far along the rails from where the piece is.
pub const OWN_HALL_APART: f64 = 20.0;
/// Beyond the hall's own volume by this much (sideways, under its floor, over its crown) a
/// track is far enough away to place a hall of its own.
pub const OWN_HALL_MARGIN: f64 = 12.0;

/// One cross-section of a hall, on its owner's rails.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HallSlice {
    pub s: f64,
    pub pos: DVec3,
    pub tangent: DVec3,
    pub right: DVec3,
    pub up: DVec3,
    /// The span blend (0 at a mouth's tunnel end, 1 inside) and the section's shape.
    pub t: f64,
    pub half_width: f64,
    pub depth: f64,
    pub height: f64,
    pub x_off: f64,
}

impl HallSlice {
    /// The hall's signed distance at local coordinates `(x, y)` (from the owner's rails), the
    /// carve the owner's pills make: a dome of radius `half_width` whose crown is `height` over
    /// the rails, over a box of the same half-width down to the floor, all scaled by the blend.
    pub fn sd(&self, x: f64, y: f64, tunnel_radius: f64, axis_height: f64) -> f64 {
        let t = self.t;
        let hw = self.half_width;
        let r = tunnel_radius + t * (hw - tunnel_radius);
        let axis = axis_height + t * ((self.height - hw) - axis_height);
        let x = x - t * self.x_off;
        let dy = y - axis;
        let dome = (x * x + dy * dy).sqrt() - r;
        let slot_hw = t * hw;
        let slot = (x.abs() - slot_hw).max(dy).max(-t * self.depth - y);
        dome.min(slot)
    }
}

/// A placed hall.
#[derive(Clone, Debug)]
pub struct WorldHall {
    pub span: Span,
    /// The owner chain: the first segment planned through the span and the first-planned child
    /// of each after it, as far as the span reaches.
    pub owners: Vec<SegmentId>,
    pub slices: Vec<HallSlice>,
    /// Bounding box of the volume (slices with their full section), for the quick reject.
    pub lo: DVec3,
    pub hi: DVec3,
}

/// Where a point lies with respect to a hall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HallHit {
    /// Index of the hall in [`HallMap::halls`].
    pub hall: usize,
    pub slice: usize,
    /// Local coordinates from the owner's rails at the nearest slice.
    pub x: f64,
    pub y: f64,
    /// Past the first or last slice along the owner's rails, metres (0 between them).
    pub z_out: f64,
    /// The hall's signed distance there.
    pub sd: f64,
}

/// How a piece of track at some point relates to the halls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HallPlace {
    /// Owns a hall here: carves it, with this section blend.
    Owner { hall: usize, t: f64 },
    /// Inside another track's hall: no carve, the hall treatment with this blend.
    Inside { hall: usize, t: f64 },
    /// Near a hall but not in it (under its floor, over its crown, in its walls): a tunnel.
    Near,
    /// Nowhere near a hall.
    Clear,
}

impl HallPlace {
    /// The hall blend for dressing (no bed, a trestle, hall lamps): 0 in a tunnel.
    pub fn t(self) -> f64 {
        match self {
            HallPlace::Owner { t, .. } | HallPlace::Inside { t, .. } => t,
            _ => 0.0,
        }
    }
}

/// The halls placed so far, in plan order.
#[derive(Clone, Debug, Default)]
pub struct HallMap {
    pub halls: Vec<WorldHall>,
    /// Segments already looked at by [`HallMap::observe`].
    seen: std::collections::HashSet<SegmentId>,
    /// Bumped whenever a hall is placed or grows, so dressing built before can be rebuilt.
    pub version: u64,
    /// The boxes of the halls placed or grown, with the version each change made (the last
    /// [`MAX_CHANGES`]): the app rebuilds the dressing of track inside them.
    pub changes: std::collections::VecDeque<(u64, DVec3, DVec3)>,
    /// Section numbers the containment test needs (the density's tunnel).
    pub tunnel_radius: f64,
    pub axis_height: f64,
    /// Clearance a non-owner's tunnel needs inside the hall's air (the hall's roughness).
    pub margin: f64,
}

impl HallMap {
    pub fn new(tunnel_radius: f64, axis_height: f64, margin: f64) -> Self {
        Self {
            tunnel_radius,
            axis_height,
            margin,
            ..Default::default()
        }
    }

    /// The halls built from a whole track, in its plan order (the static field, the tests).
    pub fn from_track(
        track: &Track,
        space: &SpaceLayout,
        tunnel_radius: f64,
        axis_height: f64,
        margin: f64,
    ) -> Self {
        let mut m = Self::new(tunnel_radius, axis_height, margin);
        m.observe(track, space);
        m
    }

    /// Look at every segment of `track` not seen yet, in plan order: extend the halls their
    /// owner chains reach and place new ones. Returns whether anything changed.
    pub fn observe(&mut self, track: &Track, space: &SpaceLayout) -> bool {
        let mut changed = false;
        for seg in track.segments() {
            changed |= self.observe_segment(seg, space);
        }
        changed
    }

    /// [`Self::observe`] for one segment (nothing if seen before). Segments must come in plan
    /// order.
    pub fn observe_segment(&mut self, seg: &Segment, space: &SpaceLayout) -> bool {
        if !self.seen.insert(seg.id) {
            return false;
        }
        let before: Vec<usize> = self.halls.iter().map(|h| h.slices.len()).collect();
        let changed = self.take(seg, space);
        if changed {
            self.version += 1;
            for (k, h) in self.halls.iter().enumerate() {
                if before.get(k) != Some(&h.slices.len()) {
                    self.changes.push_back((self.version, h.lo, h.hi));
                }
            }
            while self.changes.len() > MAX_CHANGES {
                self.changes.pop_front();
            }
        }
        changed
    }

    /// Whether `id` has been observed (its dressing can be decided).
    pub fn has_seen(&self, id: SegmentId) -> bool {
        self.seen.contains(&id)
    }

    /// The boxes of the halls changed after `version` (all of them if older changes were
    /// forgotten: `None`).
    pub fn changed_since(&self, version: u64) -> Option<Vec<(DVec3, DVec3)>> {
        if self.changes.front().is_some_and(|c| c.0 > version + 1) {
            return None;
        }
        Some(
            self.changes
                .iter()
                .filter(|c| c.0 > version)
                .map(|c| (c.1, c.2))
                .collect(),
        )
    }

    /// One newly planned segment.
    fn take(&mut self, seg: &Segment, space: &SpaceLayout) -> bool {
        // A helix never places a hall and never carries one on (user, 2026-12-18): a hall
        // carved around one turn takes the turns above and below it. It stays a spiral tunnel
        // through the span; another track's hall it passes through still gives it a trestle.
        if matches!(seg.piece, crate::track::Piece::Helix { .. }) {
            return false;
        }
        let spans: Vec<Span> = space
            .open_spans(seg.s_start(), seg.s_end())
            .into_iter()
            .filter(|sp| sp.kind == SpaceKind::Cavern)
            .collect();
        if spans.is_empty() {
            return false;
        }
        let mut changed = false;
        for span in spans {
            // The owner chain continues: this segment is the first-planned child of a hall's
            // last owner.
            let cont = self.halls.iter().position(|h| {
                h.span.index == span.index
                    && seg.parent.is_some_and(|p| h.owners.last() == Some(&p))
                    && h.slices
                        .last()
                        .is_some_and(|l| (l.s - seg.s_start()).abs() <= SLICE_SPACING + 1e-6)
            });
            if let Some(k) = cont {
                self.halls[k].owners.push(seg.id);
                changed |= self.extend(k, seg, space);
                continue;
            }
            // Otherwise: a new hall only if the segment enters the span far from every hall of
            // it (a branch that forked before the span and went elsewhere); a branch that
            // starts in a hall or beside one never places a second one over it.
            let entry = seg.eval(span.s0.max(seg.s_start()).min(seg.s_end()));
            let far = self
                .halls
                .iter()
                .filter(|h| h.span.index == span.index)
                .all(|h| !h.near(entry.pos, OWN_HALL_MARGIN));
            let any_of_span = self.halls.iter().any(|h| h.span.index == span.index);
            if !any_of_span || far {
                self.halls.push(WorldHall {
                    span,
                    owners: vec![seg.id],
                    slices: Vec::new(),
                    lo: DVec3::splat(f64::INFINITY),
                    hi: DVec3::splat(f64::NEG_INFINITY),
                });
                let k = self.halls.len() - 1;
                self.extend(k, seg, space);
                changed = true;
            }
        }
        changed
    }

    /// Add the segment's slices within the hall's span; whether any were added.
    fn extend(&mut self, k: usize, seg: &Segment, space: &SpaceLayout) -> bool {
        let h = &mut self.halls[k];
        let span = h.span;
        let mut s = h
            .slices
            .last()
            .map_or(span.s0.max(seg.s_start()), |l| l.s + SLICE_SPACING);
        let end = span.s1.min(seg.s_end());
        let before = h.slices.len();
        while s <= end + 1e-9 {
            let sec = space.section_at(s);
            let f = seg.eval(s.min(seg.s_end()));
            let (right, up) = level_basis(f.tangent);
            let slice = HallSlice {
                s,
                pos: f.pos,
                tangent: f.tangent,
                right,
                up,
                t: if sec.kind == SpaceKind::Cavern {
                    sec.t
                } else {
                    0.0
                },
                half_width: sec.half_width,
                depth: sec.depth,
                height: sec.height,
                x_off: sec.x_off,
            };
            let reach = slice.half_width + slice.x_off.abs() + 2.0;
            let ext = DVec3::new(reach, slice.height.max(slice.depth) + 2.0, reach);
            h.lo = h.lo.min(slice.pos - ext);
            h.hi = h.hi.max(slice.pos + ext);
            h.slices.push(slice);
            s += SLICE_SPACING;
        }
        h.slices.len() > before
    }

    /// The hall nearest `p` among those whose box holds it, with `p`'s local coordinates.
    pub fn hit(&self, p: DVec3) -> Option<HallHit> {
        self.hit_except(p, None)
    }

    /// [`Self::hit`] ignoring the halls `seg` owns (its own rails past the span's ends are the
    /// hall's mouths, not another track inside it).
    pub fn hit_except(&self, p: DVec3, seg: Option<SegmentId>) -> Option<HallHit> {
        let mut best: Option<HallHit> = None;
        for (k, h) in self.halls.iter().enumerate() {
            if seg.is_some_and(|id| h.owners.contains(&id)) {
                continue;
            }
            if p.cmplt(h.lo).any() || p.cmpgt(h.hi).any() {
                continue;
            }
            if let Some(hit) = h.local(p, k, self.tunnel_radius, self.axis_height) {
                if best.is_none_or(|b| hit.sd < b.sd) {
                    best = Some(hit);
                }
            }
        }
        best
    }

    /// How a track point at `pos` (rails) on segment `seg` at arc length `s` relates to the
    /// halls. `lift` is the predicted flight height there (the tunnel rises with it).
    pub fn place(&self, seg: SegmentId, s: f64, pos: DVec3, lift: f64) -> HallPlace {
        for (k, h) in self.halls.iter().enumerate() {
            // The owner's rails carve its hall and its mouths (the blend runs past the span).
            if h.owners.contains(&seg) && s > h.span.s0 - 200.0 && s < h.span.s1 + 200.0 {
                return HallPlace::Owner {
                    hall: k,
                    t: h.t_at(s),
                };
            }
        }
        let Some(hit) = self.hit_except(pos, Some(seg)) else {
            return HallPlace::Clear;
        };
        let h = &self.halls[hit.hall];
        let sl = &h.slices[hit.slice];
        // The tunnel's axis point must sit in the hall's air with the whole section and the
        // hall's roughness to spare, and the rails need floor under them.
        let axis_y = hit.y + self.axis_height + lift * 0.5;
        let need = self.tunnel_radius + lift * 0.5 + self.margin;
        let inside = hit.z_out <= 0.0
            && sl.t >= 0.5
            && sl.sd(hit.x, axis_y, self.tunnel_radius, self.axis_height) <= -need
            && hit.y + sl.t * sl.depth >= MIN_ABOVE_FLOOR;
        if inside {
            HallPlace::Inside {
                hall: hit.hall,
                t: sl.t,
            }
        } else if h.near(pos, OWN_HALL_MARGIN) {
            HallPlace::Near
        } else {
            HallPlace::Clear
        }
    }
}

impl HallMap {
    /// The hall of another track whose air holds the rails at `pos` (segment `seg`, arc length
    /// `s`), for the dressing: a trestle there, never a bed. A track [`HallPlace::Inside`] a
    /// hall, and also one too close to its wall or crown to count as inside (it carves its own
    /// tunnel, which the hall's air swallows) wherever its rails are [`RAILS_IN_AIR`] into the
    /// hall's air and the hall's floor is lower than a tunnel's by [`FLOOR_GONE`] or more
    /// (user, 2026-12-18, on a bed or tall cribs over the drop there: "agreed but I don't
    /// think gravel would ever be good for this").
    pub fn dress_hall(&self, seg: SegmentId, s: f64, pos: DVec3) -> Option<HallHit> {
        // The rails are in the hall's air and its floor is gone from under them. (`hit.sd` is
        // clamped at the hall's ends, so the slice is asked itself.)
        let in_air = |hit: &HallHit| {
            let sl = &self.halls[hit.hall].slices[hit.slice];
            hit.z_out <= 0.0
                && sl.sd(hit.x, hit.y, self.tunnel_radius, self.axis_height) < -RAILS_IN_AIR
                && hit.y + sl.t * sl.depth > FLOOR_GONE
        };
        match self.place(seg, s, pos, 0.0) {
            HallPlace::Inside { .. } => self.hit_except(pos, Some(seg)),
            HallPlace::Near => self.hit_except(pos, Some(seg)).filter(in_air),
            // Its own hall, come back to: a helix curling over or under the hall its own
            // piece carved, far along its rails from where it passes now.
            HallPlace::Owner { t, .. } if t <= 0.0 => self.hit_except(pos, None).filter(|hit| {
                let sl = &self.halls[hit.hall].slices[hit.slice];
                in_air(hit) && (sl.s - s).abs() > OWN_HALL_APART
            }),
            _ => None,
        }
    }
}

impl WorldHall {
    /// The section blend along the owner's rails at arc length `s`.
    pub fn t_at(&self, s: f64) -> f64 {
        if self.slices.is_empty() {
            return 0.0;
        }
        let i = self
            .slices
            .partition_point(|sl| sl.s < s)
            .min(self.slices.len() - 1);
        self.slices[i].t
    }

    /// `p` in the frame of the nearest slice.
    fn local(&self, p: DVec3, k: usize, tunnel_radius: f64, axis_height: f64) -> Option<HallHit> {
        let (mut bi, mut bd) = (usize::MAX, f64::INFINITY);
        for (i, sl) in self.slices.iter().enumerate() {
            let d = sl.pos.distance_squared(p);
            if d < bd {
                bd = d;
                bi = i;
            }
        }
        let sl = self.slices.get(bi)?;
        let rel = p - sl.pos;
        let z = rel.dot(sl.tangent);
        let z_out = if bi == 0 && z < 0.0 {
            -z
        } else if bi == self.slices.len() - 1 && z > 0.0 {
            z
        } else {
            0.0
        };
        let x = rel.dot(sl.right);
        let y = rel.dot(sl.up);
        Some(HallHit {
            hall: k,
            slice: bi,
            x,
            y,
            z_out,
            sd: sl.sd(x, y, tunnel_radius, axis_height).max(z_out),
        })
    }

    /// Within `margin` of the hall's volume (sideways, below, above, past its ends).
    pub fn near(&self, p: DVec3, margin: f64) -> bool {
        let m = DVec3::splat(margin);
        if p.cmplt(self.lo - m).any() || p.cmpgt(self.hi + m).any() {
            return false;
        }
        self.local(p, 0, 0.0, 0.0).is_some_and(|hit| {
            let sl = &self.slices[hit.slice];
            hit.z_out <= margin
                && (hit.x - sl.t * sl.x_off).abs() <= sl.half_width + margin
                && hit.y >= -sl.depth - margin
                && hit.y <= sl.height + margin
        })
    }
}

/// Where a segment's track opens up, for its dressing (the bed, the trestle and its lamps, the
/// floor under them): the layout's sky cuts by arc length and, with a hall map, the world
/// halls the segment owns or runs inside (R10 item 16); without one (the greybox, tests), the
/// layout's caverns by arc length as before. Derefs to the layout for everything else.
pub struct Opens<'a> {
    pub space: &'a SpaceLayout,
    pub halls: Option<&'a HallMap>,
    /// Each segment's hall stretches over its whole length, computed once (the bed asks at
    /// every ring, and every window must see the same stretches: the trestle's bents and
    /// lamps are placed from their ends).
    cache: std::cell::RefCell<std::collections::HashMap<SegmentId, Vec<Span>>>,
    /// Whether the segment last asked about rides on timber (`density::segment_timbered`, a
    /// scan of its samples the bed's builder would otherwise repeat for every ring).
    carry: std::cell::Cell<Option<((SegmentId, usize), bool)>>,
}

impl std::ops::Deref for Opens<'_> {
    type Target = SpaceLayout;
    fn deref(&self) -> &SpaceLayout {
        self.space
    }
}

/// Trestle bents under a cavern crossing, every this many metres (SPEC §6: "bents every
/// 4 m").
pub const BENT_SPACING: f64 = 4.0;

/// The trestle's bents across a cavern span: `n + 1` bents from `sp.s0` to `sp.s1` at this
/// pitch (near [`BENT_SPACING`]). The lamps stand on these (`track::build_lamps`).
pub fn bent_pitch(sp: &Span) -> (f64, u64) {
    let n = ((sp.s1 - sp.s0) / BENT_SPACING).ceil().max(1.0);
    ((sp.s1 - sp.s0) / n, n as u64)
}

/// A run inside another track's hall that is under way where the piece starts (`s_lo`: past a
/// switch in the hall the way that does not own it) keeps to the row of frames the hall's own
/// trestle stands in: from the row's first frame to the one nearest the run's end. A row of its
/// own from the joint put its frames beside and inside the other way's (fault hunt, 2026-12-24).
fn on_the_row(halls: &HallMap, run: Span, s_lo: f64) -> Span {
    let row = (halls.halls.iter())
        .map(|h| h.span)
        .find(|sp| sp.index == run.index && sp.s0 < run.s0 && sp.s1 > run.s0);
    let Some(row) = row.filter(|_| run.s0 <= s_lo) else {
        return run;
    };
    let (pitch, _) = bent_pitch(&row);
    let bays = ((run.s1 - row.s0 - 0.5) / pitch).ceil().max(1.0);
    let on = Span {
        s0: row.s0,
        // (A hair short, or bays of four metres exactly could count as one more.)
        s1: row.s0 + bays * pitch - 1e-6,
        ..run
    };
    if bent_pitch(&on).1 == bays as u64 {
        on
    } else {
        run
    }
}

/// Sampling step for a segment's runs inside another track's hall, metres.
const RUN_STEP: f64 = 1.0;

/// The runs of `seg` inside other tracks' halls, over the whole segment: sampled every
/// [`RUN_STEP`] from its start, a run from its first sample inside to its last.
fn runs_inside(halls: &HallMap, seg: &Segment) -> Vec<Span> {
    let mut out = Vec::new();
    if !halls.halls.iter().any(|h| !h.owners.contains(&seg.id)) {
        return out;
    }
    let (lo, hi) = (seg.s_start(), seg.s_end());
    let mut run: Option<(f64, f64, u64)> = None;
    let mut close = |run: &mut Option<(f64, f64, u64)>| {
        if let Some((a, b, k)) = run.take() {
            if b > a {
                out.push(Span {
                    kind: SpaceKind::Cavern,
                    s0: a,
                    s1: b,
                    index: k,
                });
            }
        }
    };
    let mut s = lo;
    loop {
        let f = seg.eval(s);
        match halls.dress_hall(seg.id, s, f.pos) {
            Some(hit) => {
                let k = halls.halls[hit.hall].span.index;
                match &mut run {
                    Some(r) if r.2 == k => r.1 = s,
                    _ => {
                        close(&mut run);
                        run = Some((s, s, k));
                    }
                }
            }
            _ => close(&mut run),
        }
        if s >= hi {
            break;
        }
        s = (s + RUN_STEP).min(hi);
    }
    close(&mut run);
    out
}

impl<'a> Opens<'a> {
    pub fn new(space: &'a SpaceLayout, halls: Option<&'a HallMap>) -> Self {
        Self {
            space,
            halls,
            cache: Default::default(),
            carry: Default::default(),
        }
    }

    /// Whether `seg` rides on timber instead of the ballast bed
    /// ([`crate::density::segment_timbered`], remembered for the segment last asked about).
    pub fn timbered(&self, seg: &Segment) -> bool {
        let key = (seg.id, seg.samples.len());
        match self.carry.get() {
            Some((k, v)) if k == key => v,
            _ => {
                let v = crate::density::segment_timbered(seg);
                self.carry.set(Some((key, v)));
                v
            }
        }
    }

    /// The layout alone (no world halls): caverns by arc length.
    pub fn plain(space: &'a SpaceLayout) -> Self {
        Self::new(space, None)
    }

    /// The cavern stretches of `seg` that overlap `s_lo..s_hi`, each whole (never clipped to
    /// the window, so every caller places the trestle's bents and lamps from the same ends):
    /// the spans of the halls it owns and its runs inside other tracks' halls (each a [`Span`]
    /// on its own arc length, with the hall's span index).
    pub fn caverns(&self, seg: &Segment, s_lo: f64, s_hi: f64) -> Vec<Span> {
        let Some(halls) = self.halls else {
            return self
                .space
                .open_spans(s_lo, s_hi)
                .into_iter()
                .filter(|sp| sp.kind == SpaceKind::Cavern)
                .collect();
        };
        let mut cache = self.cache.borrow_mut();
        let all = cache
            .entry(seg.id)
            .or_insert_with(|| Self::stretches(halls, seg));
        all.iter()
            .filter(|sp| sp.s1 >= s_lo && sp.s0 <= s_hi)
            .copied()
            .collect()
    }

    /// [`Self::caverns`] computed over the whole of `seg`: the spans of the halls it owns and
    /// its runs inside other tracks' halls.
    fn stretches(halls: &HallMap, seg: &Segment) -> Vec<Span> {
        let (s_lo, s_hi) = (seg.s_start(), seg.s_end());
        // The halls it owns, and a hall whose owner chain starts or ends at this segment's end
        // or start within the bed taper's reach (its mouth's taper reaches over the joint).
        let (p0, p1) = (seg.eval(s_lo).pos, seg.eval(s_hi).pos);
        let joined = |h: &WorldHall| {
            h.slices.first().is_some_and(|f| f.pos.distance(p1) < 3.0)
                || h.slices.last().is_some_and(|l| l.pos.distance(p0) < 3.0)
        };
        let mut out: Vec<Span> = halls
            .halls
            .iter()
            .filter(|h| {
                (h.owners.contains(&seg.id) || joined(h)) && h.span.s1 >= s_lo && h.span.s0 <= s_hi
            })
            .map(|h| h.span)
            .collect();
        out.dedup_by_key(|sp| sp.index);
        // A run inside a hall of a span the piece already has whole (the other branch of a
        // fork that owns or joins a second hall of the same span) is part of that stretch:
        // one trestle, not two over each other.
        let whole = out.clone();
        out.extend(
            (runs_inside(halls, seg).into_iter())
                .filter(|r| {
                    !whole
                        .iter()
                        .any(|sp| sp.index == r.index && sp.s0 <= r.s0 && sp.s1 >= r.s1)
                })
                .map(|r| on_the_row(halls, r, s_lo)),
        );
        out.sort_by(|a, b| a.s0.total_cmp(&b.s0));
        out
    }

    /// The open kind at `s` on `seg`: a sky cut by arc length, a cavern where the segment owns
    /// a hall or runs inside one.
    pub fn open_kind(&self, seg: &Segment, s: f64) -> Option<SpaceKind> {
        if let Some(sp) = self.space.open_at(s) {
            if sp.kind == SpaceKind::Sky || self.halls.is_none() {
                return Some(sp.kind);
            }
        }
        self.caverns(seg, s, s)
            .iter()
            .any(|sp| sp.contains(s))
            .then_some(SpaceKind::Cavern)
    }

    /// The section around `seg`'s rails at `s` (the floor under them for the ground's fallback):
    /// the layout's where the segment owns its hall or is in a sky cut, the hall's (its floor
    /// measured from these rails) inside another track's hall, plain tunnel otherwise.
    pub fn section(&self, seg: &Segment, s: f64) -> Section {
        let sec = self.space.section_at(s);
        let Some(halls) = self.halls else {
            return sec;
        };
        if sec.kind == SpaceKind::Sky || halls.halls.is_empty() {
            return sec;
        }
        let f = seg.eval(s.clamp(seg.s_start(), seg.s_end()));
        let place = halls.place(seg.id, s, f.pos, 0.0);
        if matches!(place, HallPlace::Owner { t, .. } if t > 0.0) {
            return sec;
        }
        match halls.dress_hall(seg.id, s, f.pos) {
            Some(hit) => {
                let sl = &halls.halls[hit.hall].slices[hit.slice];
                Section {
                    kind: SpaceKind::Cavern,
                    t: sl.t,
                    half_width: sl.half_width,
                    // `t * depth` is the floor under these rails.
                    depth: (hit.y + sl.t * sl.depth) / sl.t.max(1e-6),
                    height: sl.height - hit.y,
                    x_off: sl.x_off,
                    span: None,
                }
            }
            _ if matches!(place, HallPlace::Owner { .. }) => sec,
            _ if sec.kind == SpaceKind::Cavern => Section::TUNNEL,
            _ => sec,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::space::SpaceParams;
    use crate::track::{PlanParams, Planner};

    fn planned(seed: u64, dist: f64) -> (Track, SpaceLayout) {
        let mut track = Track::new();
        let mut planner = Planner::new(seed, PlanParams::default());
        planner.plan_to(&mut track, dist);
        let space = *planner.space();
        (track, space)
    }

    fn params() -> crate::density::DensityParams {
        crate::density::DensityParams::default()
    }

    fn map(track: &Track, space: &SpaceLayout) -> HallMap {
        let p = params();
        HallMap::from_track(
            track,
            space,
            p.tunnel_radius,
            p.axis_height,
            p.cavern_noise + 0.5,
        )
    }

    /// One hall per span and branch chain; a hall is placed once, by the first track planned
    /// through it; no track that starts inside or beside a hall places a second one over it.
    #[test]
    fn a_world_hall_is_placed_once_by_its_first_track() {
        let mut seen_inside = 0;
        for seed in [14519638718076575443u64, 1, 4, 7, 42] {
            let (track, space) = planned(seed, 3_000.0);
            let m = map(&track, &space);
            assert!(!m.halls.is_empty(), "seed {seed}: no hall in 3 km");
            for (a, ha) in m.halls.iter().enumerate() {
                assert!(!ha.slices.is_empty());
                // Slices follow the owner chain without gaps.
                for w in ha.slices.windows(2) {
                    assert!(
                        (w[1].s - w[0].s - SLICE_SPACING).abs() < 1e-6,
                        "seed {seed} hall {a}"
                    );
                }
                // Two halls of one span never overlap: their rails are more than a hall
                // width apart.
                for hb in m
                    .halls
                    .iter()
                    .skip(a + 1)
                    .filter(|h| h.span.index == ha.span.index)
                {
                    let d = ha
                        .slices
                        .iter()
                        .flat_map(|x| hb.slices.iter().map(move |y| x.pos.distance(y.pos)))
                        .fold(f64::INFINITY, f64::min);
                    assert!(
                        d > ha.slices[0].half_width,
                        "seed {seed}: halls of span {} {d:.1} m apart",
                        ha.span.index
                    );
                }
            }
            for seg in track.segments() {
                let mut s = seg.s_start();
                while s <= seg.s_end() {
                    let f = seg.eval(s);
                    if let HallPlace::Inside { .. } = m.place(seg.id, s, f.pos, 0.0) {
                        seen_inside += 1;
                    }
                    s += 4.0;
                }
            }
        }
        assert!(seen_inside > 0, "no track ran through another's hall");
    }

    /// The map depends only on the plan order: built segment by segment, it equals the map of
    /// the whole track (the streaming game and a static field agree).
    #[test]
    fn the_hall_map_is_the_same_streamed_or_whole() {
        let (track, space) = planned(14519638718076575443, 3_000.0);
        let whole = map(&track, &space);
        let p = params();
        let mut streamed = HallMap::new(p.tunnel_radius, p.axis_height, p.cavern_noise + 0.5);
        for seg in track.segments() {
            streamed.observe_segment(seg, &space);
            streamed.observe_segment(seg, &space);
        }
        assert_eq!(whole.halls.len(), streamed.halls.len());
        for (a, b) in whole.halls.iter().zip(&streamed.halls) {
            assert_eq!(a.owners, b.owners);
            assert_eq!(a.slices, b.slices);
        }
    }

    /// A track inside another's hall makes no pills there, and its rails are in air with the
    /// tub's headroom: the owner's hall carves the space.
    #[test]
    fn a_track_inside_a_world_hall_rides_in_its_air() {
        let mut checked = 0;
        for seed in [14519638718076575443u64, 1, 4, 7, 42] {
            let (track, _space) = planned(seed, 3_000.0);
            let field = crate::density::DensityField::new_with_space(
                &track,
                seed,
                params(),
                SpaceParams::default(),
            );
            let m = &field.carve.halls;
            for seg in track.segments() {
                let pills = field.carve.segment_pills(seg.id).unwrap_or(&[]);
                let mut s = seg.s_start();
                while s <= seg.s_end() {
                    let f = seg.eval(s);
                    if let HallPlace::Inside { hall, .. } = m.place(seg.id, s, f.pos, 0.0) {
                        // Plan order decides: a piece planned before the hall's first owner
                        // (the parent whose last sample is the hall's first slice) keeps the
                        // pills it made.
                        let order = |id: SegmentId| track.segments().position(|x| x.id == id);
                        if order(seg.id) < order(m.halls[hall].owners[0]) {
                            s += 2.0;
                            continue;
                        }
                        assert!(
                            !pills.iter().any(|p| (p.s - s).abs() < 0.01),
                            "seed {seed}: a pill at s {s:.1} inside a hall"
                        );
                        let (right, up) = crate::density::level_basis(f.tangent);
                        for (x, y) in [(0.0, 0.3), (0.9, 0.3), (-0.9, 0.3), (0.0, 1.6)] {
                            let q = f.pos + right * x + up * y;
                            let d = field.density(q);
                            assert!(d < 0.0, "seed {seed} s {s:.1}: rock {d:.2} at ({x}, {y})");
                        }
                        checked += 1;
                    }
                    s += 2.0;
                }
            }
        }
        assert!(checked > 20, "{checked} points inside halls");
    }

    /// The dressing asks for a segment's cavern stretches chunk by chunk and ring by ring: the
    /// stretch a track runs inside another track's hall must be the same whatever window asks
    /// (the trestle's bents and the lamps on them are placed from its ends), and the open kind
    /// in it is a cavern (no wall lamp hangs in a hall).
    #[test]
    fn the_runs_inside_a_hall_do_not_depend_on_the_window_asked() {
        let mut runs = 0;
        for seed in [14519638718076575443u64, 1, 4, 7, 42] {
            let (track, space) = planned(seed, 3_000.0);
            let m = map(&track, &space);
            let opens = Opens::new(&space, Some(&m));
            for seg in track.segments() {
                let whole = opens.caverns(seg, seg.s_start(), seg.s_end());
                let owned = |sp: &Span| {
                    m.halls
                        .iter()
                        .any(|h| h.owners.contains(&seg.id) && h.span == *sp)
                };
                for run in whole.iter().filter(|sp| !owned(sp)) {
                    runs += 1;
                    let mid = (run.s0 + run.s1) * 0.5;
                    assert_eq!(
                        opens.open_kind(seg, mid),
                        Some(SpaceKind::Cavern),
                        "seed {seed}: s {mid:.1} inside a hall is not open"
                    );
                    // Chunk-sized windows and the bed's ring windows over the run.
                    for (len, step) in [(30.0, 30.0), (5.0, 3.7)] {
                        let mut a = seg.s_start();
                        while a < seg.s_end() {
                            let b = a + len;
                            if b > run.s0 && a < run.s1 {
                                let got = opens.caverns(seg, a, b);
                                assert!(
                                    got.contains(run),
                                    "seed {seed}: window {a:.1}-{b:.1} of the run {:.1}-{:.1} gave {got:?}",
                                    run.s0,
                                    run.s1
                                );
                            }
                            a += step;
                        }
                    }
                }
            }
        }
        assert!(runs >= 3, "{runs} runs inside halls");
    }

    /// Diagnostic: the halls of the note 10 seed and where every segment through a cavern
    /// span stands.
    #[test]
    #[ignore]
    fn print_halls_of_the_note_10_seed() {
        let (track, space) = planned(14519638718076575443, 2_400.0);
        let p = crate::density::DensityParams::default();
        let m = HallMap::from_track(
            &track,
            &space,
            p.tunnel_radius,
            p.axis_height,
            p.cavern_noise + 0.5,
        );
        for (k, h) in m.halls.iter().enumerate() {
            println!(
                "hall {k}: span {} {:.0}-{:.0}, {} owners, {} slices",
                h.span.index,
                h.span.s0,
                h.span.s1,
                h.owners.len(),
                h.slices.len()
            );
        }
        for (a, ha) in m.halls.iter().enumerate() {
            let owners: Vec<String> = ha
                .owners
                .iter()
                .filter_map(|id| track.segment_by_id(*id))
                .map(|sg| format!("{} {} {:.0}", sg.info.index, sg.piece.name(), sg.s_start()))
                .collect();
            println!("hall {a} owners: {owners:?}");
            for (b, hb) in m.halls.iter().enumerate().skip(a + 1) {
                if ha.span.index != hb.span.index {
                    continue;
                }
                let d = ha
                    .slices
                    .iter()
                    .flat_map(|x| hb.slices.iter().map(move |y| x.pos.distance(y.pos)))
                    .fold(f64::INFINITY, f64::min);
                println!(
                    "  halls {a} and {b}: closest rails {d:.1} m (half-widths {:.1} / {:.1})",
                    ha.slices[0].half_width, hb.slices[0].half_width
                );
            }
        }
        for seg in track.segments() {
            let spans = space.open_spans(seg.s_start(), seg.s_end());
            if !spans.iter().any(|sp| sp.kind == SpaceKind::Cavern) {
                continue;
            }
            let mut line = format!(
                "seg {} {} {:.0}-{:.0} stub {}:",
                seg.info.index,
                seg.piece.name(),
                seg.s_start(),
                seg.s_end(),
                seg.stub
            );
            let mut s = seg.s_start();
            while s <= seg.s_end() {
                let f = seg.eval(s);
                let pl = m.place(seg.id, s, f.pos, 0.0);
                let c = match pl {
                    HallPlace::Owner { .. } => 'O',
                    HallPlace::Inside { .. } => 'I',
                    HallPlace::Near => 'n',
                    HallPlace::Clear => '.',
                };
                line.push(c);
                s += 4.0;
            }
            println!("{line}");
        }
    }
}
