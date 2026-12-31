//! The camera of a ride: where the eye is (user, 2026-12-25: "it honestly needs to center on
//! the cart", "lets add the ability to zoom somehow").
//!
//! - **The cart is in the middle of the picture, always.** Everything here is reckoned from the
//!   cart as it is now; only the arm from it to the eye is smoothed. (Until then the point looked
//!   at and the eye each followed the cart, 2 m and 1.5 m behind it at 18 m/s.)
//! - **Two cameras** (user, 2026-12-26), [`Follow`]: "follow the rails", where the eye rides the
//!   rails behind the cart like a second cart as long as they go through a tunnel, and in the
//!   open swings behind the cart; and "cinematic", where it swings everywhere. What a tunnel is
//!   the mine knows ([`Tunnels`]); the rock itself is not asked, its answer jumps about.
//! - **In a drift a fixed limit holds the eye** (the greybox tube), not the rock: under a rough
//!   ceiling it would bob (user, 2026-12-15).
//! - **In the open the arm has its full length**, also when the rider looks round. How far the
//!   eye may leave the tube is what the rock leaves free less [`SPARE`], which is nothing in any
//!   drift, however rough. It is looked up along the track ahead, so that the eye is back in
//!   time for the mouth of the next drift.
//! - **All of that comes and goes softly** ([`Soft`]). The limit was let go and taken back within
//!   a frame or two, and in a bend, where the eye leans on it, the picture jerked: it seemed to
//!   catch on the timber (user, 2026-12-25; `notes/rounds/camera-bends.md`).
//! - Rock between the cart and the eye pulls the eye in along the arm. Only what is between them:
//!   rock beside the arm does not count, or every narrow spot the cart comes through would snap
//!   the eye to it (the first build did, four times a lap).

use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::math::DVec3;
use bevy::prelude::*;
use minecart_gen::space::SpaceLayout;
use minecart_gen::track::{Frame, Track};

use super::camera::{clamp_in_tube, level_up, wall_reach, CameraTuning, Walls};
use super::place::Place;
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
const AHEAD: (f64, usize, f64) = (1.6, 12, 4.0);
/// What comes sooner than this counts as here already, seconds: a [`Soft`] needs about as long.
const SOON: f64 = 0.7;
/// Only every so manieth of them is looked at in a frame, the others in the next ones: rock is
/// slow to ask, and 30 ms are half a metre of the way.
const QUARTERS: usize = 4;
/// How stiff what holds the eye is, per second, and the change from one way to follow to the
/// other (that one is done in a second).
const HOLD: f32 = 4.0;
const CHANGE: f32 = 5.0;
/// Tunnels shorter than this are holes, and the eye goes on swinging, metres.
const HOLE: f64 = 16.0;
/// The change to the rails begins this long before a tunnel's mouth, seconds, and no nearer to
/// it than so many metres.
const BEFORE: (f64, f64) = (1.0, 5.0);
/// Between two tunnels the eye stays over the rails if it would come back within this, seconds.
const BETWEEN: f64 = 2.5;
/// The rails are asked for tunnels at every so many metres.
const ASKED: f64 = 2.0;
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
    /// Where the eye rides the rails behind the cart; nowhere if there is none.
    pub tunnels: Option<Tunnels<'a>>,
}

/// Who knows where the rails go through a tunnel.
pub enum Tunnels<'a> {
    /// The passages of a place of the new mine, from mouth to mouth.
    Place(&'a Place),
    /// The endless tunnels: everywhere but in their caverns and cuts.
    Space(&'a SpaceLayout),
    #[cfg(test)]
    Given(&'a [(f64, f64)]),
}

/// Which way the camera follows the cart (user, 2026-12-26), chosen on the pause screen and
/// remembered.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Follow {
    /// In tunnels over the rails, like a second cart.
    #[default]
    Rails,
    /// Swinging behind the cart everywhere.
    Cinematic,
}

impl Follow {
    const KEY: &'static str = "camera";
    pub const ALL: [Follow; 2] = [Follow::Rails, Follow::Cinematic];

    pub fn label(self) -> &'static str {
        match self {
            Follow::Rails => "Follow the rails",
            Follow::Cinematic => "Cinematic",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Follow::Rails => "rails",
            Follow::Cinematic => "cinematic",
        }
    }

    pub fn from_key(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.key() == s)
    }

    /// Changes to it and remembers it.
    pub fn set(&mut self, to: Follow) {
        *self = to;
        crate::settings::set(Self::KEY, to.key());
        info!("camera: {}", to.label());
    }
}

