//! Rolling backward and the runaway cart (SPEC §7.6, R7). A cart that drops below `v_stall`
//! (stopped, crawling or rolling backward) for `T_back` seconds (0 by the user's R7 decision:
//! the moment it stops, "no stopping in this railway") has a **runaway cart** spawned
//! `spawn_behind` metres behind it on the path it came from; the runaway is a scripted
//! along-track mover at `v_runaway` with no physics of its own. Contact derails the player
//! (`Rammed`), and the app turns the runaway into an Avian body at that moment. The timer is
//! armed once the cart has first exceeded `v_stall`, so the standing start does not count.
//! Bevy-free, so the headless tests can run it alongside the sim.

use minecart_gen::track::{HazardKind, RailsAt, Track};

use crate::{derail_now, CartState, DerailCause, Mode};

/// The runaway's constants (SPEC §16).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RunawayParams {
    /// `v_stall`: below this speed (either way) the cart counts as stalled, m/s.
    pub v_stall: f64,
    /// `T_back`: seconds of stall before the runaway appears. 0 (the default since R7's
    /// play-test): the first tick at or below `v_stall` spawns it.
    pub t_back: f64,
    /// `runaway_spawn`: how far behind the player it appears, metres.
    pub spawn_behind: f64,
    /// `v_runaway`: its speed along the track, m/s.
    pub v_runaway: f64,
    /// Length of a cart along the track (the runaway's nose meets the player's tail).
    pub cart_len: f64,
    /// A runaway this far behind a player who got going again is gone for good.
    pub give_up_behind: f64,
}

impl Default for RunawayParams {
    fn default() -> Self {
        Self {
            v_stall: 0.5,
            t_back: 0.0,
            spawn_behind: 40.0,
            v_runaway: 12.0,
            cart_len: minecart_gen::track::CART_LENGTH,
            give_up_behind: 160.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RunawayPhase {
    /// No runaway on the track.
    Idle,
    /// Coming up the track behind the player at `v_runaway`.
    Chasing { s: f64 },
}

/// What happened this step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RunawayEvent {
    None,
    /// A runaway appeared at this arc length.
    Spawned {
        s: f64,
    },
    /// It hit the player, who is now derailed (`Rammed`); the runaway at `s` becomes a body.
    Hit {
        s: f64,
    },
    /// The player derailed otherwise (or flew over it) while it was chasing: it is released
    /// into the physics at `s`, still rolling.
    Released {
        s: f64,
    },
    /// It fell too far behind, ran out of track or reached a hazard it cannot cross: gone.
    Gone {
        s: f64,
    },
}

/// The stall timer and the runaway mover.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Runaway {
    /// The stall timer only counts once the cart has moved faster than `v_stall`.
    pub armed: bool,
    /// Seconds the cart has been below `v_stall`.
    pub stalled_for: f64,
    pub phase: RunawayPhase,
}

impl Default for Runaway {
    fn default() -> Self {
        Self {
            armed: false,
            stalled_for: 0.0,
            phase: RunawayPhase::Idle,
        }
    }
}

impl Runaway {
    /// The runaway's arc length while it is chasing.
    pub fn s(&self) -> Option<f64> {
        match self.phase {
            RunawayPhase::Chasing { s } => Some(s),
            RunawayPhase::Idle => None,
        }
    }

    /// Advance by `dt` after the player's own step. Derails the player on contact.
    pub fn step(
        &mut self,
        player: &mut CartState,
        track: &Track,
        params: &RunawayParams,
        dt: f64,
    ) -> RunawayEvent {
        // The chase, first: a derailed player releases the runaway into the wreck.
        if let RunawayPhase::Chasing { s } = self.phase {
            let s = s + params.v_runaway * dt;
            if player.mode == Mode::Derailed {
                self.phase = RunawayPhase::Idle;
                return RunawayEvent::Released { s };
            }
            if track.eval(s).is_none() {
                self.phase = RunawayPhase::Idle;
                return RunawayEvent::Gone { s };
            }
            if player.s - s > params.give_up_behind {
                self.phase = RunawayPhase::Idle;
                return RunawayEvent::Gone { s };
            }
            // A scripted mover takes no hazards: a gap, a beam or a block ends it.
            let blocked = track.rails_at(s) != Some(RailsAt::BOTH)
                || track.segment_at(s).is_some_and(|seg| {
                    seg.hazards.iter().any(|h| {
                        matches!(
                            h.kind,
                            HazardKind::SideObstacle { .. } | HazardKind::Block { .. }
                        ) && h.touches(s)
                    })
                });
            if blocked {
                self.phase = RunawayPhase::Idle;
                return RunawayEvent::Gone { s };
            }
            if s + params.cart_len >= player.s {
                self.phase = RunawayPhase::Idle;
                return match player.mode {
                    Mode::OnRail => {
                        derail_now(player, DerailCause::Rammed);
                        RunawayEvent::Hit { s }
                    }
                    // Flew over it: the runaway carries on, out of the game.
                    _ => RunawayEvent::Released { s },
                };
            }
            self.phase = RunawayPhase::Chasing { s };
            return RunawayEvent::None;
        }
        // The stall timer.
        if player.mode == Mode::Derailed {
            return RunawayEvent::None;
        }
        // Signed: rolling backward counts as stalled however fast (SPEC §7.6).
        if player.v > params.v_stall || player.mode == Mode::Airborne {
            self.armed = true;
            self.stalled_for = 0.0;
            return RunawayEvent::None;
        }
        if !self.armed {
            return RunawayEvent::None;
        }
        self.stalled_for += dt;
        if self.stalled_for < params.t_back {
            return RunawayEvent::None;
        }
        self.stalled_for = 0.0;
        let s_min = track.s_start().unwrap_or(player.s);
        let s = (player.s - params.spawn_behind).max(s_min);
        if s + params.cart_len >= player.s {
            // No track to come from (the very start of a run): nothing happens.
            return RunawayEvent::None;
        }
        self.phase = RunawayPhase::Chasing { s };
        RunawayEvent::Spawned { s }
    }
}
