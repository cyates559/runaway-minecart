//! The camera of a ride: where the eye is (user, 2026-12-25: "it honestly needs to center on
//! the cart", "lets add the ability to zoom somehow").
//!
//! - **The cart is in the middle of the picture, always.** Everything here is reckoned from the
//!   cart as it is now; only the arm from it to the eye is smoothed. (Until then the point looked
//!   at and the eye each followed the cart, 2 m and 1.5 m behind it at 18 m/s.)
//! - **In a drift a fixed limit holds the eye** (the greybox tube), not the rock: under a rough
//!   ceiling it would bob (user, 2026-12-15).
//! - **In the open the arm has its full length**, also when the rider looks round. How far the
//!   eye may leave the tube is what the rock leaves free less [`SPARE`], which is nothing in any
//!   drift, however rough. It is looked up along the track ahead, so that the eye is back in
//!   time for the mouth of the next drift.
//! - Rock between the cart and the eye pulls the eye in along the arm. Only what is between them:
//!   rock beside the arm does not count, or every narrow spot the cart comes through would snap
//!   the eye to it (the first build did, four times a lap).

use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::math::DVec3;
use bevy::prelude::*;
use minecart_gen::track::{Frame, Track};

use super::camera::{clamp_in_tube, level_up, wall_reach, CameraTuning, Walls};
use super::world::WorldOffset;

/// The eye is never farther from the cart than this, metres, however far it is zoomed out. (What
/// a place of the new mine leaves out because no rider can see it goes by this number:
/// `mine/rock/sight.rs`.)
pub const FARTHEST: f64 = 12.0;
/// How far the rider can zoom: times the usual arm.
pub const ZOOM: (f64, f64) = (0.45, 1.7);

/// How much more rock-free room than it needs the eye must have outside the tube, metres: a
/// drift's own roughness and what the eye keeps from the rock.
const SPARE: f32 = 2.0;
/// No lower over the rails than this, metres.
const LOWEST: f32 = 0.5;
/// The way ahead is looked at for this long, seconds, at so many places, and no shorter than so
/// many metres.
const AHEAD: (f64, usize, f64) = (1.0, 8, 3.0);
/// Only every so manieth of them is looked at in a frame, the others in the next ones: rock is
/// slow to ask, and 30 ms are half a metre of the way.
const QUARTERS: usize = 4;
/// How fast the eye comes back towards the tube for what is ahead, m/s; at the most, for what
/// the prediction missed; and how fast it goes out again, per second.
const COME_IN: f32 = 5.0;
const HURRY: f32 = 12.0;
const GO_OUT: f32 = 1.5;
/// The eye stops this far before rock that comes between, metres.
const SHORT: f32 = 0.5;
/// Nearer to the rock than this it is as good as in it, metres.
const CLOSE: f64 = 0.2;
/// And out of it it goes in steps of this, metres.
const BACK_OFF: f32 = 0.25;

/// What the ride's camera is made from in every frame.
pub struct Ways<'a> {
    pub track: &'a Track,
    pub offset: &'a WorldOffset,
    pub tune: &'a CameraTuning,
    /// How much narrower the tube is where there is rock.
    pub tube_extra: f32,
    /// The rock, if there is any but the tube.
    pub rock: Option<Walls<'a>>,
}

/// The rider's own wishes: how they look round (rad) and the zoom (1 is the usual arm).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f64,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.0,
            zoom: 1.0,
        }
    }
}

/// What it remembers from frame to frame.
#[derive(Debug, Clone, Copy, Default)]
pub struct RideEye {
    /// From the cart to where the eye would like to be; `None` before the first frame.
    arm: Option<Vec3>,
    /// How far outside the tube the eye may be, metres.
    room: f32,
    /// How far from the cart rock lets it be, metres.
    reach: f32,
    /// What the way ahead allows of either, by quarters of it ([`QUARTERS`]), and whose turn it
    /// is to be looked at.
    ahead: [(f32, f32); QUARTERS],
    turn: usize,
}

/// Where the eye would like to be, and the nearest spot to that in the tube.
struct Wish {
    cart: Vec3,
    tube: Vec3,
    open: Vec3,
}

