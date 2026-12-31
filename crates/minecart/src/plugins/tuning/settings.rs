//! Every setting on the tuning panel, in one table: its name in the file, its plain name, its range
//! and unit, and where its value lives. The panel is drawn from it, and a copied file is read back
//! by it (`super::file`).
//!
//! Only what the endless mine looks at is here (user, 2026-12-29: the tabs, without the old mine's
//! settings); what was left out is listed in `notes/rounds/tuning-panel.md`.

use minecart_gen::track::PlanParams;
use minecart_sim::{RollMode, RunawayParams, SimParams};

use crate::plugins::camera::CameraTuning;
use crate::plugins::cart::player_params;
use crate::plugins::cart_model::CartStyle;
use crate::plugins::input::InputTuning;
use crate::plugins::lighting::GraphicsSettings;

/// The values the panel sets, as they stand in the game.
#[derive(Debug, Clone, Copy)]
pub struct Values {
    pub sim: SimParams,
    pub input: InputTuning,
    pub plan: PlanParams,
    pub runaway: RunawayParams,
    pub cart: CartStyle,
    pub camera: CameraTuning,
    pub graphics: GraphicsSettings,
    /// Rock throws shadows.
    pub cast_shadows: bool,
    /// The forces drawn on the cart (F3).
    pub gizmos: bool,
    /// How fast time runs, 1 as it should.
    pub pace: f32,
}

impl Default for Values {
    fn default() -> Self {
        Self {
            sim: player_params(),
            input: InputTuning::default(),
            plan: PlanParams::default(),
            runaway: RunawayParams::default(),
            cart: CartStyle::default(),
            camera: CameraTuning::default(),
            graphics: GraphicsSettings::default(),
            cast_shadows: true,
            gizmos: false,
            pace: 1.0,
        }
    }
}

/// A page of the panel; the tabs hold them (`super::panel::Tab`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Wheels,
    Tub,
    Planks,
    Steel,
    Colours,
    Balance,
    Speed,
    Air,
    Runaway,
    Camera,
    Picture,
}

impl Page {
    pub fn name(self) -> &'static str {
        match self {
            Page::Wheels => "Wheels",
            Page::Tub => "Tub",
            Page::Planks => "Planks",
            Page::Steel => "Steel",
            Page::Colours => "Colours",
            Page::Balance => "Balance",
            Page::Speed => "Speed",
            Page::Air => "Air and keys",
            Page::Runaway => "Runaway cart",
            Page::Camera => "Camera",
            Page::Picture => "Picture",
        }
    }
}

/// How a setting is set.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// A slider and a number. The numbers here are the ones shown: the file's `times` as much.
    Slide {
        least: f64,
        most: f64,
        step: f64,
        unit: &'static str,
        times: f64,
    },
    Tick,
    /// One of a few: its word and its value in the file.
    Pick(&'static [(&'static str, f64)]),
}

pub struct Setting {
    pub page: Page,
    /// Its section and name in the file; no name: it is not written.
    pub section: &'static str,
    pub key: &'static str,
    /// Which of the file's `[a, b, c]` it is, for a colour.
    pub part: usize,
    pub name: &'static str,
    pub shape: Shape,
    pub help: &'static str,
    /// In the file's units.
    pub get: fn(&Values) -> f64,
    pub set: fn(&mut Values, f64),
}

/// What a value is in the game, as the number the file has.
trait Scalar {
    fn out(self) -> f64;
    fn back(v: f64) -> Self;
}

impl Scalar for f64 {
    fn out(self) -> f64 {
        self
    }
    fn back(v: f64) -> Self {
        v
    }
}

impl Scalar for f32 {
    fn out(self) -> f64 {
        self as f64
    }
    fn back(v: f64) -> Self {
        v as f32
    }
}

impl Scalar for u32 {
    fn out(self) -> f64 {
        self as f64
    }
    fn back(v: f64) -> Self {
        v.round() as u32
    }
}