/// The camera of the last ride; a scripted run's own (`--camera`), like its zoom.
pub fn load_follow(cli: Res<crate::CliOptions>, mut follow: ResMut<Follow>) {
    let saved = || crate::settings::get(Follow::KEY).and_then(|v| Follow::from_key(&v));
    let scripted = cli.hidden || cli.bot;
    let own = (cli.camera).or_else(|| if scripted { None } else { saved() });
    *follow = own.unwrap_or_default();
}

/// Something that goes to where it should be without a jerk, however suddenly that changes: a
/// spring that does not swing past.
#[derive(Debug, Clone, Copy, Default)]
struct Soft {
    at: f32,
    speed: f32,
}

impl Soft {
    fn still(at: f32) -> Self {
        Self { at, speed: 0.0 }
    }

    /// (The spring worked out, not stepped: a long frame does no harm.)
    fn go(&mut self, to: f32, stiff: f32, dt: f32) {
        let off = self.at - to;
        let pull = (self.speed + stiff * off) * dt;
        let less = (-stiff * dt).exp();
        self.speed = (self.speed - stiff * pull) * less;
        self.at = to + (off + pull) * less;
    }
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
    /// How much of the way out of the tube to where it would like to be the eye has gone.
    out: Soft,
    /// How much of the way from the cart to there rock lets it go.
    reach: Soft,
    /// How much it rides the rails: 1 in a tunnel, 0 in the open.
    rails: Soft,
    /// What the way ahead allows of `out` and `reach`, by quarters of it ([`QUARTERS`]), and
    /// whose turn it is to be looked at.
    ahead: [(f32, f32); QUARTERS],
    turn: usize,
}

/// An arm swung round the cart by the rider's look round.
fn turned(arm: Vec3, look: &Look) -> Vec3 {
    let arm = Quat::from_rotation_y(-look.yaw) * arm;
    let right = Vec3::Y.cross(arm).normalize_or_zero();
    if right == Vec3::ZERO {
        return arm;
    }
    Quat::from_axis_angle(right, -look.pitch) * arm
}

