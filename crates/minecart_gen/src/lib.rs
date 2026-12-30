//! Generation side of Minecart: track pieces, the turtle integrator, the track graph and (from
//! R3 on) the planner, hazards, biomes, density field and mesher.
//!
//! This crate is **Bevy-free** and uses **f64** throughout (SPEC §6.4, §14, R1), so it can be
//! unit-tested headlessly and the floating origin (R9) only has to touch the Bevy crate.

pub mod around;
pub mod bite;
pub mod camera;
pub mod chain;
pub mod choose;
pub mod density;
pub mod fallen;
pub mod first_line;
pub mod ground;
pub mod grown;
pub mod halls;
pub mod hands;
pub mod hollows;
pub mod hops;
pub mod lattice;
pub mod link;
mod maths;
pub mod mesh;
pub mod mine;
pub mod network;
pub mod noise;
pub mod replay;
pub mod rng;
pub mod roam;
pub mod rocks;
pub mod space;
pub mod supports;
pub mod timber;
pub mod tnt;
pub mod track;
pub mod twists;
pub mod world;
pub mod yard;

#[cfg(test)]
mod terrain_tests;

/// Sample spacing along the track, in metres (SPEC §5.1).
pub const SAMPLE_SPACING: f64 = 0.25;