impl Scalar for u64 {
    fn out(self) -> f64 {
        self as f64
    }
    fn back(v: f64) -> Self {
        v.round() as u64
    }
}

impl Scalar for bool {
    fn out(self) -> f64 {
        f64::from(u8::from(self))
    }
    fn back(v: f64) -> Self {
        v > 0.5
    }
}

const fn slide(least: f64, most: f64, step: f64, unit: &'static str) -> Shape {
    Shape::Slide {
        least,
        most,
        step,
        unit,
        times: 1.0,
    }
}

/// Metres in the file, centimetres on the panel.
const fn cm(least: f64, most: f64, step: f64) -> Shape {
    Shape::Slide {
        least,
        most,
        step,
        unit: "cm",
        times: 100.0,
    }
}

/// Half a width in metres in the file, the whole of it in centimetres on the panel.
const fn whole(least: f64, most: f64, step: f64) -> Shape {
    Shape::Slide {
        least,
        most,
        step,
        unit: "cm",
        times: 200.0,
    }
}

/// `cm` over a range the cart itself names.
const fn cm_in(range: &std::ops::RangeInclusive<f32>, step: f64) -> Shape {
    cm(
        *range.start() as f64 * 100.0,
        *range.end() as f64 * 100.0,
        step,
    )
}

const SHARE: Shape = Shape::Slide {
    least: 0.0,
    most: 100.0,
    step: 1.0,
    unit: "%",
    times: 100.0,
};

/// How fast time runs: never standing, never faster than it should.
const PACE: Shape = Shape::Slide {
    least: 20.0,
    most: 100.0,
    step: 10.0,
    unit: "%",
    times: 100.0,
};

/// Easy or hard, and the experiment that was between them.
const MODES: [RollMode; 3] = [RollMode::Kinematic, RollMode::Physical, RollMode::Assisted];

macro_rules! setting {
    ($page:ident, $section:literal, $key:literal, $name:literal, $shape:expr, $help:literal, $($at:tt)+) => {
        Setting {
            page: Page::$page,
            section: $section,
            key: $key,
            part: 0,
            name: $name,
            shape: $shape,
            help: $help,
            get: |t| t.$($at)+.out(),
            set: |t, v| t.$($at)+ = Scalar::back(v),
        }
    };
}

/// An angle: radians in the game, degrees in the file and on the panel.
macro_rules! angle {
    ($page:ident, $section:literal, $key:literal, $name:literal, $least:literal, $most:literal, $help:literal, $($at:tt)+) => {
        Setting {
            page: Page::$page,
            section: $section,
            key: $key,
            part: 0,
            name: $name,
            shape: slide($least, $most, 1.0, "°"),
            help: $help,
            get: |t| t.$($at)+.to_degrees(),
            set: |t, v| t.$($at)+ = v.to_radians(),
        }
    };
}

macro_rules! colour {
    ($key:literal, $part:literal, $name:literal, $of:ident) => {
        Setting {
            page: Page::Colours,
            section: "cart",
            key: $key,
            part: $part,
            name: $name,
            shape: SHARE,
            help: "The slider shows the colour it makes.",
            get: |t| t.cart.$of[$part].out(),
            set: |t, v| t.cart.$of[$part] = Scalar::back(v),
        }
    };
}