/// From one arm to another, turned and lengthened, not cut across: a quick look round would dip
/// to the cart.
fn between(a: Vec3, b: Vec3, k: f32) -> Vec3 {
    let len = a.length() + (b.length() - a.length()) * k;
    a.lerp(b, k).normalize_or(b.normalize_or_zero()) * len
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
        turned(arm, look)
    }

    /// How far behind the cart the eye is, along the track.
    fn back(&self, v: f64, look: &Look) -> f64 {
        let back = (self.tune.arm_back + v / self.tune.pos_rate as f64) * look.zoom;
        back.min(FARTHEST - 1.0)
    }

    /// The arm to an eye that rides the rails behind the cart like a second one, as high as it
    /// always is; `None` where there is no track that far behind.
    fn arm_on_rails(&self, frame: &Frame, s: f64, v: f64, look: &Look) -> Option<Vec3> {
        let behind = self.track.eval(s - self.back(v, look))?;
        let high = CART + self.tune.arm_up * look.zoom.min(1.0).powf(0.6);
        let cart = frame.pos + level_up(frame.tangent) * CART;
        let arm = (behind.pos + level_up(behind.tangent) * high - cart).as_vec3();
        Some(turned(arm, look))
    }

    /// Whether the eye should be over the rails for a cart at `s`: from a second before a tunnel
    /// until the eye itself has left it.
    fn in_tunnel(&self, s: f64, v: f64, look: &Look) -> bool {
        let Some(tunnels) = &self.tunnels else {
            return false;
        };
        let back = self.back(v, look);
        let before = (v * BEFORE.0).max(BEFORE.1);
        let between = (v * BETWEEN).max(2.0 * BEFORE.1);
        let (lo, hi) = (s - back - between - HOLE, s + between + HOLE);
        let runs = self.tunnels_between(tunnels, lo, hi);
        // (One that goes on past what is looked at is no hole.)
        let whole = |a: f64, b: f64| b - a >= HOLE || a <= lo + ASKED || b >= hi - ASKED;
        let runs: Vec<_> = runs.into_iter().filter(|r| whole(r.0, r.1)).collect();
        let on = |&(a, b): &(f64, f64)| s >= a - before && s <= b + back;
        let left = runs.iter().filter(|r| r.1 + back < s).map(|r| r.1 + back);
        let next = runs.iter().map(|r| r.0).filter(|a| *a > s);
        let gap = next.fold(f64::MAX, f64::min) - left.fold(f64::MIN, f64::max);
        runs.iter().any(on) || gap < between
    }

    /// Where the track goes through tunnels from `lo` to `hi`.
    fn tunnels_between(&self, tunnels: &Tunnels, lo: f64, hi: f64) -> Vec<(f64, f64)> {
        let open = match tunnels {
            Tunnels::Space(space) => space.open_spans(lo, hi),
            _ => Vec::new(),
        };
        let mut out: Vec<(f64, f64)> = Vec::new();
        // (At even metres, so that the answer does not depend on where the cart is.)
        let mut s = (lo / ASKED).floor() * ASKED;
        while s <= hi {
            let inside = self.track.eval(s).is_some_and(|f| match tunnels {
                Tunnels::Place(place) => place.in_passage(f.pos),
                Tunnels::Space(_) => !open.iter().any(|o| o.contains(s)),
                #[cfg(test)]
                Tunnels::Given(all) => all.iter().any(|t| s >= t.0 && s <= t.1),
            });
            if inside {
                match out.last_mut().filter(|r| s - r.1 < 1.5 * ASKED) {
                    Some(r) => r.1 = s,
                    None => out.push((s, s)),
                }
            }
            s += ASKED;
        }
        out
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
        let want = self.arm(&frame, s, v, look);
        let k = 1.0 - (-self.tune.pos_rate * dt).exp();
        let swung = mind.arm.map_or(want, |was| between(was, want, k));
        let first = mind.arm.replace(swung).is_none();
        let tunnel = self.in_tunnel(s, v, look);
        let soft = |what: &mut Soft, to: f32, stiff: f32| match first {
            true => *what = Soft::still(to),
            false => what.go(to, stiff, dt),
        };
        soft(&mut mind.rails, f32::from(u8::from(tunnel)), CHANGE);
        // (Over the rails nothing trails: they are smooth, and it would cut the bend.)
        let on_rails = |f: &Frame, s: f64, swung: Vec3, share: f32| {
            let rails = (share > 1e-3).then(|| self.arm_on_rails(f, s, v, look));
            (rails.flatten()).map_or(swung, |rails| between(swung, rails, share.min(1.0)))
        };
        let arm = on_rails(&frame, s, swung, mind.rails.at);
        let now = self.wish(&frame, s, arm);
        if self.rock.is_none() {
            return Some(now.tube);
        }
        // How much of the way out of the tube there is room for.
        let out = |w: &Wish| {
            let need = (w.open - w.tube).length();
            let room = (self.free(w.tube, w.open, SPARE)? - SPARE).max(0.0);
            Some((room / need.max(1e-3)).min(1.0))
        };
        // And how much of the way from the cart to the eye.
        let reach = |w: &Wish, out: f32| {
            let far = (w.out(out) - w.cart).length();
            Some((self.sight(w, out)? / far.max(1e-3)).min(1.0))
        };
        // The same for the track ahead: what comes there may be as much nearer as the eye comes
        // in until then.
        let speed = v.max(AHEAD.2 / AHEAD.0);
        let share = if tunnel { 1.0 } else { mind.rails.at };
        let look_ahead = |quarter: usize, now_out: f32| {
            let mut most = (1.0f32, 1.0f32);
            for i in (quarter + 1..=AHEAD.1).step_by(QUARTERS) {
                let t = AHEAD.0 * i as f64 / AHEAD.1 as f64;
                let s = s + speed * t;
                let Some(f) = self.track.eval(s) else { break };
                let w = self.wish(&f, s, on_rails(&f, s, self.arm(&f, s, v, look), share));
                let until = ((t - SOON).max(0.0) / (AHEAD.0 - SOON)) as f32;
                most.0 = most.0.min(out(&w).map_or(1.0, |o| o + until));
                most.1 = most.1.min(reach(&w, now_out).map_or(1.0, |r| r + until));
            }
            most
        };
        for quarter in 0..QUARTERS {
            if first || quarter == mind.turn {
                mind.ahead[quarter] = look_ahead(quarter, mind.out.at);
            }
        }
        mind.turn = (mind.turn + 1) % QUARTERS;
        let least = |of: fn(&(f32, f32)) -> f32| mind.ahead.iter().map(of).fold(1.0, f32::min);
        let (outs, reaches) = (least(|a| a.0), least(|a| a.1));

        soft(&mut mind.out, out(&now).map_or(outs, |o| o.min(outs)), HOLD);
        let here = reach(&now, mind.out.at);
        soft(
            &mut mind.reach,
            here.map_or(reaches, |r| r.min(reaches)),
            HOLD,
        );
        // A pillar that flies past between the two is no matter; the eye itself is never in the
        // rock, whatever the pace says.
        let arm = now.out(mind.out.at) - now.cart;
        let spot = |share: f32| now.cart + arm * share;
        let mut at = mind.reach.at;
        if self.in_rock(spot(at)) {
            let (len, nearest) = (arm.length().max(1e-3), SHORT / arm.length().max(SHORT));
            at = here.map_or(at, |r| r.min(at));
            while at > nearest && self.in_rock(spot(at)) {
                at -= BACK_OFF / len;
            }
            mind.reach = Soft::still(at.max(0.0));
        }
        Some(spot(mind.reach.at))
    }

    /// How far from the cart rock lets the eye be that is so much of its way out, metres;
    /// `None` if there is none between them.
    fn sight(&self, w: &Wish, out: f32) -> Option<f32> {
        Some((self.free(w.cart, w.out(out), SHORT)? - SHORT).max(0.0))
    }
}

