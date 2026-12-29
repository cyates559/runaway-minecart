//! The cart: simulation stepping in `FixedUpdate`, render interpolation in `Update`, and the
//! cart entity (meshes from `cart_model`, rebuilt live when the `CartStyle` changes). The visual roll is `φ` about the pivot rail; the tub
//! also sways a little with the weight shift `y` so the lean can be read (SPEC §9).

use bevy::prelude::*;
use glam::{DQuat, DVec3};
use minecart_gen::track::Frame;
use minecart_sim::{CartInput, CartState, Mode, RollMode, SimParams, StepReport};

use super::cart_model::{build_lantern, build_tub, build_wheel, CartStyle};
use super::input::PlayerInput;
use super::meshes::flat_material;
use super::runaway::RunawayWheel;
use super::track::{TrackSet, TrackState};
use super::world::{Paused, WorldOffset};

pub struct CartPlugin;

impl Plugin for CartPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CartSim>()
            .init_resource::<CartStyle>()
            .add_systems(Startup, (spawn_cart, apply_start_speed))
            .add_systems(FixedUpdate, step_cart.in_set(CartStepSet).after(TrackSet))
            .add_systems(
                Update,
                (
                    cycle_cart_style,
                    rebuild_cart_on_style_change,
                    interpolate_cart.in_set(CartVisualSet),
                )
                    .chain(),
            );
    }
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CartStepSet;

/// `Update` set that places the cart's visuals; the camera runs after it.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CartVisualSet;

/// Where the cart starts along the track: a little in, so the camera has tube behind it.
pub const START_S: f64 = 20.0;

/// Extra visual tub tilt at a full weight shift, degrees (SPEC §9 "a little extra visual sway").
pub const SWAY_DEG: f32 = 6.0;

/// Simulation state: previous and current fixed steps (for render interpolation) plus the last
/// step's diagnostics.
#[derive(Resource, Debug, Clone)]
pub struct CartSim {
    pub prev: CartState,
    pub cur: CartState,
    pub params: SimParams,
    pub report: StepReport,
    pub last_input: CartInput,
    /// Landing impacts (rad/s) since the camera last looked, so none is missed when several
    /// fixed steps run in one frame.
    pub pending_landings: Vec<f64>,
    /// Touchdowns from flights (normal impact speed, m/s) since the camera last looked.
    pub pending_impacts: Vec<f64>,
    /// Set when the cart derails; cleared by a restart.
    pub derailed_at: Option<f64>,
    /// Unpaused seconds since the last restart (keeps counting while derailed).
    pub run_time: f64,
    /// The stall timer and runaway cart (SPEC §7.6, R7), its constants, and the events it
    /// raised this step (drained by `runaway.rs`).
    pub runaway: minecart_sim::Runaway,
    pub runaway_params: minecart_sim::RunawayParams,
    pub runaway_events: Vec<minecart_sim::RunawayEvent>,
    /// The easiest mode ridden in since the last restart; `None` before the first step.
    easiest: Option<RollMode>,
}

impl Default for CartSim {
    fn default() -> Self {
        let st = CartState::at_rest(START_S);
        Self {
            prev: st,
            cur: st,
            params: player_params(),
            report: StepReport::default(),
            last_input: CartInput::default(),
            pending_landings: Vec::new(),
            pending_impacts: Vec::new(),
            derailed_at: None,
            run_time: 0.0,
            runaway: minecart_sim::Runaway::default(),
            runaway_params: minecart_sim::RunawayParams::default(),
            runaway_events: Vec::new(),
            easiest: None,
        }
    }
}

/// The player's starting sim parameters: the library default (which the planner and the
/// goldens are written against) with the easy roll mode, by user decision on 2026-12-14.
pub fn player_params() -> SimParams {
    SimParams {
        roll_mode: RollMode::Kinematic,
        ..SimParams::default()
    }
}

