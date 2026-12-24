//! What the game draws along a track, gathered without a window: every mesh of every chunk of
//! track ([`super::track::chunk_meshes`], the function the game itself spawns from), the timbers
//! among them as boxes, and the rock. For the pictures (`pictures.rs`) and the fault hunt
//! (`faults.rs`). Nothing here is in the game.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use glam::DVec3;
use minecart_gen::camera::{par_rows, Paint, Scene};
use minecart_gen::density::{BedJoints, DensityField, DensityParams};
use minecart_gen::halls::Opens;
use minecart_gen::mesh::{ChunkCoord, ChunkMesh, CHUNK_CELLS};
use minecart_gen::space::SpaceLayout;
use minecart_gen::timber::Beam;
use minecart_gen::track::{PlanParams, Planner, Segment, SegmentId, Track};
use minecart_gen::yard;

use super::track::{chunk_meshes, chunks_of, Chunk, Siblings};
use super::world::WorldOffset;

/// A lap of the yard, or a mine, planned and with its rock.
pub struct World {
    pub name: String,
    seed: u64,
    /// Every chunk of rock some track asks for.
    all_rock: BTreeSet<ChunkCoord>,
    pub track: Track,
    pub space: SpaceLayout,
    pub field: DensityField,
    pub density: DensityParams,
    /// Where what is looked at begins and ends, arc length.
    pub from: f64,
    pub end: f64,
}

impl World {
    /// `name` is a lap of the yard (a process has one lap) or `mine:<seed>`; `end` is how far a
    /// mine is planned (a lap is looked at whole, once).
    pub fn of(name: &str, end: f64) -> World {
        let mine = name.strip_prefix("mine:");
        let seed = mine.map_or(1, |seed| seed.parse::<u64>().expect("a seed"));
        assert!(mine.is_some() || yard::use_lap(name), "no lap {name}");
        let (params, from, end) = if mine.is_some() {
            (PlanParams::default(), 0.0, end)
        } else {
            (
                PlanParams::lap(),
                yard::LAP_START - 30.0,
                yard::LAP_START + yard::lap().len,
            )
        };
        let mut planner = Planner::new(seed, params);
        let mut track = Track::new();
        planner.plan_to(&mut track, end + 160.0);
        let space = *planner.space();
        let density = DensityParams::default();
        let field = DensityField::with_space(seed, density, space.params);
        let mut w = World {
            name: name.to_string(),
            seed,
            all_rock: BTreeSet::new(),
            track,
            space,
            field,
            density,
            from,
            end,
        };
        w.focus(from, end);
        w
    }

    /// The rock as the game has it while the cart is between `a` and `b`: carved by the track
    /// planned by then ([`PLANNED_AHEAD`]) and not yet forgotten ([`FORGET_BEHIND`]), in plan
    /// order. A stretch planned later or forgotten sooner never shares the game's rock with
    /// this one: an open cut 700 m on may lie right under this tunnel and take its rock away,
    /// long after the track here is gone.
    pub fn focus(&mut self, a: f64, b: f64) {
        let (lo, hi) = (a - FORGET_BEHIND, b + PLANNED_AHEAD);
        let mut field = DensityField::with_space(self.seed, self.density, self.space.params);
        let held = |seg: &&Segment| seg.s_end() >= lo && seg.s_start() <= hi;
        for seg in self.track.segments().filter(held) {
            field.add_segment(seg);
        }
        self.all_rock = (self.track.segments().filter(held))
            .flat_map(|seg| field.chunks_of_segment(seg.id))
            .map(|(c, _, _)| c)
            .collect();
        self.field = field;
    }