impl Wish {
    /// The eye when it has gone so much of the way out of the tube.
    fn out(&self, share: f32) -> Vec3 {
        self.tube.lerp(self.open, share)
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
        // (With the mouse on the tuning panel the wheel scrolls it.)
        if !panel.is_some_and(|p| p.mouse_on) {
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
            tunnels: None,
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
        Planner::new(3, PlanParams::yard()).plan_to(&mut track, 400.0);
        let d = DensityParams::default();
        let field = DensityField::new(&track, 3, d);
        let (offset, tune) = (WorldOffset::default(), CameraTuning::default());
        let ways = ways(&track, &offset, &tune, &field, &d);
        let bare = Ways {
            rock: None,
            tunnels: None,
            ..ways
        };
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
        let seed = 1;
        let mut track = Track::new();
        let mut planner = Planner::new(seed, PlanParams::yard());
        planner.plan_to(&mut track, 2_100.0);
        let space = *planner.space();
        let d = DensityParams::default();
        let field = DensityField::new_with_space(&track, seed, d, space.params);
        let (offset, tune) = (WorldOffset::default(), CameraTuning::default());
        let ways = ways(&track, &offset, &tune, &field, &d);
        let mut full = 0;
        let mut spans = 0;
        // (The yard's crossings are holes a few metres long, not caverns.)
        let caverns = space.open_spans(100.0, 2_000.0);
        for span in caverns.iter().filter(|sp| sp.len() > 40.0) {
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
                full += usize::from(10 * long > r.far.len());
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
        let swings = ways(&track, &offset, &tune, &field, &d);
        // (As if all of it were a tunnel: the hardest there is for an eye over the rails.)
        let all = [(-1e9, 1e9)];
        let rides = Ways {
            tunnels: Some(Tunnels::Given(&all)),
            ..ways(&track, &offset, &tune, &field, &d)
        };
        let sim = player_params();
        let both = [("cinematic", &swings), ("rails", &rides)];
        let zooms = [ZOOM.0, 1.0, ZOOM.1];
        for ((name, ways), zoom) in both.iter().flat_map(|b| zooms.map(|z| (*b, z))) {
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
                    "{name}, zoom {zoom}, {}: looks down {down:.0} degrees at the most, {near:.1} to {far:.1} m from the cart, {:.2} m clear of rock",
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
            tunnels: None,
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
            tunnels: None,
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

    /// How a ride through one of the new mine's places was, for one camera and one way to look.
    #[derive(Debug, Default)]
    struct Through {
        /// Frames in which the eye was in rock.
        inside: usize,
        /// Where it hopped: the picture turned otherwise from one frame to the next by more than
        /// [`HOP`]; and the worst of all frames, degrees.
        hops: Vec<(f64, f32)>,
        worst: f32,
        /// How far the eye was from over the rails, metres, in the frames it had to be there.
        beside: Vec<f32>,
        /// The nearest and the farthest it was from the cart.
        far: (f32, f32),
        took: f64,
    }

    /// The least jerk of the picture that is seen as one, degrees in a frame.
    const HOP: f32 = 0.25;

    type Eye<'a> = &'a mut dyn FnMut(&Ways, f64, f64, &Look) -> Vec3;

    fn ride_place(place: &mut Place, follow: Follow, look: &Look, v: f64, eye: Eye) -> Through {
        let to = minecart_gen::yard::lap().len;
        let mut track = Track::new();
        Planner::new(1, PlanParams::lap()).plan_to(&mut track, to + 60.0);
        let (offset, tune) = (WorldOffset::default(), CameraTuning::default());
        let mut out = Through {
            far: (f32::MAX, 0.0),
            ..default()
        };
        let (mut was, mut turned, mut over) = (None::<Vec3>, None::<Vec3>, 0.0);
        let mut n = 0;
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
                    place: &*place,
                    margin: 0.0,
                }),
                tunnels: (follow == Follow::Rails).then_some(Tunnels::Place(&*place)),
            };
            let t = std::time::Instant::now();
            let at = eye(&ways, s, v, look);
            out.took += t.elapsed().as_secs_f64() * 1e6;
            n += 1;
            let frame = track.eval(s).unwrap();
            let arm = ways.cart(&frame) - at;
            out.far = (out.far.0.min(arm.length()), out.far.1.max(arm.length()));
            let way = arm.normalize();
            if let Some(w) = was.replace(way) {
                let turn = way - w;
                let jerk = turned.map_or(0.0, |t| (turn - t).length().to_degrees());
                turned = Some(turn);
                out.worst = out.worst.max(jerk);
                if jerk > HOP {
                    out.hops.push((s.round(), jerk));
                }
            }
            // (It has a second to come to them.)
            over = if ways.in_tunnel(s, v, look) {
                over + DT
            } else {
                0.0
            };
            if over > 1.2 && look.yaw == 0.0 {
                let on = ways.arm_on_rails(&frame, s, v, look).unwrap();
                out.beside.push((at - ways.cart(&frame) - on).length());
            }
            out.inside += usize::from(place.depth(at.as_dvec3()) > 0.0);
        }
        out.took /= n as f64;
        out.beside.sort_by(f32::total_cmp);
        out
    }