impl CartSim {
    /// Arc length to draw the cart at, between the last two fixed steps.
    pub fn visual_s(&self, alpha: f64) -> f64 {
        self.prev.s + (self.cur.s - self.prev.s) * alpha
    }

    /// Interpolated roll and weight shift.
    pub fn visual_roll(&self, alpha: f64) -> (f64, f64) {
        // Don't interpolate across a pivot change (φ jumps to 0 on landing).
        let phi = if self.prev.pivot == self.cur.pivot {
            self.prev.phi + (self.cur.phi - self.prev.phi) * alpha
        } else {
            self.cur.phi
        };
        let y = self.prev.y + (self.cur.y - self.prev.y) * alpha;
        (phi, y)
    }

    /// This step is ridden in the mode set now.
    pub fn note_mode(&mut self) {
        let now = self.params.roll_mode;
        self.easiest = Some(self.easiest.map_or(now, |e| e.easier(now)));
    }

    /// What the ride counts as: the easiest mode it was ridden in, for however short a time (user,
    /// 2026-12-29). A change while nothing rides, on the score card or back and forth in one pause,
    /// does not count.
    pub fn ridden_mode(&self) -> RollMode {
        self.easiest.unwrap_or(self.params.roll_mode)
    }

    /// Back to the start of the run at the push-off speed, keeping the tuning values.
    pub fn reset(&mut self, v_start: f64) {
        let params = self.params;
        let runaway_params = self.runaway_params;
        *self = Self {
            params,
            runaway_params,
            ..Self::default()
        };
        self.set_start_speed(v_start);
    }

    /// Put the (fresh) cart at the push-off speed (`PlanParams::v_start`).
    pub fn set_start_speed(&mut self, v_start: f64) {
        self.cur.v = v_start;
        self.prev = self.cur;
    }
}

fn apply_start_speed(
    mut sim: ResMut<CartSim>,
    settings: Res<super::track::PlanSettings>,
    cli: Res<crate::CliOptions>,
) {
    sim.set_start_speed(settings.0.v_start);
    // The test yard: no runaway cart, so the cart may be braked to a stop to look at a support.
    // (Nor in the mine without an end yet: user, 2026-12-26, "can be dropped for now".)
    if settings.0.yard || cli.endless {
        sim.runaway_params.t_back = f64::INFINITY;
    }
}

#[derive(Component)]
pub struct CartBody;

#[derive(Component)]
pub struct Wheel;

/// The tub mesh, which sways with the weight shift.
#[derive(Component)]
pub struct Tub;

/// The cart's current rendered frame, for the camera and other followers.
#[derive(Resource, Debug, Clone, Copy)]
pub struct CartPose {
    pub s: f64,
    /// Track frame at `s` (the camera follows the track even while the cart flies).
    pub frame: Frame,
    /// Where the body is drawn (render space).
    pub body_pos: Vec3,
    pub airborne: bool,
}