    pub fn opens(&self) -> Opens<'_> {
        Opens::new(&self.space, Some(&self.field.carve.halls))
    }

    /// Where a place is, in words: the lap's station or mark there, and the piece.
    pub fn place(&self, seg: &Segment, s: f64) -> String {
        let mut out = format!("{} {s:.0} m, {:?}", self.name, seg.piece);
        if let Some(b) = seg.branch {
            out += &format!(", way {:?}", b.route);
        }
        if self.space.params.yard {
            if let Some((st, a, _)) = yard::station_at(s) {
                out += &format!(", station {} ({}) +{:.0}", st.no, st.name, s - a);
            }
            let at = s - yard::LAP_START;
            if let Some(m) = (yard::lap().marks.iter()).find(|m| at >= m.s0 && at <= m.s1) {
                out += &format!(", mark {} ({}) +{:.0}", m.no, m.words, at - m.s0);
            }
        }
        out
    }

    /// The chunks of rock a rider between `a` and `b` can see: every chunk some track asks for
    /// (the game builds them all as the track is planned) within [`ROCK_NEAR`] of the tracks
    /// there. By place, not by arc length: a track that crosses another stretch's cavern has
    /// that stretch's rock round it.
    pub fn rock_between(&self, a: f64, b: f64) -> BTreeSet<ChunkCoord> {
        let size = CHUNK_CELLS as f64 * self.density.cell_size;
        let mut near: std::collections::HashSet<[i64; 3]> = Default::default();
        let reach = (ROCK_NEAR / size).ceil() as i64;
        for seg in self.track.drawn_segments() {
            let (lo, hi) = (seg.s_start().max(a), seg.s_end().min(b));
            let mut s = lo;
            while s <= hi {
                let g = self.field.to_grid(seg.eval(s).pos) / size;
                let at = [g.x, g.y, g.z].map(|v| v.floor() as i64);
                for d in 0..(2 * reach + 1).pow(3) {
                    let n = 2 * reach + 1;
                    near.insert([
                        at[0] + d % n - reach,
                        at[1] + d / n % n - reach,
                        at[2] + d / (n * n) - reach,
                    ]);
                }
                s += size * 0.5;
            }
        }
        (self.all_rock.iter().copied())
            .filter(|c| near.contains(&[c.0 as i64, c.1 as i64, c.2 as i64]))
            .collect()
    }

    pub fn rock(&self, c: ChunkCoord) -> ChunkMesh {
        minecart_gen::mesh::mesh_chunk_styled(
            &self.field.chunk_field(c),
            c,
            self.density.cell_size,
            self.density.mesh_style,
        )
    }

    /// The chunks of track between `a` and `b`, of every segment that is drawn.
    pub fn chunks_between(&self, a: f64, b: f64) -> Vec<(&Segment, Chunk)> {
        let mut out = Vec::new();
        for seg in self.track.drawn_segments() {
            for chunk in chunks_of(seg) {
                let (lo, hi) = (seg.samples[chunk.first].s, seg.samples[chunk.last].s);
                if hi >= a && lo <= b {
                    out.push((seg, chunk));
                }
            }
        }
        out
    }

    /// Everything the game draws on one chunk of track.
    pub fn drawn(&self, seg: &Segment, chunk: Chunk) -> Vec<Part> {
        let samples = &seg.samples[chunk.first..=chunk.last];
        let (lo, hi) = (samples[0].s, samples[samples.len() - 1].s);
        let sibs = Siblings::around(&self.track, seg, lo, hi);
        let opens = self.opens();
        let offset = WorldOffset(DVec3::ZERO);
        let (meshes, beams) = super::timber::drawn::listed(|| {
            chunk_meshes(
                seg,
                samples,
                sibs.as_ref(),
                Some(&self.field),
                &opens,
                &Default::default(),
                &self.density,
                BedJoints::of(&self.track, seg),
                &offset,
            )
        });
        let lamp = super::lighting::LAMP_COLOR.to_linear();
        let white = [1.0f32; 3];
        let mut parts: Vec<Part> = [
            ("rails", Some(&meshes.rails), white),
            ("ties", Some(&meshes.ties), white),
            (
                "lamps",
                Some(&meshes.lamps),
                [lamp.red, lamp.green, lamp.blue],
            ),
            ("lamp posts", Some(&meshes.lamp_posts), white),
            ("lanterns", meshes.lanterns.as_ref(), [1.0, 0.01, 0.003]),
            ("dressing", Some(&meshes.dressing), white),
            ("ballast", Some(&meshes.ballast), white),
            ("bed timber", Some(&meshes.bed_timber), white),
            ("frames", Some(&meshes.frames), white),
        ]
        .into_iter()
        .map(|(name, mesh, tint)| Part {
            name,
            seg: seg.id,
            s: (lo, hi),
            paint: mesh.map_or_else(Vec::new, |m| paint(m, tint)),
            beams: Vec::new(),
        })
        .collect();
        for (part, beam) in beams {
            if let Some(p) = parts.iter_mut().find(|p| p.name == part) {
                p.beams.push(beam);
            }
        }
        parts
    }
}

/// One mesh of a chunk of track: its triangles, and the timbers it was built of.
pub struct Part {
    pub name: &'static str,
    pub seg: SegmentId,
    pub s: (f64, f64),
    pub paint: Vec<Paint>,
    pub beams: Vec<Beam>,
}