    fn told(name: &str, r: &Through) {
        let part = |q: f64| r.beside.get((r.beside.len() as f64 * q) as usize);
        println!(
            "{name}: {} hops, worst {:.2} degrees, in rock {} frames, {:.1} to {:.1} m from the cart, over the rails {:.0} s, off them {:.2?} m (half) {:.2?} (99 of 100), {:.0} us a frame; {:?}",
            r.hops.len(),
            r.worst,
            r.inside,
            r.far.0,
            r.far.1,
            r.beside.len() as f32 * DT,
            part(0.5),
            part(0.99),
            r.took,
            r.hops
        );
    }

    /// The picture never jerks, with either camera (user, 2026-12-25: it "seems to get
    /// occasionally hitched on things in the environment, like timbers on a wall as you're going
    /// around a curve"), and the second cart rides over its rails. (The camera before these two
    /// failed it on 2026-12-26 with 77, 23 and 69 such frames, up to 0.9 degrees.) In the cave, the chasm and
    /// the shaft, each in a process of its own: a process has one lap.
    #[test]
    fn no_hop_in_the_places() {
        let runs: Vec<_> = ["cave", "chasm", "shaft"]
            .into_iter()
            .map(|name| {
                let run = std::process::Command::new(std::env::current_exe().unwrap())
                    .args(["--exact", "plugins::ride_cam::tests::no_hop_in_one"])
                    .args(["--ignored", "--nocapture"])
                    .env("MINECART_PLACE", name)
                    .stdout(std::process::Stdio::piped())
                    .stderr(std::process::Stdio::piped())
                    .spawn();
                (name, run.unwrap())
            })
            .collect();
        let mut bad = Vec::new();
        for (name, run) in runs {
            let run = run.wait_with_output().unwrap();
            let said = String::from_utf8_lossy(&run.stdout);
            println!("{said}{}", String::from_utf8_lossy(&run.stderr));
            if !run.status.success() || !said.contains("1 passed") {
                bad.push(name);
            }
        }
        assert!(bad.is_empty(), "the picture hops: {bad:?}");
    }

