//! The cart full of TNT that closes a track of the endless mine (round `tnt-cart`), as it is
//! drawn and as a wreck hits it. It is the player's own cart, built from the live [`CartStyle`]
//! without its headlight: whatever the user changes on the cart changes here too. What is heaped
//! in it and what fell out is `minecart_gen::tnt`'s, by the seed.
//!
//! What lies on the ground hangs on no style and is drawn with the track ([`FullCart::spill`], in
//! `place.rs`); cart and heap are put there here, once their place is up.

use std::sync::Arc;

use bevy::camera::visibility::VisibilityRange;
use bevy::prelude::*;
use glam::{DQuat, DVec3};
use minecart_gen::tnt::{Face, Loose, Of, Tnt, TntCart, Tub, Wheel};
use minecart_gen::track::{Frame, Segment};

use super::cart::Axles;
use super::cart_model::{build_bare_tub, build_wheel, CartStyle};
use super::christmas::CartLights;
use super::derail::{rock_collider, Crash, DerailSet};
use super::meshes::{flat_material, FlatMesh};
use super::place::{Place, FAR};
use super::world::WorldOffset;

/// The user's red, and the rest as on the page they chose from (`scripts/obstacle-sketch-2.py`).
const PAPER: [f32; 3] = [0.78, 0.16, 0.11];
const FUSE: [f32; 3] = [0.80, 0.76, 0.66];
const BAND: [f32; 3] = [0.20, 0.18, 0.17];
/// How much paler a stick's ends are, and how much one may be lighter or darker than another.
const PALER: f32 = 1.28;
const SHADES: f32 = 0.10;
/// Between the bundles one looks at this, not at the tub's floor: so far under the brim.
const DARK: ([f32; 3], f32) = ([0.22, 0.05, 0.04], 0.2);
/// The carts this near to a crash are there for the wreck, metres.
const WRECK: f64 = 70.0;

pub struct TntCartPlugin;

impl Plugin for TntCartPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, fill).add_systems(
            FixedUpdate,
            stand_for_wreck
                .after(DerailSet)
                .run_if(resource_exists::<Place>),
        );
    }
}

/// One of them on a line of a place, in the place's own metres.
#[derive(Clone)]
pub struct FullCart {
    /// The line round it.
    seg: Segment,
    /// The metre of the line at which it closes it.
    z: f64,
    cart: TntCart,
    spill: Vec<Tnt>,
    /// The wheels that came off it.
    loose: Vec<Loose>,
}

/// Its entity: the cart and its heap hang under it. It stands about `middle`.
#[derive(Component)]
pub struct FullCartAt {
    pub cart: FullCart,
    pub middle: DVec3,
}

impl FullCart {
    /// `floor`: how high the ground is over the rails, by the metre of the line and metres to
    /// the right.
    pub fn of(seg: &Segment, z: f64, cart: TntCart, floor: &dyn Fn(f64, f64) -> f64) -> Self {
        Self {
            seg: seg.clone(),
            z,
            cart,
            spill: cart.spill(&|along, x| floor(z + along, x)),
            loose: cart.loose(&|along, x| floor(z + along, x)),
        }
    }

    /// The rails so many metres past where it closes them; straight on past the line's end.
    fn rails(&self, along: f64) -> Frame {
        let s = self.z + along;
        let on = s.clamp(self.seg.s_start(), self.seg.s_end());
        let mut f = self.seg.eval(on);
        f.pos += f.tangent * (s - on);
        f
    }

    /// Where the cart stands.
    fn pose(&self, tub: &Tub) -> (DVec3, DQuat) {
        let stand = self.cart.stand(tub);
        let f = self.rails(stand.at.z);
        let pos = f.pos + f.right * stand.at.x + f.up * stand.at.y;
        (pos, f.rotation() * stand.rot)
    }

    /// The spots of something on the ground whose middle is at `z`, out in the place.
    fn out(&self, z: f64) -> impl Fn(DVec3) -> DVec3 {
        let f = self.rails(z);
        move |p| f.pos + f.right * p.x + f.up * p.y + f.tangent * (p.z - z)
    }

    /// What fell out of it, drawn.
    pub fn spill(&self, offset: &WorldOffset) -> Mesh {
        let mut m = FlatMesh::new();
        for t in &self.spill {
            let out = self.out(t.mid.z);
            draw(&mut m, &t.faces(), |p| offset.render(out(p)));
        }
        m.build()
    }