impl Ways<'_> {
    /// The arm from a point over the rails to the eye, for a cart at `s`: behind the cart as
    /// seen from the track a little ahead, swung by the rider's look round.
    fn arm(&self, frame: &Frame, s: f64, v: f64, look: &Look) -> Vec3 {
        let tune = self.tune;
        let up = level_up(frame.tangent);
        let cart = frame.pos + up * CART;
        let ahead = (tune.look_base + tune.look_per_mps * v).min(tune.look_max);
        let ahead = self.track.eval(s + ahead).unwrap_or(*frame);
        let mut dir = ahead.pos - cart;
        dir -= up * dir.dot(up);
        let dir = dir.try_normalize().unwrap_or(frame.tangent);
        // The faster, the farther behind: the pull of speed the eye always had by trailing.
        let back = (tune.arm_back + v / tune.pos_rate as f64) * look.zoom;
        // Zoomed out it goes back, not up: the usual height is as much as a drift has.
        let up_by = tune.arm_up * look.zoom.min(1.0).powf(0.6);
        let arm = up * up_by - dir * back;
        let arm = arm.clamp_length_max(FARTHEST.max(tune.arm_back)).as_vec3();
        let arm = Quat::from_rotation_y(-look.yaw) * arm;
        let right = Vec3::Y.cross(arm).normalize_or_zero();
        if right == Vec3::ZERO {
            return arm;
        }
        Quat::from_axis_angle(right, -look.pitch) * arm
    }

    fn cart(&self, frame: &Frame) -> Vec3 {
        (self.offset).render(frame.pos + level_up(frame.tangent) * CART)
    }

    /// The track beside a point near a cart at `s`.
    fn beside(&self, p: Vec3, frame: &Frame, s: f64) -> Frame {
        let p = self.offset.0 + p.as_dvec3();
        let mut at = s + (p - frame.pos).dot(frame.tangent);
        let mut f = *frame;
        for _ in 0..4 {
            let Some(there) = self.track.eval(at) else {
                break;
            };
            f = there;
            at += (p - f.pos).dot(f.tangent).clamp(-2.0, 2.0);
        }
        f
    }

    fn wish(&self, frame: &Frame, s: f64, arm: Vec3) -> Wish {
        let cart = self.cart(frame);
        let p = cart + arm;
        let beside = self.beside(p, frame, s);
        // Never lower than the cart's wheels, or the ties and timber would come between.
        let up = level_up(beside.tangent).as_vec3();
        let over = (p - self.offset.render(beside.pos)).dot(up);
        let open = p + up * (LOWEST - over).max(0.0);
        let tube = clamp_in_tube(open, &beside, self.offset, self.tube_extra);
        Wish { cart, tube, open }
    }

    /// How far one may go from a spot towards another before there is rock, metres, looked for
    /// until `more` past it; `None` if there is none.
    fn free(&self, from: Vec3, to: Vec3, more: f32) -> Option<f32> {
        let rock = self.rock.as_ref()?;
        let way = to - from;
        let len = way.length();
        if len < 1e-3 {
            return None;
        }
        wall_reach(from + way * ((len + more) / len), from, self.offset, rock)
    }

    /// Whether a spot is in the rock or as good as. (Asked all round it: a place's depth is no
    /// distance near its rails, it stays at a hand for many metres with no rock there.)
    fn in_rock(&self, p: Vec3) -> bool {
        let p = self.offset.0 + p.as_dvec3();
        match &self.rock {
            Some(Walls::Place { place, .. }) => {
                let near = place.depth(p) > -3.0 * CLOSE;
                let round = [DVec3::X, DVec3::Y, DVec3::Z];
                let mut round = round.iter().flat_map(|d| [*d * CLOSE, *d * -CLOSE]);
                near && (place.depth(p) > 0.0 || round.any(|d| place.depth(p + d) > 0.0))
            }
            Some(Walls::Rock { field, margin }) => field.density_smooth(p) > -margin,
            _ => false,
        }
    }

    /// The eye for a cart at `s` going `v`, `dt` after the last one.
    pub fn eye(&self, mind: &mut RideEye, s: f64, v: f64, look: &Look, dt: f32) -> Option<Vec3> {
        let frame = self.track.eval(s)?;
        let k = |rate: f32| 1.0 - (-rate * dt).exp();
        let want = self.arm(&frame, s, v, look);
        let arm = match mind.arm {
            None => want,
            // (Turned and lengthened, not cut across: a quick look round would dip to the cart.)
            Some(was) => {
                let k = k(self.tune.pos_rate);
                let len = was.length() + (want.length() - was.length()) * k;
                was.lerp(want, k).normalize_or(want.normalize()) * len
            }
        };
        let first = mind.arm.replace(arm).is_none();
        let now = self.wish(&frame, s, arm);
        if self.rock.is_none() {
            return Some(now.tube);
        }
        let room = |w: &Wish| Some((self.free(w.tube, w.open, SPARE)? - SPARE).max(0.0));
        let ease = |was: f32, to: f32| {
            if first {
                to
            } else if to < was {
                to.max(was - HURRY * dt)
            } else {
                was + (to - was) * k(GO_OUT)
            }
        };
        // The same for the next second of track: what comes there may be as much nearer as the
        // eye comes in until then.
        let speed = v.max(AHEAD.2 / AHEAD.0);
        let look_ahead = |quarter: usize, out: f32| {
            let mut most = (FARTHEST as f32, FARTHEST as f32);
            for i in (quarter + 1..=AHEAD.1).step_by(QUARTERS) {
                let t = AHEAD.0 * i as f64 / AHEAD.1 as f64;
                let s = s + speed * t;
                let Some(f) = self.track.eval(s) else { break };
                let w = self.wish(&f, s, self.arm(&f, s, v, look));
                let later = |free: Option<f32>| free.map_or(f32::MAX, |m| m + COME_IN * t as f32);
                most.0 = most.0.min(later(room(&w)));
                most.1 = most.1.min(later(self.sight(&w, out)));
            }
            most
        };
        for quarter in 0..QUARTERS {
            if first || quarter == mind.turn {
                mind.ahead[quarter] = look_ahead(quarter, mind.room.min(FARTHEST as f32));
            }
        }
        mind.turn = (mind.turn + 1) % QUARTERS;
        let least = |of: fn(&(f32, f32)) -> f32| mind.ahead.iter().map(of).fold(f32::MAX, f32::min);
        let (rooms, sights) = (least(|a| a.0), least(|a| a.1));

        // Out of the tube, and no rock between the cart and the eye.
        mind.room = ease(mind.room, room(&now).map_or(rooms, |r| r.min(rooms)));
        let here = self.sight(&now, mind.room);
        mind.reach = ease(mind.reach, here.map_or(sights, |r| r.min(sights)));
        // A pillar that flies past between the two is no matter; the eye itself is never in the
        // rock, whatever the pace says.
        let eye = now.out(mind.room);
        let mut at = (eye - now.cart).length().min(mind.reach);
        let spot = |at: f32| now.cart + (eye - now.cart).clamp_length_max(at);
        if self.in_rock(spot(at)) {
            at = here.map_or(at, |r| r.min(at));
            while at > SHORT && self.in_rock(spot(at)) {
                at -= BACK_OFF;
            }
            mind.reach = at;
        }
        Some(spot(at))
    }

    /// How far from the cart rock lets the eye be that is so far out of the tube, metres;
    /// `None` if there is none between them.
    fn sight(&self, w: &Wish, out: f32) -> Option<f32> {
        Some((self.free(w.cart, w.out(out), SHORT)? - SHORT).max(0.0))
    }
}