    #[test]
    #[ignore = "run by no_hop_in_the_places"]
    fn no_hop_in_one() {
        let name = std::env::var("MINECART_PLACE").unwrap_or("cave".into());
        let mut place = Place::named(&name, None, None).unwrap();
        let look = Look::default();
        let mut bad = Vec::new();
        for follow in Follow::ALL {
            let mut mind = RideEye::default();
            let r = ride_place(&mut place, follow, &look, 17.5, &mut |w, s, v, l| {
                w.eye(&mut mind, s, v, l, DT).unwrap()
            });
            told(&format!("{name}, {}", follow.label()), &r);
            if !r.hops.is_empty() || r.inside > 0 {
                bad.push(format!("{follow:?}: {} in rock, {:?}", r.inside, r.hops));
            }
            if follow == Follow::Rails {
                assert!(r.beside.len() > 500, "hardly any tunnels");
                let most = r.beside[r.beside.len() * 99 / 100];
                assert!(most < 0.3, "{most} m off the rails");
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }

    /// More ways to look, slow and fast, and through a door (slow: dug first). Run by hand:
    /// `cargo test -p minecart more_rides -- --ignored --nocapture`; `MINECART_PLACE` names the
    /// place, `mine:one` a ride over several.
    #[test]
    #[ignore]
    fn more_rides() {
        let name = std::env::var("MINECART_PLACE").unwrap_or("chasm".into());
        let mut place = match name.strip_prefix("mine:") {
            Some(mine) => Place::mine(mine, false).unwrap(),
            None => Place::named(&name, None, None).unwrap(),
        };
        let rides = [
            (0.0, 0.0, 1.0, 17.5),
            (0.0, 0.0, 1.0, 6.0),
            (0.0, 0.0, 1.0, 28.0),
            (0.0, 0.0, ZOOM.0, 17.5),
            (0.0, 0.0, ZOOM.1, 17.5),
            (1.6, 0.0, 1.0, 17.5),
            (-1.6, 0.0, 1.0, 17.5),
            (1.6, 0.0, ZOOM.1, 17.5),
            (2.1, 0.8, 1.0, 17.5),
        ];
        for follow in Follow::ALL {
            for (yaw, pitch, zoom, v) in rides {
                let look = Look { yaw, pitch, zoom };
                let mut mind = RideEye::default();
                let r = ride_place(&mut place, follow, &look, v, &mut |w, s, v, l| {
                    w.eye(&mut mind, s, v, l, DT).unwrap()
                });
                let how = format!("look {yaw} {pitch}, zoom {zoom}, {v} m/s");
                told(&format!("{name}, {}, {how}", follow.label()), &r);
            }
        }
    }

    #[test]
    fn the_choice_of_camera_is_read_back() {
        for f in Follow::ALL {
            assert_eq!(Follow::from_key(f.key()), Some(f));
        }
        assert_eq!(Follow::from_key("no such"), None);
        assert_eq!(Follow::default(), Follow::Rails);
    }

    /// Where the two cameras show the most different pictures, for whoever rides to compare
    /// them: the metres on the player's readout. Run by hand, like [`more_rides`].
    #[test]
    #[ignore]
    fn where_they_differ() {
        let name = std::env::var("MINECART_PLACE").unwrap_or("cave".into());
        let mut place = Place::named(&name, None, None).unwrap();
        let [rails, cinematic] = Follow::ALL.map(|follow| {
            let (mut mind, mut ways) = (RideEye::default(), Vec::new());
            ride_place(
                &mut place,
                follow,
                &Look::default(),
                17.5,
                &mut |w, s, v, l| {
                    let eye = w.eye(&mut mind, s, v, l, DT).unwrap();
                    let cart = w.cart(&w.track.eval(s).unwrap());
                    ways.push((s, (cart - eye).normalize()));
                    eye
                },
            );
            ways
        });
        let mut spots: Vec<(f64, f32)> = Vec::new();
        for (a, b) in rails.iter().zip(&cinematic) {
            let off = a.1.angle_between(b.1).to_degrees();
            let at = a.0 - crate::plugins::cart::START_S;
            match spots.last_mut().filter(|l| at - l.0 < 40.0) {
                Some(l) if off > l.1 => *l = (at, off),
                Some(_) => {}
                None => spots.push((at, off)),
            }
        }
        spots.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (at, off) in spots.iter().take(8) {
            println!("{name}: {off:.1} degrees apart at {at:.0} m");
        }
    }

    /// The endless tunnels of the game: no hop there either, and the eye clear of the rock.
    #[test]
    fn no_hop_in_the_endless_tunnels() {
        let seed = 1;
        let mut track = Track::new();
        let mut planner = Planner::new(seed, PlanParams::yard());
        planner.plan_to(&mut track, 2_100.0);
        let space = *planner.space();
        let d = DensityParams::default();
        let field = DensityField::new_with_space(&track, seed, d, space.params);
        let (offset, tune) = (WorldOffset::default(), CameraTuning::default());
        for follow in Follow::ALL {
            let ways = Ways {
                tunnels: (follow == Follow::Rails).then_some(Tunnels::Space(&space)),
                ..ways(&track, &offset, &tune, &field, &d)
            };
            let mut mind = RideEye::default();
            let (mut was, mut turned) = (None::<Vec3>, None::<Vec3>);
            let (mut hops, mut rock, mut on) = (Vec::new(), f64::MIN, 0);
            let mut s = 20.0;
            while s < 2_000.0 {
                s += 17.5 * DT as f64;
                let eye = ways.eye(&mut mind, s, 17.5, &Look::default(), DT).unwrap();
                let way = (ways.cart(&track.eval(s).unwrap()) - eye).normalize();
                if let Some(w) = was.replace(way) {
                    let turn = way - w;
                    let jerk = turned.map_or(0.0, |t| (turn - t).length().to_degrees());
                    turned = Some(turn);
                    if jerk > HOP {
                        hops.push((s.round(), jerk));
                    }
                }
                rock = rock.max(field.density_smooth(eye.as_dvec3()));
                on += usize::from(mind.rails.at > 0.9);
            }
            println!(
                "{follow:?}: over the rails {:.0} s, {rock:.2} m in rock at most, hops {hops:?}",
                on as f32 * DT
            );
            assert!(hops.is_empty(), "{follow:?}: {hops:?}");
            assert!(rock < 0.0, "{follow:?}: {rock:.2} m in rock");
            assert_eq!(on > 0, follow == Follow::Rails);
        }
    }

    /// A hole or a single frame is no tunnel; the change begins a second before a mouth and
    /// waits until the eye is out; between two tunnels close together it does not go back.
    #[test]
    fn what_a_tunnel_is() {
        let mut track = Track::new();
        Planner::new(3, PlanParams::yard()).plan_to(&mut track, 900.0);
        let (offset, tune) = (WorldOffset::default(), CameraTuning::default());
        let all = [
            (200.0, 212.0),
            (300.0, 360.0),
            (380.0, 440.0),
            (600.0, 640.0),
        ];
        let ways = Ways {
            track: &track,
            offset: &offset,
            tune: &tune,
            tube_extra: 1.0,
            rock: None,
            tunnels: Some(Tunnels::Given(&all)),
        };
        let on = |s: f64| ways.in_tunnel(s, 16.0, &Look::default());
        assert!((150..280).all(|s| !on(s as f64)), "a hole");
        assert!(!on(282.0) && on(285.0) && on(300.0));
        assert!((285..=446).all(|s| on(s as f64)), "close together");
        assert!(!on(450.0) && !on(580.0) && on(585.0) && on(646.0) && !on(650.0));
    }
}
