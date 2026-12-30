//! The camera that flies (user, 2026-12-25: "the camera is stuck for some reason", then the
//! choice "fly anywhere"): in a tester note (F8) and in F5 it leaves the cart and goes where the
//! tester steers it, through rock too, so that they can show the very rock they mean.
//!
//! | | Pad | Mouse (all there is under the note box, which owns the keys) | Keys (F5 only) |
//! |---|---|---|---|
//! | Turn the view | right stick | drag with the right button | I J K L |
//! | Fly | left stick | wheel ahead and back, drag with the middle button sideways and up | W A S D |
//! | Down, up | LT, RT | (middle button) | Q, E |
//! | Faster | hold RB | | hold Shift |

use bevy::ecs::system::SystemParam;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use glam::DVec3;

use super::place::Place;
use super::terrain::{TerrainSettings, TerrainState};
use super::world::WorldOffset;

/// Turning on a full stick, rad/s, and by the mouse, rad per pixel.
const TURN_RATE: f32 = 1.9;
const TURN_MOUSE: f32 = 0.004;
/// Straight up and down would leave the picture no upright: this far and no farther, rad.
const PITCH_MAX: f32 = 1.5;
/// Flying on a full stick, m/s, and how many times that with the button for faster held.
const SPEED: f32 = 7.0;
const FASTER: f32 = 4.0;
/// A notch of the wheel and a pixel of the middle button's drag, metres.
const WHEEL: f32 = 1.5;
const SLIDE: f32 = 0.015;
/// How fast the flight takes up what is asked of it, per second.
const EASE: f32 = 10.0;
/// No farther from where it began than this, metres: past it the fog hides everything.
const REACH: f32 = 200.0;
/// A stick this near its middle is let go.
const DEADZONE: f32 = 0.15;

/// Where the flying camera is (render space) and what it is still doing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flight {
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    from: Vec3,
    /// Metres a second, as steered by the stick or the keys.
    speed: Vec3,
    /// Metres the mouse has asked for and not yet got.
    owed: Vec3,
    /// It has been steered at all.
    pub steered: bool,
}

/// What is asked of the flight in one frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Steer {
    /// To the right and up, rad.
    pub turn: Vec2,
    /// Right, up (the world's), ahead (where the camera looks): m/s.
    pub speed: Vec3,
    /// The same in metres at once, by the mouse.
    pub slide: Vec3,
}

impl Flight {
    /// Begins where the camera is.
    pub fn from(at: &Transform) -> Self {
        let ahead = at.forward();
        Flight {
            eye: at.translation,
            yaw: (-ahead.x).atan2(-ahead.z),
            pitch: ahead.y.clamp(-1.0, 1.0).asin().clamp(-PITCH_MAX, PITCH_MAX),
            from: at.translation,
            speed: Vec3::ZERO,
            owed: Vec3::ZERO,
            steered: false,
        }
    }

    /// The same, moved and turned at once for a scripted note (`--fly`): metres to the right,
    /// up and ahead, degrees to the right and up.
    pub fn begin(at: &Transform, scripted: Option<[f32; 5]>) -> Self {
        let mut flight = Self::from(at);
        if let Some([right, up, ahead, yaw, pitch]) = scripted {
            flight.eye += flight.out(Vec3::new(right, up, ahead));
            flight.yaw -= yaw.to_radians();
            flight.pitch += pitch.to_radians();
            flight.steered = true;
        }
        flight
    }

    pub fn turned(&self) -> Quat {
        Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.0)
    }

    pub fn ahead(&self) -> Vec3 {
        self.turned() * Vec3::NEG_Z
    }

    pub fn transform(&self) -> Transform {
        Transform::from_translation(self.eye).with_rotation(self.turned())
    }

    /// Right, up, ahead in the world.
    fn out(&self, v: Vec3) -> Vec3 {
        self.turned() * Vec3::new(v.x, 0.0, -v.z) + Vec3::Y * v.y
    }

    pub fn step(&mut self, steer: &Steer, dt: f32) {
        self.steered |= *steer != Steer::default();
        self.yaw -= steer.turn.x;
        self.pitch = (self.pitch + steer.turn.y).clamp(-PITCH_MAX, PITCH_MAX);
        let k = 1.0 - (-EASE * dt).exp();
        self.speed += (self.out(steer.speed) - self.speed) * k;
        self.owed += self.out(steer.slide);
        let now = self.owed * k;
        self.owed -= now;
        self.eye += self.speed * dt + now;
        self.eye = self.from + (self.eye - self.from).clamp_length_max(REACH);
    }
}

/// The pad, the mouse and (in F5) the keys that steer the flight.
#[derive(SystemParam)]
pub struct FlyInput<'w, 's> {
    pads: Query<'w, 's, &'static Gamepad>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    buttons: Res<'w, ButtonInput<MouseButton>>,
    motion: Res<'w, AccumulatedMouseMotion>,
    wheel: Res<'w, AccumulatedMouseScroll>,
    panel: Option<Res<'w, super::tuning::TuningPanel>>,
}