fn step_cart(
    mut sim: ResMut<CartSim>,
    input: Res<PlayerInput>,
    track: Res<TrackState>,
    paused: Res<Paused>,
    time: Res<Time<Fixed>>,
) {
    sim.prev = sim.cur;
    if paused.0 {
        return;
    }
    let dt = time.delta_secs_f64();
    if sim.derailed_at.is_none() {
        sim.note_mode();
    }
    let CartSim {
        cur,
        params,
        report,
        last_input,
        pending_landings,
        pending_impacts,
        derailed_at,
        run_time,
        runaway,
        runaway_params,
        runaway_events,
        ..
    } = &mut *sim;
    *run_time += dt;
    if derailed_at.is_some() {
        return;
    }
    *last_input = input.cart;
    // The planner's friction_scale(d) for the segment the cart is on (SPEC §5.3).
    params.friction_scale = track.info_at(cur.s).map_or(1.0, |i| i.friction_scale);
    *report = minecart_sim::step(cur, &input.cart, params, &track.track, dt);
    // The stall timer and the runaway cart (SPEC §7.6, R7); a ram derails the player.
    let ev = runaway.step(cur, &track.track, runaway_params, dt);
    if ev != minecart_sim::RunawayEvent::None {
        runaway_events.push(ev);
    }
    if matches!(ev, minecart_sim::RunawayEvent::Hit { .. }) {
        report.derailed = cur.derail_cause;
    }
    if let Some(omega) = report.landed {
        pending_landings.push(omega);
    }
    if report.lifted_off {
        info!(
            "lift-off at s = {:.1} m, v = {:.1} m/s ({}), run time {:.1} s",
            cur.s,
            cur.v,
            track
                .track
                .segment_at(cur.s)
                .map_or("-", |seg| seg.piece.name()),
            run_time
        );
    }
    if let Some(impact) = report.landed_air {
        pending_impacts.push(impact);
        info!(
            "landed at s = {:.1} m, impact {impact:.1} m/s, v = {:.1} m/s, roll {:.0}°",
            cur.s,
            cur.v,
            cur.phi.to_degrees()
        );
    }
    if let Some(cause) = report.derailed {
        *derailed_at = Some(*run_time);
        info!(
            "DERAILED ({cause:?}) at s = {:.1} m, v = {:.1} m/s, φ = {:.0}°, run time {:.1} s",
            cur.s,
            cur.v,
            cur.phi.to_degrees(),
            run_time
        );
    }
}

fn spawn_cart(
    mut commands: Commands,
    style: Res<CartStyle>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    lights: Option<Res<super::christmas::CartLights>>,
) {
    let tub = meshes.add(build_tub(&style));
    let wheel_meshes = [
        meshes.add(build_wheel(&style, 1.0)),
        meshes.add(build_wheel(&style, -1.0)),
    ];
    let lantern = meshes.add(build_lantern());
    let tub_mat = materials.add(flat_material(0.1, 0.8));
    let wheel_mat = materials.add(flat_material(0.6, 0.5));
    let lantern_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.85, 0.5),
        emissive: LinearRgba::rgb(12.0, 8.0, 3.0),
        ..default()
    });

    let wheels = style.wheel_offsets();
    commands
        .spawn((
            Name::new("Cart"),
            CartBody,
            Transform::IDENTITY,
            Visibility::default(),
        ))
        .with_children(|p| {
            let mut tub = p.spawn((Name::new("Tub"), Tub, Mesh3d(tub), MeshMaterial3d(tub_mat)));
            // The lamp's lens rides the tub, so it sways with the steel can round it (part of
            // the tub mesh) instead of sliding out from under the hood at a hard lean.
            tub.with_children(|t| {
                t.spawn((
                    Name::new("Headlight lens"),
                    HeadlightLens,
                    Mesh3d(lantern),
                    MeshMaterial3d(lantern_mat),
                    Transform::from_translation(style.headlight_pos()),
                ));
            });
            // In December the string of lights rides the tub, swaying with it.
            if let Some(lights) = &lights {
                tub.with_children(|t| lights.spawn_on(t, Vec3::ZERO));
            }
            for (i, pos) in wheels.into_iter().enumerate() {
                p.spawn((
                    Name::new(format!("Wheel {i}")),
                    Wheel,
                    Mesh3d(wheel_meshes[(pos.x > 0.0) as usize].clone()),
                    MeshMaterial3d(wheel_mat.clone()),
                    Transform::from_translation(pos),
                ));
            }
        });
}

/// The headlight's glowing lens on the tub's front (its steel case is part of the tub mesh); the
/// spot light (`lighting.rs`) sits just ahead of it.
#[derive(Component)]
pub struct HeadlightLens;

/// The headlight spot light, so a style change can move it with the lens.
#[derive(Component)]
pub struct Headlight;

/// F4 cycles the cart presets (L1 dev hotkey; the F2 panel has the sliders).
fn cycle_cart_style(keys: Res<ButtonInput<KeyCode>>, mut style: ResMut<CartStyle>) {
    if keys.just_pressed(KeyCode::F4) {
        next_cart_style(&mut style);
    }
}

