//! The net of the new mine (round `mine-4`) ridden with the cart's own step: over two places,
//! every way out of every switch, taken by a lean as a player takes it.

use minecart_gen::mine::drive::plans;
use minecart_gen::mine::net::{Net, Rail, Ways};
use minecart_gen::mine::{grade_at, Id, Places, Settings};
use minecart_gen::track::{Route, SpeedModel, Track};
use minecart_sim::bot::{drive, BotAction, BotParams};
use minecart_sim::{choice_signal, step, CartState, DerailCause, Mode, RollMode, SimParams};

const DT: f64 = 1.0 / 120.0;
const DEADZONE: f64 = 0.12;
/// How long before the points the rider leans, seconds, and how far past balance.
const LEANS: (f64, f64) = (0.5, 0.6);

/// Two places with a door between them, and a tunnel ground with lanes.
const MINES: [(u64, &[Id]); 3] = [
    (8, &[(2, 2, 1), (2, 1, 2)]),
    (106, &[(0, 0, 1), (0, 1, 2)]),
    (5, &[(0, 3, 3)]),
];

/// Fewer ways looked at than the game does, by the same rules and with as many switches: most of
/// the time goes into the digging. (With the game's own settings: `notes/rounds/mine-4.md`.)
fn quick() -> Settings {
    Settings {
        tries: 4000,
        keep: 8,
        rounds: 2,
        ..Settings::default()
    }
}

fn usual(depth: f64) -> f64 {
    let m = SpeedModel::default();
    let g = grade_at(depth).to_radians();
    ((m.gravity * g.sin() - m.c_rr * m.gravity * g.cos()) / m.c_drag).sqrt()
}

struct Ridden {
    metres: f64,
    speed: (f64, f64),
    /// Whether it ended at what closes a lane, a buffer stop or a cart full of TNT: that is what
    /// they are for.
    stopped: bool,
    /// Whether it ended going another way than it leaned, and how far the track had run straight
    /// before that switch.
    astray: Option<f64>,
}

/// Rides these ways out of the switches it comes to, then straight on to the last door. An error
/// says where the cart came off.
fn ride(
    net: &Net,
    from: Rail,
    v: f64,
    plan: &[Route],
    roll_mode: RollMode,
    shun_stops: bool,
) -> Result<Ridden, String> {
    let params = SimParams {
        roll_mode,
        ..SimParams::default()
    };
    let bot = BotParams {
        shun_stops,
        ..BotParams::default()
    };
    let mut track = Track::new();
    let mut ways = Ways::new(net, from, 0.0, 0.0, v, 0.0).unwrap();
    let mut st = CartState::at_speed(0.5, v);
    let mut report = Default::default();
    let mut plan = plan.iter();
    let mut want = plan.next().copied().unwrap_or(Route::Straight);
    let mut out = Ridden {
        metres: 0.0,
        speed: (f64::INFINITY, 0.0),
        stopped: false,
        astray: None,
    };
    loop {
        ways.maintain(net, &mut track, st.s);
        let next = track.next_switch().copied();
        if next.is_none() && track.s_end().unwrap() - st.s < 1.0 {
            out.metres = st.s;
            return Ok(out);
        }
        let (mut input, does) = drive(&track, &st, &report, &params, &bot);
        // (Where the bot leans away from a closed lane it has its way, not the plan.)
        let own = matches!(does, BotAction::Choose(_));
        if let Some(sw) = next {
            let to = sw.frog_s - st.s;
            if to < LEANS.0 * st.v && !own {
                input.lean = (input.lean - want.sign() * LEANS.1).clamp(-1.0, 1.0);
            }
            if to <= 3.0 * st.v * DT {
                let lean = choice_signal(&st, &report, &params, input.lean);
                let (rail, at) = ways.place(&track, sw.frog_s).unwrap();
                let got = ways.choose(&mut track, sw.id, lean, DEADZONE).unwrap();
                if got.route != want && !own {
                    out.metres = st.s;
                    let host = net.line(rail).unwrap();
                    out.astray = Some(host.straight_before(at));
                    return Ok(out);
                }
                want = plan.next().copied().unwrap_or(Route::Straight);
            }
        }
        ways.drop_before(&mut track, st.s - 150.0);
        report = step(&mut st, &input, &params, &track, DT);
        if st.mode == Mode::Derailed {
            // (The cart full of TNT stands in place of some of the stops, round `tnt-cart`.)
            if matches!(
                st.derail_cause,
                Some(DerailCause::HitBufferStop | DerailCause::HitTntCart)
            ) {
                out.metres = st.s;
                out.stopped = true;
                return Ok(out);
            }
            let on = ways.place(&track, st.s);
            return Err(format!("{:?} at {:.0} m, on {on:?}", st.derail_cause, st.s));
        }
        assert!(
            !report.off_track,
            "no track under the cart at {:.0} m",
            st.s
        );
        out.speed = (out.speed.0.min(st.v), out.speed.1.max(st.v));
    }
}