impl Wish {
    /// The eye, no farther out of the tube than that.
    fn out(&self, most: f32) -> Vec3 {
        self.tube + (self.open - self.tube).clamp_length_max(most)
    }
}

/// The middle of the cart over the rails, metres.
pub const CART: f64 = 0.8;

/// The middle of the cart as it is drawn: over the rails, moved with the body (on two wheels, in
/// a flight), which is taken up at once but for the smallest shakes.
pub fn middle(rails: Vec3, body: Vec3, moved: &mut Vec3, dt: f32) -> Vec3 {
    let k = 1.0 - (-25.0 * dt).exp();
    *moved += (body - rails - *moved) * k;
    rails + *moved
}

/// How far the rider has zoomed: 1 is the usual arm, less is nearer. Remembered for the next ride.
#[derive(Resource, Debug, Clone, Copy)]
pub struct Zoom {
    /// What is asked for.
    want: f64,
    pub now: f64,
    /// Changed and not yet written down.
    unsaved: bool,
}

impl Default for Zoom {
    fn default() -> Self {
        Self::at(1.0)
    }
}

impl Zoom {
    const KEY: &'static str = "camera_zoom";

    fn at(zoom: f64) -> Self {
        let zoom = zoom.clamp(ZOOM.0, ZOOM.1);
        Self {
            want: zoom,
            now: zoom,
            unsaved: false,
        }
    }