/// The next of the presets (F4, the desktop's Start menu).
pub fn next_cart_style(style: &mut CartStyle) {
    let next = style
        .preset_index()
        .map_or(1, |i| (i + 1) % CartStyle::PRESETS.len());
    *style = CartStyle::PRESETS[next].1;
    info!("cart style → {}", CartStyle::PRESETS[next].0);
}

/// Rebuild the cart's meshes and move its parts when the style changes (panel or F4).
#[allow(clippy::type_complexity)]
fn rebuild_cart_on_style_change(
    style: Res<CartStyle>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut tub: Query<&mut Mesh3d, (With<Tub>, Without<Wheel>)>,
    mut wheels: Query<(&mut Mesh3d, &mut Transform), (With<Wheel>, Without<Tub>)>,
    mut lens: Query<&mut Transform, (With<HeadlightLens>, Without<Wheel>, Without<Headlight>)>,
    mut lamp: Query<&mut Transform, (With<Headlight>, Without<Wheel>, Without<HeadlightLens>)>,
) {
    if !style.is_changed() {
        return;
    }
    let tub_mesh = meshes.add(build_tub(&style));
    let wheel_meshes = [
        meshes.add(build_wheel(&style, 1.0)),
        meshes.add(build_wheel(&style, -1.0)),
    ];
    for mut m in &mut tub {
        m.0 = tub_mesh.clone();
    }
    for ((mut m, mut t), pos) in wheels.iter_mut().zip(style.wheel_offsets()) {
        m.0 = wheel_meshes[(pos.x > 0.0) as usize].clone();
        t.translation = pos;
    }
    for mut t in &mut lens {
        t.translation = style.headlight_pos();
    }
    for mut t in &mut lamp {
        t.translation = style.beam_pos();
    }
}

/// Rotation of a roll `φ` (clockwise seen from behind, lifting the left wheels) in the cart's
/// local frame (+X right, +Y up, −Z forward): a negative rotation about +Z.
pub fn roll_quat(phi: f64) -> Quat {
    Quat::from_rotation_z(-phi as f32)
}

fn roll_dquat(phi: f64) -> DQuat {
    DQuat::from_rotation_z(-phi)
}

/// Where the cart's body is and how it moves, in generation coordinates: the pose of the body
/// origin (the rail-plane point between the wheels) plus its velocity and angular velocity.
/// The renderer draws from it and the R4 ragdoll is spawned from it.
#[derive(Debug, Clone, Copy)]
pub struct BodyPose {
    pub pos: DVec3,
    pub rot: DQuat,
    pub vel: DVec3,
    pub omega: DVec3,
}

impl BodyPose {
    /// On the rails: rolled by `phi` about the pivot rail at local `x = pivot_x`, moving along
    /// the track at `v` with the track's turning rate plus the roll rate.
    pub fn on_rail(frame: &Frame, phi: f64, phi_dot: f64, pivot_x: f64, v: f64) -> Self {
        let frame_rot = frame.rotation();
        let rot = frame_rot * roll_dquat(phi);
        let pivot_world = frame.pos + frame_rot * DVec3::new(pivot_x, 0.0, 0.0);
        let pos = pivot_world - rot * DVec3::new(pivot_x, 0.0, 0.0);
        // Positive φ is clockwise seen from behind = a positive rotation about the forward tangent.
        let omega = frame.tangent * phi_dot + frame.tangent.cross(frame.curvature) * v;
        let vel = frame.tangent * v + omega.cross(pos - pivot_world);
        Self {
            pos,
            rot,
            vel,
            omega,
        }
    }