    /// How a wheel that came off lies, for the wheel's mesh ([`build_wheel`]: its axle along
    /// `x`, its flange inward), and what of it lies over the middle of that.
    fn lies(&self, w: &Loose, style: &CartStyle) -> (DVec3, DQuat) {
        let (f, out) = (self.rails(w.mid.z), self.out(w.mid.z));
        let up = (f.right * w.up.x + f.up * w.up.y + f.tangent * w.up.z).normalize();
        // Its outer side looks to -x on the left, to +x on the right.
        let left = w.corner.is_multiple_of(2);
        let x = if left == w.outside_up { -up } else { up };
        let turn = DQuat::from_axis_angle(up, w.spin) * DQuat::from_rotation_arc(DVec3::X, x);
        let inside = f64::from(style.wheel_span().0) * if left { 1.0 } else { -1.0 };
        (out(w.mid) - turn * DVec3::X * inside, turn)
    }

    /// What a wreck hits, corner by corner of its triangles, out in the place: the tub with its
    /// heap, the wheels it still has, what fell out, and the wheels that came off.
    fn hit(&self, tub: &Tub) -> [Vec<DVec3>; 4] {
        let (pos, rot) = self.pose(tub);
        let heap = self.cart.heap(tub);
        let heap = heap.iter().flat_map(Tnt::hull).flatten().map(back);
        let own = tub.hull().into_iter().flatten().chain(heap);
        let wheels = (tub.hubs().into_iter().zip(self.cart.wheels()).enumerate())
            .filter(|(_, (_, wheel))| *wheel == Wheel::Whole)
            .flat_map(|(corner, (mid, _))| {
                let on_its_axle = Loose {
                    corner,
                    mid,
                    up: DVec3::X,
                    outside_up: true,
                    spin: 0.0,
                };
                on_its_axle.hull(tub).into_iter().flatten()
            });
        let spill = self.spill.iter().flat_map(|t| {
            let out = self.out(t.mid.z);
            t.hull().into_iter().flatten().map(out)
        });
        let loose = self.loose.iter().flat_map(|w| {
            let out = self.out(w.mid.z);
            w.hull(tub).into_iter().flatten().map(out)
        });
        [
            own.map(|p| pos + rot * p).collect(),
            wheels.map(|p| pos + rot * p).collect(),
            spill.collect(),
            loose.collect(),
        ]
    }

    /// All that for a wreck to hit: triangles about a spot.
    fn hull(&self, tub: &Tub) -> (DVec3, Vec<[f32; 3]>) {
        let pos = self.pose(tub).0;
        let all = self.hit(tub).into_iter().flatten();
        (pos, all.map(|p| (p - pos).as_vec3().to_array()).collect())
    }
}

/// From `z` ahead to the game's axes.
fn back(p: DVec3) -> DVec3 {
    DVec3::new(p.x, p.y, -p.z)
}

/// The cart as the TNT has to know it.
fn tub_of(st: &CartStyle) -> Tub {
    let (half_w, bottom, top, half_l) = st.tub_box();
    let (_, thick) = st.wheel_span();
    Tub {
        half_w: half_w.into(),
        half_l: half_l.into(),
        y: (bottom.into(), top.into()),
        skin: (st.plank_thickness + st.strap_thickness).into(),
        wheel: f64::from(st.wheel_radius) + 0.03,
        axles: st.axle_half_spacing.into(),
        thick: thick.into(),
    }
}

fn draw(m: &mut FlatMesh, faces: &[Face], at: impl Fn(DVec3) -> Vec3) {
    for f in faces {
        let k = 1.0 + SHADES * f.shade as f32;
        let (c, k) = match f.of {
            Of::Paper => (PAPER, k),
            Of::End => (PAPER, k * PALER),
            Of::Fuse => (FUSE, 1.0),
            Of::Band => (BAND, 1.0),
        };
        let [r, g, b] = c.map(|v| (v * k).min(1.0));
        let p: Vec<Vec3> = f.p.iter().map(|p| at(*p)).collect();
        m.polygon(&p, Color::srgb(r, g, b), at(f.out));
    }
}