#[rustfmt::skip]
pub static SETTINGS: &[Setting] = &[
    setting!(Wheels, "cart", "wheel_radius", "Wheel size", whole(30.0, 90.0, 1.0), "Across the whole wheel.", cart.wheel_radius),
    setting!(Wheels, "cart", "wheel_half_thickness", "Wheel width", whole(4.0, 16.0, 0.1), "How wide the part is that rolls on the rail.", cart.wheel_half_thickness),
    setting!(Wheels, "cart", "flange_thickness", "Flange thickness", cm_in(&CartStyle::FLANGE_THICKNESS, 0.05), "The edge that hangs down inside the rail. A plain disc has none.", cart.flange_thickness),
    setting!(Wheels, "cart", "rim_depth", "Rim depth", cm(3.0, 15.0, 0.1), "From the outside of the wheel to its holes.", cart.rim_depth),
    setting!(Wheels, "cart", "recess", "Recess", cm_in(&CartStyle::RECESS, 0.1), "How far the disc with the holes sits behind the rim.", cart.recess),
    setting!(Wheels, "cart", "hub_radius", "Hub size", whole(8.0, 30.0, 0.5), "The round piece in the middle.", cart.hub_radius),
    setting!(Wheels, "cart", "wheel_holes", "Holes", slide(0.0, 10.0, 1.0, ""), "Round holes in the wheel. 0: spokes instead.", cart.wheel_holes),
    setting!(Wheels, "cart", "spokes", "Spokes", slide(0.0, 12.0, 1.0, ""), "Seen when there are no holes. 0: a plain disc.", cart.spokes),
    setting!(Wheels, "cart", "axle_half_spacing", "Between the axles", whole(60.0, 180.0, 1.0), "From the front wheels to the back wheels.", cart.axle_half_spacing),

    setting!(Tub, "cart", "tub_bottom", "Floor above the rails", cm(10.0, 60.0, 0.5), "", cart.tub_bottom),
    setting!(Tub, "cart", "tub_top", "Brim above the rails", cm(60.0, 140.0, 0.5), "", cart.tub_top),
    setting!(Tub, "cart", "half_width_bottom", "Width at the floor", whole(40.0, 120.0, 1.0), "", cart.half_width_bottom),
    setting!(Tub, "cart", "half_width_top", "Width at the brim", whole(60.0, 160.0, 1.0), "", cart.half_width_top),
    setting!(Tub, "cart", "half_len_bottom", "Length at the floor", whole(60.0, 200.0, 1.0), "", cart.half_len_bottom),
    setting!(Tub, "cart", "half_len_top", "Length at the brim", whole(80.0, 240.0, 1.0), "", cart.half_len_top),

    setting!(Planks, "cart", "planks", "Planks on a side", slide(0.0, 8.0, 1.0, ""), "0: plain grey sides.", cart.planks),
    setting!(Planks, "cart", "plank_gap", "Gap between planks", cm(0.0, 4.0, 0.1), "", cart.plank_gap),
    setting!(Planks, "cart", "plank_thickness", "Plank thickness", cm(0.0, 8.0, 0.1), "", cart.plank_thickness),
    setting!(Planks, "cart", "plank_jitter", "Crookedness", cm(0.0, 3.0, 0.1), "How far planks stand out of line.", cart.plank_jitter),
    setting!(Planks, "cart", "wood_relief", "Hewn surface", cm(0.0, 2.0, 0.1), "How deep the marks of the axe are.", cart.wood_relief),

    setting!(Steel, "cart", "strap_width", "Strap width", cm(0.0, 20.0, 0.1), "", cart.strap_width),
    setting!(Steel, "cart", "strap_thickness", "Strap thickness", cm(0.0, 5.0, 0.1), "", cart.strap_thickness),
    setting!(Steel, "cart", "rim_height", "Brim height", cm(0.0, 12.0, 0.1), "The steel band round the top.", cart.rim_height),
    setting!(Steel, "cart", "bands", "Bands round the tub", slide(0.0, 3.0, 1.0, ""), "1: the brim alone.", cart.bands),
    setting!(Steel, "cart", "corner_len", "Corner cap length", cm(0.0, 35.0, 0.5), "Along each side of the corner.", cart.corner_len),
    setting!(Steel, "cart", "corner_height", "Corner cap height", cm(0.0, 40.0, 0.5), "", cart.corner_height),
    setting!(Steel, "cart", "corner_thickness", "Corner cap thickness", cm(0.0, 12.0, 0.1), "It stands out once it is thicker than the straps.", cart.corner_thickness),
    setting!(Steel, "cart", "rivet_radius", "Rivet size", whole(0.0, 8.0, 0.1), "", cart.rivet_radius),
    setting!(Steel, "cart", "rivet_spacing", "Between rivets", cm(8.0, 40.0, 1.0), "", cart.rivet_spacing),

    colour!("wood", 0, "Wood: red", wood),
    colour!("wood", 1, "Wood: green", wood),
    colour!("wood", 2, "Wood: blue", wood),
    setting!(Colours, "cart", "wood_jitter", "Wood, how mixed", slide(0.0, 0.2, 0.01, ""), "How much the planks differ in colour.", cart.wood_jitter),
    colour!("steel", 0, "Steel: red", steel),
    colour!("steel", 1, "Steel: green", steel),
    colour!("steel", 2, "Steel: blue", steel),
    setting!(Colours, "cart", "steel_jitter", "Steel, how mixed", slide(0.0, 0.2, 0.01, ""), "How much the steel differs in colour.", cart.steel_jitter),
    setting!(Colours, "cart", "seed", "Another of the same", slide(1.0, 99.0, 1.0, ""), "The same cart with other small flaws.", cart.seed),

    Setting {
        page: Page::Balance, section: "", key: "roll_mode", part: 0,
        name: "Balance",
        shape: Shape::Pick(&[("Easy", 0.0), ("Hard", 1.0), ("Assisted", 2.0)]),
        help: "Also in the pause window. Assisted is an old experiment.",
        get: |t| MODES.iter().position(|m| *m == t.sim.roll_mode).unwrap_or(0) as f64,
        set: |t, v| t.sim.roll_mode = MODES[(v.max(0.0) as usize).min(MODES.len() - 1)],
    },
    angle!(Balance, "kinematic", "kin_phi_max_deg", "Tilt at a full lean", 5.0, 60.0, "Easy only.", sim.kin_phi_max),
    setting!(Balance, "kinematic", "kin_deadband", "Lean before it tilts", slide(0.0, 0.45, 0.01, "m"), "Easy only.", sim.kin_deadband),
    setting!(Balance, "kinematic", "kin_rate", "How fast it follows", slide(1.0, 30.0, 0.5, ""), "Easy only.", sim.kin_rate),
    setting!(Balance, "roll_body", "h", "Height of the weight", cm(30.0, 90.0, 1.0), "Higher: it tips sooner in a bend.", sim.h),
    setting!(Balance, "roll_body", "b", "Width it stands on", whole(60.0, 120.0, 1.0), "", sim.b),
    setting!(Balance, "roll_body", "y_max", "Reach of a lean", cm(40.0, 90.0, 1.0), "How far the weight can be moved.", sim.y_max),
    setting!(Balance, "roll_body", "k_w", "Speed of a lean", slide(5.0, 120.0, 1.0, ""), "How hard the weight is pulled across.", sim.k_w),
    setting!(Balance, "roll_body", "c_w", "Calmness of a lean", slide(0.0, 30.0, 0.5, ""), "Less: the weight swings past.", sim.c_w),
    setting!(Balance, "roll_body", "r_g", "Slowness to roll", slide(0.2, 1.5, 0.05, ""), "Hard only.", sim.r_g),
    setting!(Balance, "roll_body", "c_roll", "Calmness of the roll", slide(0.0, 6.0, 0.1, ""), "Hard only.", sim.c_roll),
    angle!(Balance, "roll_body", "phi_fail_deg", "Falls over at", 20.0, 80.0, "", sim.phi_fail),
    setting!(Balance, "roll_body", "e_land", "Bounce on landing", slide(0.0, 0.6, 0.01, ""), "When the lifted wheels come down again.", sim.e_land),
    setting!(Balance, "roll_body", "rail_catch", "Forgiven off the rail", cm(0.0, 20.0, 0.5), "How deep a wheel may drop beside the rail and still be caught.", sim.rail_catch),
    setting!(Balance, "assisted", "k_assist", "Help in Assisted", slide(0.0, 20.0, 0.5, ""), "Assisted only: how hard it is pulled upright.", sim.k_assist),

    setting!(Speed, "along_track", "gravity", "Gravity", slide(1.0, 20.0, 0.01, ""), "", sim.gravity),
    setting!(Speed, "along_track", "c_rr", "Drag of the wheels", slide(0.0, 0.05, 0.001, ""), "", sim.c_rr),
    setting!(Speed, "along_track", "k_2w", "Drag on two wheels", slide(0.3, 1.0, 0.01, ""), "Under 1: two wheels roll more easily.", sim.k_2w),
    setting!(Speed, "along_track", "c_scrub", "Drag in bends", slide(0.0, 0.3, 0.01, ""), "", sim.c_scrub),
    setting!(Speed, "along_track", "c_tilt", "Drag when tilted", slide(0.0, 0.02, 0.0002, ""), "", sim.c_tilt),
    setting!(Speed, "along_track", "c_drag", "Drag of the air", slide(0.0, 0.01, 0.0001, ""), "Sets how fast it can get.", sim.c_drag),
    setting!(Speed, "along_track", "mu_brake", "Brake strength", slide(0.1, 1.0, 0.01, ""), "", sim.mu_brake),
    setting!(Speed, "planner", "v_start", "Push at the start", slide(0.0, 15.0, 0.5, "m/s"), "From the next restart.", plan.v_start),
    setting!(Speed, "", "", "Time runs at", PACE, "Below 100 % the whole ride is slower. Not in the copied file.", pace),

    angle!(Air, "airborne", "phi_land_deg", "Tilt you can land with", 5.0, 60.0, "", sim.phi_land),
    setting!(Air, "airborne", "land_tol", "How near the rails", slide(0.05, 1.0, 0.05, "m"), "How far off a landing still counts.", sim.land_tol),
    angle!(Air, "kinematic", "kin_air_phi_max_deg", "Most tilt in the air", 0.0, 60.0, "Easy only.", sim.kin_air_phi_max),
    setting!(Air, "airborne", "k_air", "Steering in the air", slide(0.0, 5.0, 0.1, ""), "Hard only.", sim.k_air),
    setting!(Air, "input", "lean_ramp_rate", "How fast keys lean", slide(0.5, 10.0, 0.1, ""), "Keyboard and D-pad only.", input.lean_ramp_rate),
    setting!(Air, "planner", "switch_deadzone", "Lean for a switch", slide(0.0, 0.8, 0.01, ""), "From the next restart.", plan.switch_deadzone),

    setting!(Runaway, "runaway", "v_stall", "Comes below", slide(0.0, 3.0, 0.1, "m/s"), "Slower than this, and the runaway cart comes.", runaway.v_stall),
    setting!(Runaway, "runaway", "t_back", "Time before it comes", slide(0.0, 10.0, 0.5, "s"), "The endless mine starts with never. 0: the moment you stop.", runaway.t_back),
    setting!(Runaway, "runaway", "spawn_behind", "How far behind", slide(10.0, 100.0, 1.0, "m"), "", runaway.spawn_behind),
    setting!(Runaway, "runaway", "v_runaway", "Its speed", slide(3.0, 30.0, 0.5, "m/s"), "", runaway.v_runaway),
    setting!(Runaway, "runaway", "give_up_behind", "Gives up at", slide(50.0, 400.0, 5.0, "m"), "", runaway.give_up_behind),

    setting!(Camera, "camera", "arm_back", "Behind the cart", slide(2.0, 14.0, 0.1, "m"), "", camera.arm_back),
    setting!(Camera, "camera", "arm_up", "Above the rails", slide(0.5, 6.0, 0.1, "m"), "", camera.arm_up),
    setting!(Camera, "camera", "look_base", "Looks ahead", slide(0.0, 30.0, 0.5, "m"), "It always aims at the cart; this turns it into a bend sooner.", camera.look_base),
    setting!(Camera, "camera", "look_per_mps", "More ahead when fast", slide(0.0, 1.5, 0.05, ""), "", camera.look_per_mps),
    setting!(Camera, "camera", "pos_rate", "How closely it follows", slide(2.0, 30.0, 0.5, ""), "", camera.pos_rate),
    setting!(Camera, "camera", "landing_shake", "Shake on landing", slide(0.0, 2.0, 0.1, ""), "0: none.", camera.landing_shake),

    setting!(Picture, "picture", "headlight_range", "Headlight reach", slide(20.0, 160.0, 5.0, "m"), "Its shadows reach as far.", graphics.headlight_range),
    setting!(Picture, "picture", "shadow", "Headlight shadows", Shape::Tick, "", graphics.shadow),
    setting!(Picture, "picture", "cast_shadows", "Rock throws shadows", Shape::Tick, "On rock that comes into sight from now on.", cast_shadows),
    setting!(Picture, "picture", "msaa", "Smooth edges", Shape::Pick(&[("Off", 1.0), ("2x", 2.0), ("4x", 4.0), ("8x", 8.0)]), "", graphics.msaa),
    setting!(Picture, "picture", "vsync", "Wait for the screen", Shape::Tick, "Off: the frame counter shows what the PC could do.", graphics.vsync),
    setting!(Picture, "", "", "Forces on the cart", Shape::Tick, "Also on F3.", gizmos),
];