/// A mesh's triangles in the colours the game gives them (`tint` is its material's colour).
fn paint(mesh: &Mesh, tint: [f32; 3]) -> Vec<Paint> {
    let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return Vec::new();
    };
    let colours = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
        Some(VertexAttributeValues::Float32x4(c)) => Some(c),
        _ => None,
    };
    let at = |i: usize| DVec3::new(pos[i][0] as f64, pos[i][1] as f64, pos[i][2] as f64);
    let corners: Vec<usize> = match mesh.indices() {
        Some(ix) => ix.iter().collect(),
        None => (0..pos.len()).collect(),
    };
    let mut out = Vec::with_capacity(corners.len() / 3);
    for t in corners.as_chunks::<3>().0 {
        let tri = [at(t[0]), at(t[1]), at(t[2])];
        // (The sliver an empty mesh holds.)
        if (tri[1] - tri[0]).cross(tri[2] - tri[0]).length() < 1e-3 {
            continue;
        }
        let c = colours.map_or([0.3; 3], |c| [c[t[0]][0], c[t[0]][1], c[t[0]][2]]);
        let srgb = Color::linear_rgb(c[0] * tint[0], c[1] * tint[1], c[2] * tint[2]).to_srgba();
        out.push(Paint {
            tri,
            colour: [srgb.red, srgb.green, srgb.blue].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8),
        });
    }
    out
}

/// A mesh that is kept, and the turn it was last asked for in.
type Kept<T> = (Arc<T>, u32);

/// The game forgets the carve of track this far behind the cart (`terrain.rs`), and has the
/// track planned about this far ahead of it (the planner's `horizon_min`).
const FORGET_BEHIND: f64 = 1000.0;
const PLANNED_AHEAD: f64 = 250.0;

/// How far from the tracks rock is put into a picture, metres: about as far as the fog lets a
/// rider see.
const ROCK_NEAR: f64 = 130.0;

/// The meshes already built, kept while a ride passes: rock by chunk, track by segment and
/// chunk. [`Self::scene`] builds what is missing on every core.
#[derive(Default)]
pub struct Built {
    rock: HashMap<ChunkCoord, Kept<ChunkMesh>>,
    track: HashMap<(SegmentId, usize), Kept<Vec<Part>>>,
    turn: u32,
    /// Leave the rock's mesh out (most of the work): for a check that asks the rock's field.
    pub no_rock: bool,
}

impl Built {
    /// The rock and everything drawn on the tracks between `a` and `b`, as a scene to shoot
    /// and as its parts. What was not asked for in the last two turns is dropped.
    pub fn scene(&mut self, w: &World, a: f64, b: f64) -> Seen {
        self.turn += 1;
        let turn = self.turn;
        let rock: Vec<ChunkCoord> = if self.no_rock {
            Vec::new()
        } else {
            w.rock_between(a, b).into_iter().collect()
        };
        let missing: Vec<ChunkCoord> = (rock.iter().copied())
            .filter(|c| !self.rock.contains_key(c))
            .collect();
        let made = par_rows(missing.len(), |i| w.rock(missing[i]));
        for (c, m) in missing.into_iter().zip(made) {
            self.rock.insert(c, (Arc::new(m), turn));
        }
        let chunks = w.chunks_between(a, b);
        let missing: Vec<(&Segment, Chunk)> = (chunks.iter().copied())
            .filter(|(seg, c)| !self.track.contains_key(&(seg.id, c.index)))
            .collect();
        let made = par_rows(missing.len(), |i| {
            let (seg, chunk) = missing[i];
            w.drawn(seg, chunk)
        });
        for ((seg, c), parts) in missing.into_iter().zip(made) {
            self.track
                .insert((seg.id, c.index), (Arc::new(parts), turn));
        }
        let mut seen = Seen {
            scene: Scene::new(),
            parts: Vec::new(),
            rock: Vec::new(),
        };
        for c in &rock {
            let e = self.rock.get_mut(c).unwrap();
            e.1 = turn;
            if !e.0.is_empty() {
                seen.scene.add_mesh(&e.0, |p| w.field.to_world(p));
                seen.rock.push(e.0.clone());
            }
        }
        for (seg, c) in &chunks {
            let e = self.track.get_mut(&(seg.id, c.index)).unwrap();
            e.1 = turn;
            for part in e.0.iter() {
                seen.scene.add_paint(&part.paint);
            }
            seen.parts.push(e.0.clone());
        }
        self.rock.retain(|_, e| e.1 + 2 > turn);
        self.track.retain(|_, e| e.1 + 2 > turn);
        seen
    }
}

/// A stretch as the game shows it: to shoot, and to measure.
pub struct Seen {
    pub scene: Scene,
    /// Every chunk of track in it, each with its meshes.
    pub parts: Vec<Arc<Vec<Part>>>,
    pub rock: Vec<Arc<ChunkMesh>>,
}