/// Whoever leans to a way gets it (but where a switch stands within half a second of a bend) and
/// stays on the rails, all the way to the last door, on every
/// line and out of every switch, in both modes of the game; and only a closed lane stops a cart.
#[test]
fn the_cart_rides_every_way() {
    std::thread::scope(|scope| {
        for (seed, ids) in MINES {
            scope.spawn(move || {
                let places = Places::new(seed);
                let dug: Vec<_> = (ids.iter()).map(|&id| places.dig(id, &quick())).collect();
                let net = Net::of(&dug).expect("a net");
                let starts = net.starts();
                let plans = plans(&net, &starts);
                let bare = starts.iter().map(|&s| (s, Vec::new()));
                let all: Vec<(Rail, Vec<Route>)> = bare.chain(plans.into_values()).collect();
                for mode in [RollMode::Kinematic, RollMode::Physical] {
                    let (mut metres, mut stopped, mut off) = (0.0, 0, Vec::new());
                    let mut astray: Vec<f64> = Vec::new();
                    let mut speed = (f64::INFINITY, 0.0_f64);
                    for (from, plan) in &all {
                        let host = dug.iter().find(|d| d.id == from.0).unwrap();
                        let v = usual(-host.lines[from.1].start.pos.y);
                        match ride(&net, *from, v, plan, mode, false) {
                            Ok(r) => {
                                metres += r.metres;
                                stopped += usize::from(r.stopped);
                                astray.extend(r.astray);
                                speed = (speed.0.min(r.speed.0), speed.1.max(r.speed.1));
                            }
                            Err(e) => off.push(format!("{from:?} {plan:?}: {e}")),
                        }
                    }
                    println!(
                        "mine {seed}, {mode:?}: {} rides, {:.1} km, {stopped} ended at a closed \
                         lane, {:.1} to {:.1} m/s; went another way than leaned after so many \
                         metres of straight: {astray:.1?}; off: {off:#?}",
                        all.len(),
                        metres / 1000.0,
                        speed.0,
                        speed.1
                    );
                    // The same rides with a driver that leans away from closed lanes (`--bot`), without
                    // the plan's last lean, which may be into one.
                    let shunning: Vec<_> = all
                        .iter()
                        .map(|(from, plan)| {
                            let host = dug.iter().find(|d| d.id == from.0).unwrap();
                            let v = usual(-host.lines[from.1].start.pos.y);
                            let plan = &plan[..plan.len().saturating_sub(1)];
                            let stopped = |shun| {
                                ride(&net, *from, v, plan, mode, shun).is_ok_and(|r| r.stopped)
                            };
                            [stopped(false), stopped(true)]
                        })
                        .collect();
                    let count = |k: usize| shunning.iter().filter(|s| s[k]).count();
                    println!(
                        "mine {seed}, {mode:?}: into a closed lane unleaned {}, with the driver \
                         that shuns them {}",
                        count(0),
                        count(1)
                    );
                    assert_eq!(count(1), 0);
                    let closed = net.lines().any(|(_, h)| !h.stops.is_empty());
                    assert!(off.is_empty() && (closed || stopped == 0));
                    // (Right behind a bend the lean it asked for still counts as a choice:
                    // `notes/rounds/mine-4.md`, a question for the grill.)
                    assert!(astray.iter().all(|s| *s < 0.5 * speed.1), "{astray:?}");
                }
            });
        }
    });
}