/// Decimals a step needs to be told from the next.
fn digits(step: f64) -> usize {
    (0..5)
        .find(|d| {
            let v = step * 10f64.powi(*d);
            (v - v.round()).abs() < 1e-6
        })
        .unwrap_or(5) as usize
}

/// `v` without the noise of a division, so that the file has 0.455 and not 0.45500000000000007.
fn clean(v: f64) -> f64 {
    (v * 1e6).round() / 1e6
}

impl Setting {
    /// Easy or hard is the player's own choice, not tuning: no reset and no file changes it.
    pub fn is_players(&self) -> bool {
        self.key == "roll_mode"
    }

    pub fn changed(&self, now: &Values, home: &Values) -> bool {
        let (now, home) = ((self.get)(now), (self.get)(home));
        // (Two that never end differ by no number.)
        !self.is_players() && now != home && (now - home).abs() > 1e-6
    }

    /// Set it to a number out of the file, kept in its range.
    pub fn put(&self, values: &mut Values, v: f64) {
        let v = match self.shape {
            Shape::Slide {
                least, most, times, ..
            } => clean(v.clamp(least / times, most / times)),
            Shape::Tick => v,
            // (One it does not know: as it was.)
            Shape::Pick(of) if !of.iter().any(|(_, w)| *w == v) => return,
            Shape::Pick(_) => v,
        };
        (self.set)(values, v);
    }

