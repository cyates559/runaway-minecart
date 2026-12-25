//! Zoomed out and looking round, the rider sees more of a place than from the usual spot
//! behind the cart (`Sights::from`). So that a picture keeps
//! to its triangles, all of the place turns coarse nearer to the eye while the eye is out
//! there: by and by as it goes out, and back again. The usual view stays as fine as it is.

use bevy::camera::visibility::VisibilityRange;
use bevy::prelude::*;

use super::camera::{ChaseCamera, Showroom};
use super::derail::Crash;
use super::place::{range, Place, FAR};
use super::world::WorldOffset;

/// From how far off to how far something of a copy of the place is shown, metres, seen from
/// the usual spot.
#[derive(Component, Clone, Copy)]
pub struct Shown {
    pub copy: usize,
    pub from: f32,
    pub to: f32,
}

impl Shown {
    /// With all distances taken times `k`. What is shown to the very end is so whatever `k`.
    pub fn times(&self, k: f32) -> VisibilityRange {
        let to = if self.to < FAR { self.to * k } else { self.to };
        range(self.from * k, to)
    }
}

/// How fast the distances may change, times a second.
const PER_S: f32 = 1.5;

/// `now` on its way to `want`, `dt` seconds later.
fn toward(now: f32, want: f32, dt: f32) -> f32 {
    now + (want - now).clamp(-PER_S * dt, PER_S * dt)
}

/// The factor as it is put to use: in hundredths. The engine keeps every distinct
/// `VisibilityRange` there ever was in a table of 65,535 and frees none; when that is full,
/// things come and go at wrong distances, or not at all. A factor that glides freely makes new
/// ones in every frame and fills it within one ride. A hundredth is less than the eye can tell.
fn in_steps(k: f32) -> f32 {
    (k * 100.0).round() / 100.0
}

#[allow(clippy::too_many_arguments)]
pub fn coarsen(
    place: Res<Place>,
    crash: Res<Crash>,
    showroom: Res<Showroom>,
    cli: Res<crate::CliOptions>,
    offset: Res<WorldOffset>,
    time: Res<Time<Real>>,
    camera: Single<&Transform, With<ChaseCamera>>,
    mut parts: Query<(&Shown, &mut VisibilityRange)>,
    mut was: Local<Option<[f32; 2]>>,
) {
    // (Who flies about on their own looks closely.)
    let free = crash.active() || showroom.on || !cli.views.is_empty();
    let eye = offset.0 + camera.translation.as_dvec3();
    let old = was.unwrap_or([1.0; 2]);
    let now: [f32; 2] = std::array::from_fn(|copy| {
        let want = if free { 1.0 } else { place.coarser(copy, eye) };
        toward(old[copy], want, time.delta_secs())
    });
    if now == old {
        return;
    }
    *was = Some(now);
    let (old, now) = (old.map(in_steps), now.map(in_steps));
    if now == old {
        return;
    }
    for (shown, mut at) in &mut parts {
        if now[shown.copy] != old[shown.copy] {
            *at = shown.times(now[shown.copy]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_gets_there_and_does_not_jump() {
        let mut k = 1.0;
        for _ in 0..60 {
            let next = toward(k, 0.5, 1.0 / 60.0);
            assert!((next - k).abs() <= PER_S / 60.0 + 1e-6 && next >= 0.5);
            k = next;
        }
        assert_eq!(k, 0.5);
        assert_eq!(toward(0.5, 1.0, 10.0), 1.0);
    }

    /// The last size reaches the end of all drawing, however coarse; and sizes that follow on
    /// each other still do.
    #[test]
    fn nothing_is_missing_between_two_sizes() {
        let of = |from, to| Shown { copy: 0, from, to };
        for k in [1.0, 0.7, 0.4] {
            let (near, far) = (of(0.0, 32.0).times(k), of(32.0, FAR).times(k));
            assert_eq!(near.end_margin, far.start_margin);
            assert_eq!(near.start_margin, 0.0..0.0);
            assert_eq!(far.end_margin, of(0.0, FAR).times(1.0).end_margin);
        }
    }

    /// However long one rides and looks round, the engine's table of distances never fills.
    #[test]
    fn it_makes_few_distances() {
        use std::collections::HashSet;
        // More details than a place has, and every kind of thing (`spawn_place`).
        let all: Vec<Shown> = (0..=44)
            .flat_map(|i| {
                let d = 0.8 + 0.025 * i as f32;
                let of = |from, to| Shown { copy: 0, from, to };
                [
                    of(0.0, 32.0 * d),
                    of(32.0 * d, 64.0 * d),
                    of(64.0 * d, FAR),
                    of(0.0, 26.0 * d),
                    of(26.0 * d, FAR),
                ]
            })
            .collect();
        let count = |put: fn(f32) -> f32| {
            // Zoomed out and in, no two frames alike.
            let ks = (0..2_000).map(|i| put(0.4 + 0.6 * i as f32 / 2_000.0));
            let made: HashSet<_> = ks
                .flat_map(|k| all.iter().map(move |s| s.times(k)))
                .collect();
            made.len()
        };
        assert!(count(|k| k) > 65_535, "this would have shown it");
        let made = count(in_steps);
        assert!(made < 20_000, "{made}");
    }
}