    /// In the air: the point mass plus the carried pitch rate and the free roll.
    pub fn airborne(air: &minecart_sim::AirState, phi: f64, phi_dot: f64) -> Self {
        let unrolled = air.rotation();
        let rot = unrolled * roll_dquat(phi);
        let omega = air.rot0 * DVec3::new(air.pitch_rate, 0.0, 0.0)
            + unrolled * DVec3::new(0.0, 0.0, -phi_dot);
        Self {
            pos: air.pos,
            rot,
            vel: air.vel,
            omega,
        }
    }

    /// The pose of the current sim state (no interpolation).
    pub fn of_state(state: &CartState, params: &SimParams, frame: &Frame) -> Self {
        match state.air {
            Some(air) if matches!(state.mode, Mode::Airborne | Mode::Derailed) => {
                Self::airborne(&air, state.phi, state.phi_dot)
            }
            _ => Self::on_rail(
                frame,
                state.phi,
                state.phi_dot,
                state.pivot.x(params.b).unwrap_or(0.0),
                state.v,
            ),
        }
    }
}

/// The pose on the rails as it is drawn: on two wheels the cart rests on the outer edge of the
/// rail's head, `tips_on` outside the middle the sim rolls it about, so that the wheels do not
/// sink into the steel ([`CartStyle::tips_on`]).
pub fn drawn_on_rail(
    frame: &Frame,
    phi: f64,
    phi_dot: f64,
    pivot_x: f64,
    v: f64,
    tips_on: f64,
) -> BodyPose {
    let out = if pivot_x == 0.0 {
        0.0
    } else {
        tips_on.copysign(pivot_x)
    };
    BodyPose::on_rail(frame, phi, phi_dot, pivot_x + out, v)
}

/// Where the two axles are drawn: each on the rails right under it and square to them, so that
/// in a curve the flanges stay beside the rails. The front one first; how far it is moved and
/// how it is turned, as the cart sees it.
#[derive(Debug, Clone, Copy, Default)]
pub struct Axles([(Vec3, Quat); 2]);

impl Axles {
    /// The cart's middle is at `s`, in `frame`, and it is rolled by `phi`; `rails` knows the
    /// track round it.
    pub fn on(
        style: &CartStyle,
        s: f64,
        frame: &Frame,
        phi: f64,
        rails: impl Fn(f64) -> Option<Frame>,
    ) -> Self {
        // (More than any curve asks for; the ways past an open switch may lie apart.)
        const MOST: f64 = 0.08;
        let (roll, unroll) = (roll_quat(phi), roll_quat(-phi));
        Self([1.0, -1.0].map(|ahead| {
            let Some(f) = rails(s + ahead * style.axle_half_spacing as f64) else {
                return default();
            };
            let aside = (f.pos - frame.pos).dot(frame.right);
            let turned = -f
                .tangent
                .dot(frame.right)
                .atan2(f.tangent.dot(frame.tangent));
            if aside.abs() > MOST {
                return default();
            }
            let turn = Quat::from_rotation_y(turned as f32);
            (unroll * (Vec3::X * aside as f32), unroll * turn * roll)
        }))
    }

    /// The wheel at `offset` ([`CartStyle::wheel_offsets`]), rolled by `spin`.
    pub fn wheel(&self, offset: Vec3, spin: Quat) -> Transform {
        let (aside, turned) = self.0[(offset.z > 0.0) as usize];
        Transform::from_translation(offset + aside).with_rotation(turned * spin)
    }

    /// Put a cart's wheels on the rails, each found by the corner it is at.
    pub fn place<'a>(
        &self,
        style: &CartStyle,
        spin: Quat,
        wheels: impl Iterator<Item = Mut<'a, Transform>>,
    ) {
        for mut w in wheels {
            let at = w.translation;
            let mine = |o: &Vec3| o.x * at.x > 0.0 && o.z * at.z > 0.0;
            if let Some(offset) = style.wheel_offsets().into_iter().find(mine) {
                *w = self.wheel(offset, spin);
            }
        }
    }
}