    /// The number shown, without its unit.
    pub fn number(&self, values: &Values) -> String {
        let Shape::Slide { step, times, .. } = self.shape else {
            return String::new();
        };
        let v = (self.get)(values) * times;
        // (`--no-runaway` and its like: a time that never ends.)
        if !v.is_finite() {
            return "never".into();
        }
        let mut s = format!("{v:.5}");
        // As many decimals as the step has, and more only for a number typed finer.
        let least = s.len() - 5 + digits(step);
        while s.len() > least && s.ends_with('0') {
            s.pop();
        }
        s.trim_end_matches('.').to_string()
    }

    /// The number with its unit, or the word of a choice.
    pub fn shown(&self, values: &Values) -> String {
        match self.shape {
            Shape::Slide { .. } if !(self.get)(values).is_finite() => self.number(values),
            Shape::Slide { unit, .. } => {
                let space = if unit.is_empty() || unit == "°" {
                    ""
                } else {
                    " "
                };
                format!("{}{space}{unit}", self.number(values))
            }
            Shape::Tick => String::new(),
            Shape::Pick(of) => {
                let v = (self.get)(values);
                let word = of.iter().find(|(_, w)| *w == v).map(|(word, _)| *word);
                word.unwrap_or("?").to_string()
            }
        }
    }