/// The heap as one mesh, in the cart's own frame, with the bare ends of the axles whose wheel is
/// broken.
fn heap(cart: &TntCart, tub: &Tub, steel: [f32; 3]) -> Mesh {
    let mut m = FlatMesh::new();
    for (hub, _) in (tub.hubs().iter().zip(cart.wheels())).filter(|w| w.1 != Wheel::Whole) {
        // (From inside the tub's own axle to where the wheel's outer side was.)
        let (inner, outer) = (hub.x.abs() - tub.thick - 0.02, hub.x.abs() + tub.thick);
        let mid = DVec3::new(0.5 * (inner + outer) * hub.x.signum(), hub.y, hub.z);
        let half = 0.5 * (outer - inner) as f32;
        let color = Color::srgb(steel[0], steel[1], steel[2]);
        m.prism(mid.as_vec3(), Vec3::X, 0.029, half, 10, color, color);
    }
    for t in cart.heap(tub) {
        draw(&mut m, &t.faces(), |p| back(p).as_vec3());
    }
    let ([r, g, b], under) = DARK;
    let y = tub.y.1 as f32 - under;
    let (w, l) = (tub.half_w as f32 - 0.05, tub.half_l as f32 - 0.05);
    let corner = |x: f32, z: f32| Vec3::new(x * w, y, z * l);
    m.quad(
        corner(-1.0, -1.0),
        corner(1.0, -1.0),
        corner(1.0, 1.0),
        corner(-1.0, 1.0),
        Color::srgb(r, g, b),
        Vec3::Y * 100.0,
    );
    m.build()
}

/// What all of them share.
struct Shared {
    tub: Handle<Mesh>,
    wheels: [Handle<Mesh>; 2],
    wood: Handle<StandardMaterial>,
    steel: Handle<StandardMaterial>,
    tnt: Handle<StandardMaterial>,
}

/// Puts the cart and its heap where one has come up, and all of them anew when the cart's look
/// changes (F2, F4).
#[allow(clippy::too_many_arguments)]
fn fill(
    style: Res<CartStyle>,
    lights: Option<Res<CartLights>>,
    mut shared: Local<Option<Shared>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut carts: Query<(Entity, Ref<FullCartAt>, &mut Transform)>,
    mut commands: Commands,
) {
    let anew = style.is_changed();
    if carts.iter().all(|c| !c.1.is_added() && !anew) {
        return;
    }
    if anew || shared.is_none() {
        *shared = Some(Shared {
            tub: meshes.add(build_bare_tub(&style)),
            wheels: [1.0, -1.0].map(|inner| meshes.add(build_wheel(&style, inner))),
            wood: materials.add(flat_material(0.1, 0.9)),
            steel: materials.add(flat_material(0.5, 0.6)),
            tnt: materials.add(flat_material(0.0, 0.95)),
        });
    }
    let Some(shared) = &*shared else { return };
    let tub = tub_of(&style);
    for (e, at, mut stands) in &mut carts {
        if !anew && !at.is_added() {
            continue;
        }
        let full = &at.cart;
        let (pos, rot) = full.pose(&tub);
        *stands =
            Transform::from_translation((pos - at.middle).as_vec3()).with_rotation(rot.as_quat());
        // On the rails each axle stands as the player's do.
        let axles = if full.cart.off {
            Axles::default()
        } else {
            let along = full.cart.stand(&tub).at.z;
            let rails = |s: f64| Some(full.rails(s));
            Axles::on(&style, along, &full.rails(along), 0.0, rails)
        };
        let spin = Quat::from_rotation_x((full.cart.seed % 628) as f32 * 0.01);
        let seen = VisibilityRange::abrupt(0.0, FAR);
        let load = meshes.add(heap(&full.cart, &tub, style.steel));
        commands
            .entity(e)
            .despawn_related::<Children>()
            .with_children(|p| {
                let mut tub = p.spawn((
                    Name::new("TNT cart tub"),
                    Mesh3d(shared.tub.clone()),
                    MeshMaterial3d(shared.wood.clone()),
                    seen.clone(),
                ));
                // In December it wears the lights that every cart does.
                if let Some(lights) = &lights {
                    tub.with_children(|t| lights.spawn_on(t, Vec3::ZERO));
                }
                p.spawn((
                    Name::new("TNT cart heap"),
                    Mesh3d(load),
                    MeshMaterial3d(shared.tnt.clone()),
                    seen.clone(),
                ));
                let whole = (style.wheel_offsets().into_iter().enumerate())
                    .filter(|w| full.cart.wheels()[w.0] == Wheel::Whole)
                    .map(|(n, offset)| (n, axles.wheel(offset, spin)));
                let loose = full.loose.iter().map(|w| {
                    let (at, turned) = full.lies(w, &style);
                    let (at, turned) = (rot.inverse() * (at - pos), rot.inverse() * turned);
                    let at = Transform::from_translation(at.as_vec3());
                    (w.corner, at.with_rotation(turned.as_quat()))
                });
                for (corner, at) in whole.chain(loose) {
                    p.spawn((
                        Name::new("TNT cart wheel"),
                        Mesh3d(shared.wheels[corner % 2].clone()),
                        MeshMaterial3d(shared.steel.clone()),
                        at,
                        seen.clone(),
                    ));
                }
            });
    }
}