type TubQuery<'w, 's> =
    Single<'w, 's, &'static mut Transform, (With<Tub>, Without<CartBody>, Without<Wheel>)>;

/// The player's wheels alone (the runaway's follow the runaway).
type WheelQuery<'w, 's> =
    Query<'w, 's, &'static mut Transform, (With<Wheel>, Without<CartBody>, Without<RunawayWheel>)>;

/// Place the cart at the interpolated arc length, roll it about the pivot rail, and spin its
/// wheels.
#[allow(clippy::too_many_arguments)]
fn interpolate_cart(
    sim: Res<CartSim>,
    style: Res<CartStyle>,
    track: Res<TrackState>,
    flash: Res<super::track::SwitchFlash>,
    offset: Res<WorldOffset>,
    time: Res<Time<Fixed>>,
    mut commands: Commands,
    body: Single<&mut Transform, With<CartBody>>,
    mut wheels: WheelQuery,
    tub: TubQuery,
) {
    let alpha = time.overstep_fraction_f64();
    let s = sim.visual_s(alpha);
    let Some(frame) = track.track.eval(s) else {
        return;
    };
    let (phi, y) = sim.visual_roll(alpha);
    let mut body = body.into_inner();
    // In flight (and after a crash landing) the body is the free point mass, rolled about its
    // own origin; on the rails it rolls about the pivot rail.
    let mut tipped = phi;
    let in_air = sim.cur.air.is_some() && matches!(sim.cur.mode, Mode::Airborne | Mode::Derailed);
    if let (true, Some(cur_air)) = (in_air, sim.cur.air) {
        let (pos, rot) = match sim.prev.air {
            Some(prev_air) if sim.prev.mode == Mode::Airborne && sim.cur.mode == Mode::Airborne => {
                (
                    prev_air.pos.lerp(cur_air.pos, alpha),
                    prev_air.rotation().slerp(cur_air.rotation(), alpha),
                )
            }
            _ => (cur_air.pos, cur_air.rotation()),
        };
        body.rotation = rot.as_quat() * roll_quat(phi);
        body.translation = offset.render(pos);
    } else {
        // The pivot rail point stays fixed while the body rotates about it.
        let pivot_x = sim.cur.pivot.x(sim.params.b).unwrap_or(0.0);
        // On a Trap's sagging, kinked rails the cart rides the drawn rails: the planned
        // centreline is where the sim lives, the drawn offset is purely visual.
        let (dx, dy, droll) = track.track.segment_at(s).map_or((0.0, 0.0, 0.0), |seg| {
            super::hazard_dress::rail_ride_offset(seg, s, sim.params.b)
        });
        let ride_frame = Frame {
            pos: frame.pos + frame.right * dx + frame.up * dy,
            ..frame
        };
        tipped += droll;
        let pose = drawn_on_rail(
            &ride_frame,
            tipped,
            sim.cur.phi_dot,
            pivot_x,
            sim.cur.v,
            style.tips_on(),
        );
        body.rotation = pose.rot.as_quat();
        body.translation = offset.render(pose.pos + flash.snap_offset(sim.run_time));
    }
    commands.insert_resource(CartPose {
        s,
        frame,
        body_pos: body.translation,
        airborne: in_air,
    });

    // Tub sway from the weight shift, about the tub floor.
    let sway = (y / sim.params.y_max) as f32 * SWAY_DEG.to_radians();
    let mut tub = tub.into_inner();
    let floor = Vec3::new(0.0, style.tub_bottom, 0.0);
    tub.rotation = roll_quat(sway as f64);
    tub.translation = floor - tub.rotation * floor;

    // Rolling forward (−Z) with the axle along +X turns the wheel about −X.
    let spin = Quat::from_rotation_x(-(s / style.wheel_radius as f64) as f32);
    let axles = if in_air {
        Axles::default()
    } else {
        Axles::on(&style, s, &frame, tipped, |s| track.track.eval(s))
    };
    axles.place(&style, spin, wheels.iter_mut());
}