    /// Where the slider's thumb stands, 0 at the left end to 1.
    pub fn along(&self, values: &Values) -> f64 {
        let Shape::Slide {
            least, most, times, ..
        } = self.shape
        else {
            return 0.0;
        };
        (((self.get)(values) * times - least) / (most - least)).clamp(0.0, 1.0)
    }

    /// The thumb was pulled to `f`: the nearest step.
    pub fn slide_to(&self, values: &mut Values, f: f64) {
        if let Shape::Slide {
            least,
            most,
            step,
            times,
            ..
        } = self.shape
        {
            let shown = least + f.clamp(0.0, 1.0) * (most - least);
            self.put(values, (shown / step).round() * step / times);
        }
    }

    /// `by` steps up or down; of a few, the next ones; a tick is on at the right.
    pub fn nudge(&self, values: &mut Values, by: i64) {
        let v = (self.get)(values);
        match self.shape {
            Shape::Slide { step, times, .. } => {
                // (From between two steps, the first goes to the next one there is.)
                let at = v * times / step;
                let from = if by > 0 {
                    (at + 1e-3).floor()
                } else {
                    (at - 1e-3).ceil()
                };
                self.put(values, (from + by as f64) * step / times);
            }
            Shape::Tick => self.put(values, f64::from(u8::from(by > 0))),
            Shape::Pick(of) => {
                let n = of.len() as i64;
                let at = of.iter().position(|(_, w)| *w == v).unwrap_or(0) as i64;
                self.put(values, of[(at + by).rem_euclid(n) as usize].1);
            }
        }
    }