    /// `out`: how far out this frame, in e-foldings; the picture eases after it.
    fn step(&mut self, out: f64, dt: f64) {
        if out != 0.0 {
            self.want = (self.want * out.exp()).clamp(ZOOM.0, ZOOM.1);
            self.unsaved = true;
        }
        self.now += (self.want - self.now) * (1.0 - (-ZOOM_EASE * dt).exp());
    }
}

/// Zooming with a button held: from the usual arm to the farthest in half a second, all the way in
/// one and a half. A notch of the wheel is a tenth.
const ZOOM_RATE: f64 = 0.9;
const ZOOM_NOTCH: f64 = 0.1;
const ZOOM_EASE: f64 = 10.0;

/// The zoom of the last ride; a scripted run's own (`--zoom`), or its pictures would differ from
/// one PC to the next.
pub fn load_zoom(cli: Res<crate::CliOptions>, mut zoom: ResMut<Zoom>) {
    let saved = || crate::settings::get(Zoom::KEY).and_then(|v| v.parse().ok());
    let scripted = cli.hidden || cli.bot;
    let own = cli.zoom.or_else(|| if scripted { None } else { saved() });
    *zoom = Zoom::at(own.filter(|z: &f64| z.is_finite()).unwrap_or(1.0));
}

/// Zooming during a ride: the D-pad up is nearer and down farther, as are U and O (beside
/// I J K L, which look round), and the mouse wheel.
#[allow(clippy::too_many_arguments)]
pub fn zoom_ride(
    keys: Res<ButtonInput<KeyCode>>,
    wheel: Res<AccumulatedMouseScroll>,
    pads: Query<&Gamepad>,
    real: Res<Time<Real>>,
    paused: Res<super::world::Paused>,
    crash: Res<super::derail::Crash>,
    panel: Option<Res<super::tuning::TuningPanel>>,
    mut zoom: ResMut<Zoom>,
) {
    let dt = real.delta_secs_f64();
    let mut out = 0.0;
    // (Paused also in a menu, in F5 and under the note box.)
    if !paused.0 && !crash.active() {
        let pad = |b| {
            // (A thumb that leans with the D-pad slips up or down.)
            let leans =
                |p: &Gamepad| p.any_pressed([GamepadButton::DPadLeft, GamepadButton::DPadRight]);
            pads.iter().any(|p| p.pressed(b) && !leans(p))
        };
        let farther = keys.pressed(KeyCode::KeyO) || pad(GamepadButton::DPadDown);
        let nearer = keys.pressed(KeyCode::KeyU) || pad(GamepadButton::DPadUp);
        out = (f64::from(farther) - f64::from(nearer)) * ZOOM_RATE * dt;
        // The panel (F2) scrolls with the wheel.
        if !panel.is_some_and(|p| p.open) {
            out -= super::fly::notches(&wheel) as f64 * ZOOM_NOTCH;
        }
    }
    zoom.step(out, dt);
    if zoom.unsaved && out == 0.0 {
        zoom.unsaved = false;
        crate::settings::set(Zoom::KEY, &format!("{:.3}", zoom.want));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::camera::WALL_MARGIN;
    use crate::plugins::cart::player_params;
    use crate::plugins::track::{TUBE_AXIS_HEIGHT, TUBE_RADIUS};
    use minecart_gen::density::{DensityField, DensityParams};
    use minecart_gen::track::{PlanParams, Planner, RepeatingSource, TurtleState};
    use minecart_gen::yard::{plunges, Lap};

    const DT: f32 = 1.0 / 144.0;

    fn extra(d: &DensityParams) -> f32 {
        (d.wall_noise + d.radius_wobble + 0.5 * d.cell_size) as f32
    }

    fn ways<'a>(
        track: &'a Track,
        offset: &'a WorldOffset,
        tune: &'a CameraTuning,
        field: &'a DensityField,
        d: &DensityParams,
    ) -> Ways<'a> {
        Ways {
            track,
            offset,
            tune,
            tube_extra: extra(d),
            rock: Some(Walls::Rock {
                field,
                margin: WALL_MARGIN,
            }),
        }
    }

    /// What a ride of the camera was like, seen from the cart.
    #[derive(Debug, Default)]
    struct Ridden {
        /// The most the eye moved in a frame against the cart, metres, and how much it was
        /// shaken in all: the sum of the changes of that.
        step: f32,
        shaken: f32,
        /// How near the rock came, metres (below 0: in it).
        rock: f64,
        /// Every frame's distance from the cart, metres, and from the axis of the tube there.
        far: Vec<f32>,
    }

    fn ride(ways: &Ways, field: &DensityField, look: &Look, v: f64, s: (f64, f64)) -> Ridden {
        let mut out = Ridden {
            rock: f64::INFINITY,
            ..default()
        };
        let mut mind = RideEye::default();
        let (mut at, mut was, mut moved) = (s.0, None::<Vec3>, None::<Vec3>);
        while at < s.1 {
            at += v * DT as f64;
            let frame = ways.track.eval(at).unwrap();
            let eye = ways.eye(&mut mind, at, v, look, DT).unwrap();
            let arm = eye - ways.cart(&frame);
            if let Some(was) = was {
                let step = arm - was;
                out.step = out.step.max(step.length());
                out.shaken += moved.map_or(0.0, |m| (step - m).length());
                moved = Some(step);
            }
            was = Some(arm);
            out.far.push(arm.length());
            (out.rock) = out
                .rock
                .min(-field.density_smooth(ways.offset.0 + eye.as_dvec3()));
        }
        out
    }

    /// In a drift the fixed limit holds the eye, whatever the zoom and however the rider looks:
    /// never out of the tube, clear of the rock, and no shake from a rough roof (user,
    /// 2026-12-15: the eye bobbed with it).
    #[test]
    fn a_drift_holds_the_eye_still() {
        let mut track = Track::new();
        Planner::new(3, PlanParams::default()).plan_to(&mut track, 400.0);
        let d = DensityParams::default();
        let field = DensityField::new(&track, 3, d);
        let (offset, tune) = (WorldOffset::default(), CameraTuning::default());
        let ways = ways(&track, &offset, &tune, &field, &d);
        let bare = Ways { rock: None, ..ways };
        for zoom in [ZOOM.0, 1.0, ZOOM.1] {
            for (yaw, pitch) in [(0.0, 0.0), (1.4, 0.0), (0.0, 0.8), (-2.1, -0.9)] {
                let look = Look { yaw, pitch, zoom };
                let rock = ride(&ways, &field, &look, 13.0, (30.0, 140.0));
                let tube = ride(&bare, &field, &look, 13.0, (30.0, 140.0));
                eprintln!(
                    "zoom {zoom}, look {yaw} {pitch}: step {:.3} ({:.3} by the tube alone), shaken {:.2} ({:.2}), {:.2} m clear, {:.1} m from the cart at the end",
                    rock.step, tube.step, rock.shaken, tube.shaken, rock.rock, rock.far.last().unwrap()
                );
                assert!(rock.rock > WALL_MARGIN - 0.05, "{look:?}: {}", rock.rock);
                assert!(rock.shaken < tube.shaken + 0.3, "{look:?}");
                assert!(rock.step < tube.step + 0.03, "{look:?}");
            }
        }
    }

    /// In a cavern the eye goes round the cart at the arm's full length wherever there is room,
    /// and is back in the tube at the next drift's mouth without a jump.
    #[test]
    fn a_cavern_gives_the_arm_its_full_length() {
        let seed = 13466426571386268339u64;
        let mut track = Track::new();
        let mut planner = Planner::new(seed, PlanParams::default());
        planner.plan_to(&mut track, 2_100.0);
        let space = *planner.space();
        let d = DensityParams::default();
        let field = DensityField::new_with_space(&track, seed, d, space.params);
        let (offset, tune) = (WorldOffset::default(), CameraTuning::default());
        let ways = ways(&track, &offset, &tune, &field, &d);
        let mut full = 0;
        let mut spans = 0;
        for span in space.open_spans(100.0, 2_000.0) {
            spans += 1;
            for (yaw, pitch) in [(1.6, 0.0), (-1.6, 0.0), (0.0, 0.6)] {
                let look = Look {
                    yaw,
                    pitch,
                    zoom: 1.0,
                };
                let r = ride(&ways, &field, &look, 14.0, (span.s0 - 30.0, span.s1 + 30.0));
                let want = ways.arm(&track.eval(span.s0).unwrap(), span.s0, 14.0, &look);
                let long = r.far.iter().filter(|f| **f > 0.9 * want.length()).count();
                eprintln!(
                    "{:?} {:.0} to {:.0} m, look {yaw} {pitch}: the arm of {:.1} m is whole in {} of {} frames, step {:.3}, shaken {:.2}, {:.2} m clear",
                    span.kind, span.s0, span.s1, want.length(), long, r.far.len(), r.step, r.shaken, r.rock
                );
                assert!(r.rock > 0.2, "{:.2} m from the rock", r.rock);
                assert!(r.step < 0.2, "a jump of {:.2} m", r.step);
                full += usize::from(3 * long > r.far.len());
            }
        }
        assert!(spans > 0 && full > spans, "{full} of {spans} spans");
    }

    fn lap(lap: &Lap) -> Track {
        let mut track = Track::new();
        let start = TurtleState::new(glam::DVec3::ZERO, 0.0, lap.pitch_deg.to_radians());
        RepeatingSource::new(lap.pieces.clone(), start).extend_to(&mut track, lap.len);
        track
    }

    /// Over the plunges (round yard-1), ridden with the cart's own step: the eye never looks
    /// straight down, where the picture would flip over, and it stays out of the rock and
    /// behind the cart, at any zoom.
    #[test]
    fn it_rides_down_the_plunges() {
        let built = plunges::build();
        let track = lap(&built);
        let d = DensityParams::default();
        let field = DensityField::new(&track, 1, d);
        let (offset, tune) = (WorldOffset::default(), CameraTuning::default());
        let ways = ways(&track, &offset, &tune, &field, &d);
        let sim = player_params();
        for zoom in [ZOOM.0, 1.0, ZOOM.1] {
            let look = Look { zoom, ..default() };
            let mut mind = RideEye::default();
            let mut st = minecart_sim::CartState::at_speed(12.0, plunges::SPEED);
            for mark in &built.marks {
                let (mut down, mut near, mut far, mut rock) = (0.0f32, f32::MAX, 0.0f32, f64::MIN);
                while st.s < mark.s1 + 30.0 {
                    assert!(st.v > 5.0, "the cart stands at {:.0} m", st.s);
                    minecart_sim::step(&mut st, &Default::default(), &sim, &track, 1.0 / 120.0);
                    let frame = track.eval(st.s).unwrap();
                    let eye = ways.eye(&mut mind, st.s, st.v, &look, 1.0 / 120.0).unwrap();
                    let arm = ways.cart(&frame) - eye;
                    let dir = arm.normalize();
                    let level = Vec3::new(frame.tangent.x as f32, 0.0, frame.tangent.z as f32);
                    assert!(dir.dot(level) > 0.0, "it flips over at {:.0} m", st.s);
                    down = down.max((-dir.y).asin().to_degrees());
                    near = near.min(arm.length());
                    far = far.max(arm.length());
                    rock = rock.max(field.density_smooth(eye.as_dvec3()));
                }
                eprintln!(
                    "zoom {zoom}, {}: looks down {down:.0} degrees at the most, {near:.1} to {far:.1} m from the cart, {:.2} m clear of rock",
                    mark.words, -rock
                );
                assert!(down < 85.0 && near > 1.5, "{}", mark.words);
                assert!(far as f64 <= FARTHEST + 0.1 && rock < 0.0, "{}", mark.words);
            }
        }
    }

    /// The picture turns with a bend no earlier than it did before the cart was put in its
    /// middle (user, 2026-12-12: "the camera is moving too far in advance of a turn"). Before,
    /// the point looked at followed the cart at 9 per second and the eye its place at 12.
    #[test]
    fn it_does_not_swing_ahead_of_a_bend() {
        let twists = minecart_gen::yard::LAPS.iter().find(|l| l.name == "twists");
        let track = lap(&(twists.unwrap().build)());
        let (offset, tune) = (WorldOffset::default(), CameraTuning::default());
        let ways = Ways {
            track: &track,
            offset: &offset,
            tune: &tune,
            tube_extra: 1.0,
            rock: None,
        };
        let look = Look::default();
        let (v, mut s) = (19.0, 20.0);
        let mut mind = RideEye::default();
        let bare = CameraTuning {
            arm_back: 5.8 - v / 12.0,
            look_base: 3.0,
            look_per_mps: 0.0,
            ..tune
        };
        let before = Ways {
            tune: &bare,
            rock: None,
            ..ways
        };
        let mut was: Option<(Vec3, Vec3)> = None;
        let (mut early, mut turned, mut worst) = (0.0f64, 0.0f64, 0.0f64);
        let end = track.segments().map(|g| g.s_end()).fold(0.0, f64::max) - 20.0;
        while s < end {
            s += v * DT as f64;
            let f = track.eval(s).unwrap();
            let cart = ways.cart(&f);
            let eye = ways.eye(&mut mind, s, v, &look, DT).unwrap();
            let want = cart + before.arm(&f, s, v, &look);
            let (old_eye, old_at) = was.map_or((want, cart), |(e, a)| {
                let k = |rate: f32| 1.0 - (-rate * DT).exp();
                (e.lerp(want, k(12.0)), a.lerp(cart, k(9.0)))
            });
            was = Some((old_eye, old_at));
            let turn = |d: Vec3| (d.x as f64).atan2(-d.z as f64);
            let back = track.eval(s - tune.arm_back).unwrap();
            let old = old_at - clamp_in_tube(old_eye, &back, &offset, 1.0);
            let wrap = |a: f64| {
                (a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI
            };
            let gone = wrap(turn(cart - eye) - turn(old)).to_degrees();
            // The way the track bends.
            let bend = wrap(
                turn((track.eval(s + 1.0).unwrap().tangent).as_vec3()) - turn(f.tangent.as_vec3()),
            );
            if s > 60.0 && bend.abs() > 0.02 {
                early += gone * bend.signum();
                worst = worst.max(gone * bend.signum());
                turned += 1.0;
            }
        }
        eprintln!(
            "in bends the picture is {:.2} degrees ahead of what it was, {worst:.1} at the most",
            early / turned
        );
        assert!(early / turned < 1.0, "{:.2} degrees ahead", early / turned);
    }

    /// The cart is in the middle of the picture on the rails and, but for a hand's breadth, in a
    /// flight.
    #[test]
    fn the_cart_is_in_the_middle() {
        let mut moved = Vec3::ZERO;
        let (mut rails, mut worst) = (Vec3::ZERO, 0.0f32);
        for i in 0..200 {
            let t = i as f32 * DT;
            rails += Vec3::new(0.0, -0.05, -18.0 * DT);
            assert!(i > 0 || middle(rails, rails, &mut moved, DT) == rails);
            // Off the rails at 2.5 m/s and down again.
            let body = rails + Vec3::Y * (2.5 * t - 4.9 * t * t).max(0.0);
            worst = worst.max((middle(rails, body, &mut moved, DT) - body).length());
        }
        assert!(worst < 0.12, "{worst}");
    }

    #[test]
    fn the_zoom_stays_in_its_bounds() {
        let mut z = Zoom::at(1.0);
        for _ in 0..1000 {
            z.step(0.05, 0.01);
        }
        assert!((z.now - ZOOM.1).abs() < 1e-3 && z.unsaved);
        for _ in 0..1000 {
            z.step(-0.05, 0.01);
        }
        assert!((z.now - ZOOM.0).abs() < 1e-3);
        assert_eq!(Zoom::at(9.0).now, ZOOM.1);
        // The highest a drift's roof lets the eye be is as high as it rides.
        let top = TUBE_AXIS_HEIGHT + TUBE_RADIUS - WALL_MARGIN - 1.0;
        assert!(CART + CameraTuning::default().arm_up <= top + 1e-9);
    }

    /// Rides one of the new mine's places from end to end, once for every look: how often the eye
    /// was in rock, and where it jumped.
    fn ride_place(name: &str, looks: &[(f32, f32, f64)]) -> Vec<(usize, Vec<(f64, f32)>)> {
        let mut place = crate::plugins::place::Place::named(name, None, None).unwrap();
        let to = minecart_gen::yard::lap().len;
        let mut track = Track::new();
        Planner::new(1, PlanParams::lap()).plan_to(&mut track, to + 60.0);
        let (offset, tune) = (WorldOffset::default(), CameraTuning::default());
        let v = 18.0;
        let mut out = Vec::new();
        for &(yaw, pitch, zoom) in looks {
            let look = Look { yaw, pitch, zoom };
            let mut mind = RideEye::default();
            let (mut was, mut moved) = (None::<Vec3>, None::<Vec3>);
            let (mut far, mut inside, mut jumps) = (Vec::new(), 0, Vec::new());
            let mut shaken = 0.0;
            let mut took = std::time::Duration::ZERO;
            let mut s = 20.0;
            while s < to {
                s += v * DT as f64;
                place.stand(&track, s);
                let ways = Ways {
                    track: &track,
                    offset: &offset,
                    tune: &tune,
                    tube_extra: extra(&DensityParams::default()),
                    rock: Some(Walls::Place {
                        place: &place,
                        margin: 0.0,
                    }),
                };
                let t = std::time::Instant::now();
                let eye = ways.eye(&mut mind, s, v, &look, DT).unwrap();
                took += t.elapsed();
                let arm = eye - ways.cart(&track.eval(s).unwrap());
                if let Some(w) = was {
                    let step = arm - w;
                    if step.length() > 0.25 {
                        jumps.push((s.round(), step.length()));
                    }
                    shaken += moved.map_or(0.0, |m: Vec3| (step - m).length());
                    moved = Some(step);
                }
                was = Some(arm);
                far.push(arm.length());
                inside += usize::from(place.depth(eye.as_dvec3()) > 0.0);
            }
            let n = far.len();
            far.sort_by(f32::total_cmp);
            println!(
                "{name}, look {yaw} {pitch}, zoom {zoom}: from the cart {:.1} / {:.1} / {:.1} m (a tenth, half, nine tenths), in rock {inside} of {n} frames, shaken {:.3} m a metre, {:.0} us a frame, jumps {jumps:?}",
                far[n / 10],
                far[n / 2],
                far[n * 9 / 10],
                shaken as f64 / to,
                took.as_secs_f64() * 1e6 / n as f64,
            );
            out.push((inside, jumps));
        }
        out
    }

    #[test]
    fn it_rides_through_a_place_without_a_jump() {
        for (inside, jumps) in ride_place("chasm", &[(0.0, 0.0, 1.0)]) {
            assert_eq!(inside, 0, "in rock");
            assert!(jumps.is_empty(), "{jumps:?}");
        }
    }

    /// All the places and more ways to look (slow: each is dug first). Run by hand:
    /// `cargo test -p minecart the_places -- --ignored --nocapture`, `MINECART_PLACE` names one.
    #[test]
    #[ignore]
    fn the_places() {
        let name = std::env::var("MINECART_PLACE").unwrap_or("chasm".into());
        let looks = [
            (0.0, 0.0, 1.0),
            (0.0, 0.0, ZOOM.1),
            (1.6, 0.0, 1.0),
            (-1.6, 0.0, 1.0),
            (1.6, 0.0, ZOOM.1),
            (2.1, 0.8, 1.0),
        ];
        for (inside, _) in ride_place(&name, &looks) {
            assert_eq!(inside, 0, "in rock");
        }
    }
}