/// A stick's push with its middle left out, gentle at first.
fn stick(v: Vec2) -> Vec2 {
    let len = v.length();
    if len < DEADZONE {
        return Vec2::ZERO;
    }
    let push = ((len - DEADZONE) / (1.0 - DEADZONE)).min(1.0);
    v / len * push * push
}

/// Notches of the wheel (a trackpad scrolls by pixels, about a hundred to a notch).
pub fn notches(wheel: &AccumulatedMouseScroll) -> f32 {
    match wheel.unit {
        MouseScrollUnit::Line => wheel.delta.y,
        MouseScrollUnit::Pixel => wheel.delta.y / 100.0,
    }
}

impl FlyInput<'_, '_> {
    /// `typing`: the note box is up and the keys are its own.
    pub fn steer(&self, typing: bool, dt: f32) -> Steer {
        // (On macOS the user's pad gives the sticks' up and down the wrong way round: `input`.)
        let up = if cfg!(target_os = "macos") { -1.0 } else { 1.0 };
        let mut look = Vec2::ZERO;
        let mut go = Vec3::ZERO;
        let mut fast = false;
        for pad in &self.pads {
            look += stick(pad.right_stick() * Vec2::new(1.0, up));
            let left = stick(pad.left_stick() * Vec2::new(1.0, up));
            let pull = |b| pad.get(b).unwrap_or(0.0);
            let rise = pull(GamepadButton::RightTrigger2) - pull(GamepadButton::LeftTrigger2);
            go += Vec3::new(left.x, if rise.abs() > 0.05 { rise } else { 0.0 }, left.y);
            fast |= pad.pressed(GamepadButton::RightTrigger);
        }
        if !typing {
            let axis = |plus, minus| {
                f32::from(self.keys.pressed(plus)) - f32::from(self.keys.pressed(minus))
            };
            look += Vec2::new(
                axis(KeyCode::KeyL, KeyCode::KeyJ),
                axis(KeyCode::KeyI, KeyCode::KeyK),
            );
            go += Vec3::new(
                axis(KeyCode::KeyD, KeyCode::KeyA),
                axis(KeyCode::KeyE, KeyCode::KeyQ),
                axis(KeyCode::KeyW, KeyCode::KeyS),
            );
            fast |= self
                .keys
                .any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        }
        // (With the mouse on the tuning panel the wheel scrolls it.)
        let on_panel = self.panel.as_ref().is_some_and(|p| p.mouse_on);
        let wheel = if on_panel { 0.0 } else { notches(&self.wheel) };
        let mut steer = Steer {
            turn: look.clamp_length_max(1.0) * TURN_RATE * dt,
            speed: go.clamp_length_max(1.0) * SPEED * if fast { FASTER } else { 1.0 },
            slide: Vec3::Z * wheel * WHEEL,
        };
        let drag = self.motion.delta;
        if self.buttons.pressed(MouseButton::Right) {
            steer.turn += Vec2::new(drag.x, -drag.y) * TURN_MOUSE;
        } else if self.buttons.pressed(MouseButton::Middle) {
            // The rock is taken by the hand: it follows the mouse, the camera goes against it.
            steer.slide += Vec3::new(-drag.x, drag.y, 0.0) * SLIDE;
        }
        steer
    }
}

/// How far to look for the rock in the middle of the picture, and in what steps, metres.
const SIGHT: f64 = 80.0;
const STEP: f64 = 0.2;

/// Metres from `eye` along `dir` to the rock that is seen there. Rock the camera itself is in
/// does not count: its faces are not drawn from behind.
fn rock_seen(depth: impl Fn(DVec3) -> f64, eye: DVec3, dir: DVec3) -> Option<f64> {
    let mut open = false;
    let mut t = 0.0;
    while t < SIGHT {
        let rock = depth(eye + dir * t) > 0.0;
        if rock && open {
            return Some(t);
        }
        open |= !rock;
        t += STEP;
    }
    None
}

/// Says where the flight stopped and what it looks at, for the pane that reads the note.
#[derive(SystemParam)]
pub struct Whereabouts<'w> {
    offset: Res<'w, WorldOffset>,
    pose: Option<Res<'w, super::cart::CartPose>>,
    place: Option<Res<'w, Place>>,
    terrain: Res<'w, TerrainState>,
    terrain_settings: Res<'w, TerrainSettings>,
}

fn metres(p: DVec3) -> String {
    format!("{:.2}:{:.2}:{:.2}", p.x, p.y, p.z)
}