    /// A number typed on the panel, in the unit shown there; false if it is none.
    pub fn typed(&self, values: &mut Values, text: &str) -> bool {
        let Shape::Slide { times, .. } = self.shape else {
            return false;
        };
        match text.trim().replace(',', ".").parse::<f64>() {
            Ok(v) if v.is_finite() => {
                self.put(values, v / times);
                true
            }
            _ => false,
        }
    }

    /// The colour a colour's slider gives at its two ends.
    pub fn colours(&self, values: &Values) -> Option<[[f32; 3]; 2]> {
        let now = match self.key {
            "wood" => values.cart.wood,
            "steel" => values.cart.steel,
            _ => return None,
        };
        Some([0.0, 1.0].map(|v| {
            let mut c = now;
            c[self.part] = v;
            c
        }))
    }
}

/// The settings that differ from the start, in the table's order.
pub fn changed(now: &Values, home: &Values) -> Vec<usize> {
    let all = SETTINGS.iter().enumerate();
    all.filter(|(_, s)| s.changed(now, home))
        .map(|(i, _)| i)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn by_key(key: &str) -> &'static Setting {
        SETTINGS.iter().find(|s| s.key == key).expect("a setting")
    }

    #[test]
    fn every_value_the_game_has_fits_its_slider() {
        let mut starts = vec![Values::default()];
        starts.extend(CartStyle::PRESETS.map(|(_, cart)| Values {
            cart,
            ..Values::default()
        }));
        for start in &starts {
            for s in SETTINGS {
                let v = (s.get)(start);
                let mut again = *start;
                s.put(&mut again, v);
                let there = (s.get)(&again);
                assert!((there - v).abs() < 1e-6, "{}: {v} became {there}", s.name);
            }
        }
        assert!(changed(&starts[0], &starts[0]).is_empty());
    }

    #[test]
    fn each_setting_changes_its_own_value_and_no_other() {
        let home = Values::default();
        for (i, s) in SETTINGS.iter().enumerate() {
            let mut v = home;
            s.nudge(&mut v, 1);
            if (s.get)(&v) == (s.get)(&home) {
                s.nudge(&mut v, -1);
            }
            if s.is_players() {
                assert_eq!(v.sim.roll_mode, RollMode::Physical);
                assert!(changed(&v, &home).is_empty(), "the player's own");
            } else {
                assert_eq!(changed(&v, &home), [i], "{}", s.name);
            }
        }
    }

    #[test]
    fn the_cart_is_shown_in_whole_centimetres_and_kept_as_before() {
        let mut v = Values::default();
        let wheel = by_key("wheel_radius");
        assert_eq!(wheel.shown(&v), "36 cm");
        wheel.nudge(&mut v, 1);
        assert_eq!(v.cart.wheel_radius, 0.185);
        assert!(by_key("flange_thickness").typed(&mut v, "2,175"));
        assert_eq!(v.cart.flange_thickness, 0.02175);
        assert_eq!(by_key("flange_thickness").shown(&v), "2.175 cm");
        by_key("flange_thickness").nudge(&mut v, 1);
        assert_eq!(by_key("flange_thickness").shown(&v), "2.20 cm");
        assert!(!wheel.typed(&mut v, "wide"));
        assert!(wheel.typed(&mut v, "900"), "kept in its range");
        assert_eq!(wheel.shown(&v), "90 cm");
        assert_eq!(by_key("phi_fail_deg").shown(&v), "45°");
        assert_eq!(by_key("c_tilt").shown(&v), "0.0024");
        by_key("b").slide_to(&mut v, 0.51);
        assert_eq!(v.sim.b, 0.455, "no noise in the file");
        assert_eq!(by_key("msaa").shown(&v), "4x");
    }

    /// A run option sets the time before the runaway cart comes to infinity; the panel met it in its
    /// first hidden ride.
    #[test]
    fn a_time_without_end_is_shown_and_can_be_set_again() {
        let mut v = Values::default();
        v.runaway.t_back = f64::INFINITY;
        let t = by_key("t_back");
        assert_eq!((t.number(&v).as_str(), t.along(&v)), ("never", 1.0));
        assert!(t.shown(&v).starts_with("never"));
        t.nudge(&mut v, -1);
        assert_eq!(v.runaway.t_back, 10.0);
        let mut home = v;
        home.runaway.t_back = f64::INFINITY;
        assert!(t.changed(&v, &home) && !t.changed(&home, &home));
    }

    /// Time runs slower by the panel alone, in the steps the keys had, and no faster than it should.
    #[test]
    fn how_fast_time_runs_is_set_here() {
        let home = Values::default();
        let mut v = home;
        let time = SETTINGS.iter().find(|s| s.name == "Time runs at").unwrap();
        assert_eq!(time.shown(&v), "100 %");
        time.nudge(&mut v, 1);
        assert_eq!(v.pace, 1.0);
        time.nudge(&mut v, -1);
        assert_eq!((v.pace, time.shown(&v).as_str()), (0.9, "90 %"));
        time.nudge(&mut v, -20);
        assert_eq!((v.pace, time.shown(&v).as_str()), (0.2, "20 %"));
        assert!(time.changed(&v, &home));
    }

    #[test]
    fn a_colour_goes_back_to_its_preset() {
        let mut v = Values::default();
        let green = SETTINGS.iter().find(|s| s.name == "Wood: green").unwrap();
        green.nudge(&mut v, 1);
        assert_eq!(v.cart.preset_index(), None);
        green.nudge(&mut v, -1);
        assert_eq!(v.cart.preset_index(), CartStyle::default().preset_index());
        let [none, full] = green.colours(&v).unwrap();
        assert_eq!((none[1], full[1], none[0]), (0.0, 1.0, v.cart.wood[0]));
    }
}