/// The carts about a crash stand there for the wreck to hit, as heavy as the rock: like a
/// boulder they stay where they are.
fn stand_for_wreck(
    place: Res<Place>,
    crash: Res<Crash>,
    offset: Res<WorldOffset>,
    style: Res<CartStyle>,
    carts: Query<&FullCartAt>,
    mut done: Local<u64>,
    mut commands: Commands,
) {
    if !crash.active() || *done == crash.count {
        return;
    }
    *done = crash.count;
    let (tub, at) = (tub_of(&style), offset.0 + crash.focus.as_dvec3());
    for stand in place.stands() {
        let near = stand.back(at);
        for full in &carts {
            if full.cart.rails(0.0).pos.distance(near) > WRECK {
                continue;
            }
            let (mid, faces) = full.cart.hull(&tub);
            let there = (stand.out(mid), stand.turn, Arc::new(faces));
            rock_collider(&mut commands, &offset, &there);
        }
    }
}

#[cfg(test)]
mod tests {
    use minecart_gen::mine::in_way::What;
    use minecart_gen::mine::joined::Joined;
    use minecart_gen::mine::net::Net;
    use minecart_gen::mine::rock::{Digging, Look, Rock, Way};
    use minecart_gen::mine::{Id, Places, Settings};
    use minecart_gen::timber::GAUGE_HALF;

    use super::super::in_way::crib_top;
    use super::super::in_way::tests::{meets, on, triangles, Tri};
    use super::super::place::draw_track_by;
    use super::*;

    /// Places with carts full of TNT: on cribs, on gravel and at dead ends, on the rails and off
    /// them (`cargo run -p minecart_gen --example tnt -- 1-30 rock` finds more).
    const PLACES: [(u64, Id); 5] = [
        (1, (1, 1, 7)),
        (2, (1, 0, 11)),
        (5, (1, 0, 3)),
        (10, (1, 0, 3)),
        (14, (1, 0, 11)),
    ];

    fn corners(m: &Mesh) -> Vec<DVec3> {
        let at = m.attribute(Mesh::ATTRIBUTE_POSITION).expect("positions");
        let at = at.as_float3().expect("of three").iter();
        at.map(|p| Vec3::from(*p).as_dvec3()).collect()
    }

    /// How far two lots of spots differ in how far they reach, the most of these ways.
    fn differ(a: &[DVec3], b: &[DVec3], ways: &[DVec3]) -> f64 {
        let reach = |all: &[DVec3], way: DVec3| {
            let far = all.iter().map(|p| p.dot(way));
            far.fold(f64::NEG_INFINITY, f64::max)
        };
        let one = |way: &DVec3| (reach(a, *way) - reach(b, *way)).abs();
        ways.iter().map(one).fold(0.0, f64::max)
    }

    /// Whether a spot is in a cart that passes on a line, upright or on two wheels however far
    /// it leans.
    fn in_passing(way: &Way, p: DVec3) -> bool {
        way.samples.iter().step_by(4).any(|s| {
            let d = p - s.frame.pos;
            if d.length_squared() > 9.0 || d.dot(s.frame.tangent).abs() > 0.8 {
                return false;
            }
            let (x, y) = (d.dot(s.frame.right), d.dot(s.frame.up));
            [-40.0_f64, -20.0, 0.0, 20.0, 40.0].iter().any(|lean| {
                // (About the rail it leans over.)
                let rail = GAUGE_HALF * lean.signum();
                let (sin, cos) = lean.to_radians().sin_cos();
                let own = (
                    rail + (x - rail) * cos - y * sin,
                    (x - rail) * sin + y * cos,
                );
                own.0.abs() < 0.6 && (0.05..1.6).contains(&own.1)
            })
        })
    }