impl Whereabouts<'_> {
    pub fn words(&self, flight: &Flight) -> String {
        let eye = self.offset.0 + flight.eye.as_dvec3();
        let dir = flight.ahead().as_dvec3();
        let mut out = String::from("- the camera flew");
        if let Some(pose) = &self.pose {
            let f = &pose.frame;
            let d = eye - f.pos;
            let right = f.tangent.cross(DVec3::Y).normalize_or_zero();
            let level = DVec3::Y.cross(right);
            let says = |d: f64, plus, minus| {
                format!("{:.1} m {}", d.abs(), if d < 0.0 { minus } else { plus })
            };
            out += &format!(
                ": it stopped {}, {} and {}",
                says(d.dot(level), "ahead of the cart", "behind the cart"),
                says(d.dot(right), "to its right", "to its left"),
                says(d.y, "over its rails", "under its rails"),
            );
        }
        let field = (self.terrain.field.as_deref()).filter(|_| self.terrain_settings.enabled);
        let rock = |p| match (&self.place, field) {
            (Some(place), _) => place.depth(p),
            (None, Some(field)) => field.density_smooth(p),
            _ => -1.0,
        };
        let seen = rock_seen(rock, eye, dir);
        match seen {
            Some(far) => {
                out += &format!("; the rock in the middle of the picture is {far:.1} m off")
            }
            None => out += "; no rock in the middle of the picture",
        }
        if rock(eye) > 0.0 {
            out += "; the camera stands in the rock";
        }
        out += &format!(
            "\n- in the world's metres: from {} to {}\n",
            metres(eye),
            metres(eye + dir * seen.unwrap_or(10.0))
        );
        if let Some(place) = &self.place {
            out += &in_place(place, eye, eye + dir * seen.unwrap_or(10.0));
        }
        out
    }
}

/// The same in the place's own metres, as `--views` takes them, and by the nearest line.
fn in_place(place: &Place, eye: DVec3, to: DVec3) -> String {
    let stand = (place.stands())
        .filter(|s| !place.ride.is_some_and(|r| r.hides(s.back(to))))
        .min_by_key(|s| s.leg);
    let Some(stand) = stand.or(place.stands().min_by_key(|s| s.leg)) else {
        return String::new();
    };
    let (eye, to) = (stand.back(eye), stand.back(to));
    let mut near = (f64::INFINITY, 0, 0.0);
    for (n, way) in place.rock.ways.iter().enumerate() {
        for i in 0..=way.len() as usize {
            let far = way.at(i as f64).pos.distance(to);
            if far < near.0 {
                near = (far, n, i as f64);
            }
        }
    }
    format!(
        "- in the place's own metres, to see it again: `--views @{}:{}`; what it looks at is {:.1} m from line {} at its {:.0} m\n",
        metres(eye),
        metres(to),
        near.0,
        near.1,
        near.2
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn begun() -> Flight {
        Flight::from(
            &Transform::from_xyz(3.0, 4.0, 5.0).looking_at(Vec3::new(9.0, 1.0, -7.0), Vec3::Y),
        )
    }

    /// The flight begins with the very picture the camera had, rolled upright.
    #[test]
    fn it_begins_where_the_camera_was() {
        let at = Transform::from_xyz(3.0, 4.0, 5.0).looking_at(Vec3::new(9.0, 1.0, -7.0), Vec3::Y);
        let mut f = Flight::from(&at);
        assert!(f.ahead().dot(*at.forward()) > 0.99999);
        f.step(&Steer::default(), 0.01);
        assert_eq!(f.eye, at.translation);
        assert!(!f.steered);
    }

    /// Ahead is where it looks, up is the world's up, the wheel arrives where it was sent.
    #[test]
    fn it_goes_where_it_looks() {
        let mut f = begun();
        let (from, ahead) = (f.eye, f.ahead());
        for _ in 0..200 {
            let speed = Vec3::new(0.0, 0.0, 4.0);
            f.step(&Steer { speed, ..default() }, 0.01);
        }
        let gone = f.eye - from;
        assert!(
            gone.normalize().dot(ahead) > 0.9999 && gone.length() > 7.0,
            "{gone}"
        );
        let mut f = begun();
        let slide = Vec3::new(0.0, 2.0, 3.0);
        f.step(&Steer { slide, ..default() }, 0.01);
        for _ in 0..300 {
            f.step(&Steer::default(), 0.01);
        }
        let want = f.ahead() * 3.0 + Vec3::Y * 2.0;
        assert!((f.eye - from - want).length() < 0.01);
        assert!(f.steered);
    }

    /// It turns right for right and up for up, and never over the top.
    #[test]
    fn it_turns_and_never_flips_over() {
        let mut f = Flight::from(&Transform::default());
        let turn = Vec2::new(0.3, 0.2);
        f.step(&Steer { turn, ..default() }, 0.01);
        assert!(f.ahead().x > 0.0 && f.ahead().y > 0.0);
        for _ in 0..50 {
            f.step(&Steer { turn, ..default() }, 0.01);
        }
        assert!((f.turned() * Vec3::Y).y > 0.0);
    }

    /// The rock looked at is the first past open air, not the rock the camera stands in.
    #[test]
    fn the_rock_it_looks_at_is_the_one_seen() {
        // Rock but for 5 m to 12 m along x.
        let rock = |p: DVec3| {
            if (5.0..12.0).contains(&p.x) {
                -1.0
            } else {
                1.0
            }
        };
        let far = rock_seen(rock, DVec3::ZERO, DVec3::X).unwrap();
        assert!((far - 12.0).abs() < 0.3, "{far}");
        assert_eq!(rock_seen(|_| -1.0, DVec3::ZERO, DVec3::X), None);
    }
}
