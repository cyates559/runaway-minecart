//! How many of the processor's cores the mine ahead is dug on: all but two, or a number of one's
//! own, or truly all (user, 2026-12-26: digging on all of them took a third to two thirds of the
//! slowest pictures and no place was there sooner).
//!
//! The number stands in the settings file (`cores = 6`, or `cores = all`) and is set for one run
//! by `--cores <n|all>`. The threads that dig stand back behind everything else on the PC, the
//! game's own among them ([`stand_back`]).
//!
//! The ride without an end is dug so ([`super::endless`]). `--dig-beside <mine>` digs places of a
//! mine one after the other beside any other ride and throws them away, to see what that does to
//! the pictures.

use bevy::prelude::*;
use minecart_gen::hands::Crew;
use minecart_gen::mine::ahead::{Digger, Done, Job, Task, Want};
use minecart_gen::mine::rock::Digging;
use minecart_gen::mine::{Id, Settings};

const KEY: &str = "cores";

pub struct DiggingPlugin;

impl Plugin for DiggingPlugin {
    fn build(&self, app: &mut App) {
        let cli = app.world().resource::<crate::CliOptions>();
        let hands = hands(cli);
        if let Some(seed) = cli.dig_beside {
            info!("digging beside the ride on {hands} threads");
            dig_beside(seed, hands);
        }
    }
}

/// How many threads dig: all but [`FREE`], or what the player says.
pub fn hands(cli: &crate::CliOptions) -> usize {
    let have = std::thread::available_parallelism().map_or(4, |n| n.get());
    let saved = crate::settings::get(KEY);
    most(cli.cores.as_deref().or(saved.as_deref()), have)
}

/// Threads that are left to the game and whatever else runs.
const FREE: usize = 2;

/// `all`, a number, or else (nothing said, or what is neither) all but [`FREE`].
fn most(said: Option<&str>, have: usize) -> usize {
    let said = said.map(str::trim);
    let own = said.and_then(|v| v.parse::<usize>().ok());
    let n = match said {
        Some("all") => have,
        _ => own.unwrap_or(have.saturating_sub(FREE)),
    };
    n.clamp(1, have)
}

/// What a digging thread does first: it takes only what nobody else on the PC wants just then.
pub fn stand_back() {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetCurrentThread() -> isize;
            fn SetThreadPriority(thread: isize, priority: i32) -> i32;
        }
        const LOWEST: i32 = -2;
        // SAFETY: a thread sets its own priority; the handle needs no closing.
        unsafe { SetThreadPriority(GetCurrentThread(), LOWEST) };
    }
    #[cfg(target_os = "macos")]
    {
        extern "C" {
            fn pthread_set_qos_class_self_np(class: u32, relative: i32) -> i32;
        }
        const UTILITY: u32 = 0x11;
        // SAFETY: a thread sets its own class.
        unsafe { pthread_set_qos_class_self_np(UTILITY, 0) };
    }
    #[cfg(target_os = "linux")]
    {
        extern "C" {
            fn setpriority(which: i32, who: u32, nice: i32) -> i32;
        }
        // SAFETY: plain numbers. (On Linux 0 is the thread itself, not the program.)
        unsafe { setpriority(0, 0, 10) };
    }
}

/// Digs places on and on, with all that is needed to show them.
fn dig_beside(seed: u64, hands: usize) {
    let dig = move || {
        let (set, digging) = (Settings::default(), Digging::default());
        let digger = Digger::new(seed, set, digging, Crew::new(hands, stand_back));
        digger.also(std::sync::Arc::new(|dug, rock| {
            std::hint::black_box(super::endless::Piece::of(dug, rock));
            None
        }));
        // Three asked for at any time, as on a ride.
        let id = |k: i64| -> Id { (k % 5, k / 5 % 5, 1 + k / 25 % 12) };
        let mut asked: Vec<(i64, Task)> = Vec::new();
        for k in 0..i64::MAX {
            asked.push((k, Task::Lines(id(k))));
            while asked.len() == 3 {
                let wants = asked.iter().map(|(k, _)| Want {
                    id: id(*k),
                    off: 100.0 * *k as f64,
                });
                let wants: Vec<Want> = wants.collect();
                digger.ask(asked.iter().map(|a| a.1.clone()), &wants);
                digger.wait();
                for done in digger.take() {
                    let place = match done {
                        Done::Lines(dug) => {
                            let own = asked.iter_mut().find(|a| id(a.0) == dug.id);
                            own.expect("it was asked for").1 = Task::Rock(dug);
                            continue;
                        }
                        Done::Rock(id, _) => id,
                        Done::Broken(Job::Lines(id) | Job::Rock(id)) => id,
                    };
                    asked.retain(|a| id(a.0) != place);
                }
            }
        }
    };
    let thread = std::thread::Builder::new().name("dig beside".into());
    thread.spawn(dig).expect("a thread");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_cores_but_two_unless_something_else_is_said() {
        assert_eq!(most(None, 12), 10);
        assert_eq!(most(Some("many"), 12), 10);
        assert_eq!(most(None, 2), 1);
        assert_eq!(most(Some("all"), 12), 12);
        assert_eq!(most(Some(" 5 "), 12), 5);
        // More than there are, or none, is not to be had.
        assert_eq!(most(Some("40"), 12), 12);
        assert_eq!(most(Some("0"), 12), 1);
    }
}