    /// Everything about the carts of one place that is wrong, and how many stand on the rails and
    /// off them.
    fn look(seed: u64, id: Id) -> (Vec<String>, [usize; 2]) {
        let places = Places::new(seed);
        let dug = places.dig(id, &Settings::default());
        let mut net = Net::of([&dug]).expect("a net");
        let rock = Rock::new(&places, &dug, &Digging::default(), Look::of(seed, id));
        net.dug(id, &rock);
        let rock = Joined::of(vec![Arc::new(rock)]);
        let whole: Vec<(f64, f64)> = rock.ways.iter().map(|w| (0.0, w.len())).collect();
        let dress: Vec<_> = (0..whole.len()).map(|n| rock.dress(n, whole[n])).collect();
        let drawn = draw_track_by(&rock, &dress, &whole, |t| {
            let of = [&t.rails, &t.wood, &t.far].map(|m| triangles(&t, m));
            (t.tnt, of)
        });
        let style = CartStyle::default();
        let tub = tub_of(&style);
        let (mut wrong, mut n) = (Vec::new(), [0; 2]);
        for (line, way) in rock.ways.iter().enumerate() {
            for what in &way.in_way {
                let What::Closed(stop) = what else { continue };
                let Some(cart) = stop.tnt() else { continue };
                n[usize::from(cart.off)] += 1;
                let here = format!("mine {seed} {id:?} line {line} at {:.0}", stop.z);
                let mut say = |what: String| wrong.push(format!("{here}: {what}"));
                // It is there once, with the stretch it lies in.
                let own = |f: &&FullCart| f.cart == cart && f.z == stop.z;
                let mut full = drawn.iter().flat_map(|d| &d.0).filter(own);
                let (Some(full), None) = (full.next(), full.next()) else {
                    say("not there once".into());
                    continue;
                };
                let near = |k: usize| -> Vec<Tri> {
                    let mid = way.at(stop.z).pos;
                    let all = drawn.iter().flat_map(|d| &d.1[k]).copied();
                    all.filter(|t| t[0].distance(mid) < 8.0).collect()
                };
                // The wreck hits what is drawn: the cart and its heap, the spill, loose wheels.
                let (pos, rot) = full.pose(&tub);
                let out = |m: &Mesh| corners(m).into_iter().map(move |p| pos + rot * p);
                let own: Vec<DVec3> = out(&build_bare_tub(&style))
                    .chain(out(&heap(&full.cart, &tub, style.steel)))
                    .collect();
                let zero = WorldOffset(pos);
                let spill: Vec<DVec3> = (corners(&full.spill(&zero)).into_iter())
                    .map(|p| pos + p)
                    .collect();
                let loose: Vec<DVec3> = (full.loose.iter())
                    .flat_map(|w| {
                        let inner = if w.corner % 2 == 0 { 1.0 } else { -1.0 };
                        let (at, turned) = full.lies(w, &style);
                        let all = corners(&build_wheel(&style, inner));
                        all.into_iter().map(move |p| at + turned * p)
                    })
                    .collect();
                let [hit, _, hit_spill, hit_loose] = full.hit(&tub);
                let axes = [DVec3::X, DVec3::Y, DVec3::Z].map(|a| rot * a);
                let sides = [axes[0], -axes[0], axes[1], axes[2], -axes[2]];
                let far = differ(&own, &hit, &sides);
                if far > 0.1 {
                    say(format!("the wreck hits its cart {far:.2} m off"));
                }
                let round = [DVec3::X, DVec3::Y, DVec3::Z].map(|a| [a, -a]);
                for (name, a, b) in [
                    ("spill", &spill, &hit_spill),
                    ("wheels", &loose, &hit_loose),
                ] {
                    let far = differ(a, b, round.as_flattened());
                    if a.is_empty() != b.is_empty() || far > 0.1 {
                        say(format!("the wreck hits its {name} {far:.2} m off"));
                    }
                }
                let (mid, faces) = full.hull(&tub);
                let all: usize = full.hit(&tub).iter().map(Vec::len).sum();
                if mid != pos || faces.len() != all {
                    say("not all of it is there for the wreck".into());
                }
                // Its spill is drawn once near by and once from afar.
                for (k, name) in [(1, "near by"), (2, "from afar")] {
                    let there = near(k);
                    let middle = |t: &[DVec3]| (t[0] + t[1] + t[2]) / 3.0;
                    let times = |t: &[DVec3]| {
                        let c = middle(t);
                        there
                            .iter()
                            .filter(|o| middle(&o[..]).distance(c) < 2e-3)
                            .count()
                    };
                    let some = spill.as_chunks::<3>().0.iter().step_by(41);
                    let off = some.filter(|t| times(&t[..]) != 1).count();
                    if off > 0 {
                        say(format!("{off} faces of its spill not once {name}"));
                    }
                }
                // Its near end is where the cart meets it.
                let along = |p: &DVec3| on(way, stop.z, *p).z;
                let first = own.iter().map(along).fold(f64::INFINITY, f64::min);
                if (first - stop.z).abs() > 0.1 {
                    say(format!("begins at {first:.2}, not {:.2}", stop.z));
                }
                let host = net.line((id, line)).expect("the line");
                let met = |m: &&(f64, minecart_gen::track::Hazard)| m.1.tnt() == Some(cart);
                if host.meets.iter().filter(met).count() != 1 {
                    say("the cart does not meet it once".into());
                }
                // What lies before it is ridden over.
                for p in &spill {
                    let p = on(way, stop.z, *p);
                    if p.z < stop.z && p.x.abs() < 0.75 && p.y > 0.25 {
                        say(format!("in the way before it: {p:.2}"));
                    }
                }
                // Nothing on the ground lies in the cribs' timber.
                let cribs = &dress[line].cribs;
                let sunk = |p: &&DVec3| {
                    let p = on(way, stop.z, **p);
                    let top = |c: &(f64, _)| crib_top((p.z - c.0).abs(), p.x.abs() - GAUGE_HALF);
                    let top = cribs
                        .iter()
                        .filter_map(top)
                        .fold(f64::NEG_INFINITY, f64::max);
                    p.y < top - 0.05
                };
                let all = spill.len() + loose.len();
                let n = spill.iter().chain(&loose).filter(sunk).count();
                // (A corner may dip into a beam's edge between the spots it was laid by.)
                if n * 100 > all {
                    say(format!("{n} of {all} corners of its spill in a crib"));
                }
                // Whole rails run under it, and no stop stands before it.
                let rails = near(0);
                for (s, x) in [0.3, 0.7, 1.1]
                    .map(|s| [(s, -GAUGE_HALF), (s, GAUGE_HALF)])
                    .as_flattened()
                {
                    let f = way.at(stop.z + s);
                    if !meets(&rails, f.pos + f.right * *x + f.up * 0.02, -f.up, 0.06) {
                        say(format!("no rail under it at {s}, {x}"));
                    }
                }
                let f = way.at(stop.z);
                if meets(
                    &near(1),
                    f.pos + f.up * 0.62 - f.tangent * 3.0,
                    f.tangent,
                    3.2,
                ) {
                    say("a stop before it".into());
                }
                // Every other line is free of it, also for a cart that leans toward it.
                let all: Vec<DVec3> = full.hit(&tub).into_iter().flatten().collect();
                for (n, w) in rock.ways.iter().enumerate().filter(|x| x.0 != line) {
                    if all.iter().any(|p| in_passing(w, *p)) {
                        say(format!("reaches into the way of line {n}"));
                    }
                }
            }
        }
        (wrong, n)
    }

    #[test]
    fn a_wreck_hits_the_tnt_cart_as_drawn_and_the_next_lane_is_free() {
        let all: Vec<_> = PLACES.map(|(seed, id)| look(seed, id)).into();
        let n = [0, 1].map(|k| all.iter().map(|x| x.1[k]).sum::<usize>());
        println!("{} on the rails, {} off them", n[0], n[1]);
        let wrong: Vec<&String> = all.iter().flat_map(|x| &x.0).collect();
        wrong.iter().for_each(|w| println!("{w}"));
        assert!(wrong.is_empty(), "{} things wrong", wrong.len());
        assert!(n[0] >= 2 && n[1] >= 2, "{n:?}");
    }
}
