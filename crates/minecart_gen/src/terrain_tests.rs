//! Chunk-level tests of the density field and mesher against planned tracks (SPEC §14 "chunk
//! hashes", R8 checklist).

use glam::DVec3;

use crate::density::{
    leaf_ends, level_basis, DensityField, DensityParams, ENVELOPE_ABOVE, ENVELOPE_BELOW,
    ENVELOPE_HALF_WIDTH,
};
use crate::mesh::{mesh_chunk, mesh_chunk_styled, BlockClass, ChunkCoord, Field, MeshStyle};
use crate::track::{PlanParams, Planner, Track};

fn seed_track(seed: u64, dist: f64) -> Track {
    let mut track = Track::new();
    Planner::new(seed, PlanParams::default()).plan_to(&mut track, dist);
    track
}

/// The same chunk hashes the same whether it is meshed first or last, from a field built from
/// a track planned to 500 m or to 900 m (discarding never un-carves and the carve list is a
/// set), and in a field built after the switches were resolved the other way.
#[test]
fn chunk_hashes_do_not_depend_on_build_order_or_plan_length() {
    let params = DensityParams::default();
    let short = seed_track(1, 500.0);
    let long = seed_track(1, 900.0);
    let f_short = DensityField::new(&short, 1, params);
    let f_long = DensityField::new(&long, 1, params);
    let chunks = f_short.chunks(&leaf_ends(&short));
    assert!(chunks.len() > 20, "{} chunks", chunks.len());
    // The first dozen chunks (near the start) are settled in both plans.
    let mut hashes = Vec::new();
    let mut non_empty = 0;
    for &c in chunks.iter().take(12) {
        let a = mesh_chunk(&f_short.chunk_field(c), c, params.cell_size);
        let b = mesh_chunk(&f_long.chunk_field(c), c, params.cell_size);
        non_empty += usize::from(!a.is_empty());
        assert_eq!(
            a.hash, b.hash,
            "chunk {c:?} differs between the 500 m and 900 m plans"
        );
        hashes.push(a.hash);
    }
    assert!(
        non_empty >= 6,
        "{non_empty} of the first 12 chunks have a surface"
    );
    for (k, &c) in chunks.iter().take(12).enumerate().rev() {
        let again = mesh_chunk(&f_long.chunk_field(c), c, params.cell_size);
        assert_eq!(again.hash, hashes[k]);
    }
}

/// `Planner::extend_to` at run start produces the same segments the horizon rule produces when
/// the cart gets there (generation is hashed by segment id), so pre-planning for the terrain
/// does not change the mine.
#[test]
fn pre_extending_the_plan_does_not_change_the_track() {
    let params = PlanParams::default();
    // Reference: the horizon rule, driven by a cart walking the default route.
    let mut track_a = Track::new();
    let mut planner_a = Planner::new(5, params);
    let mut s = params.start_s + 1.0;
    while s < 1200.0 {
        planner_a.maintain(&mut track_a, s);
        if let Some(sw) = track_a.next_switch().copied() {
            if s >= sw.frog_s {
                let lean = planner_a.safe_lean(&track_a, &sw);
                planner_a.resolve(&mut track_a, sw.id, lean);
            }
        }
        s += 5.0;
    }
    // Pre-extended to 1500 m at the start, then the same walk.
    let mut track_b = Track::new();
    let mut planner_b = Planner::new(5, params);
    planner_b.extend_to(&mut track_b, 1500.0);
    let mut s = params.start_s + 1.0;
    while s < 1200.0 {
        planner_b.maintain(&mut track_b, s);
        if let Some(sw) = track_b.next_switch().copied() {
            if s >= sw.frog_s {
                let lean = planner_b.safe_lean(&track_b, &sw);
                planner_b.resolve(&mut track_b, sw.id, lean);
            }
        }
        s += 5.0;
    }
    let hashes = |t: &Track| -> Vec<(u64, u64)> {
        let mut v: Vec<(u64, u64)> = t
            .segments()
            .filter(|seg| seg.s_end() <= 1150.0 && !seg.stub)
            .map(|seg| (seg.id.0, seg.geometry_hash()))
            .collect();
        v.sort();
        v
    };
    let (ha, hb) = (hashes(&track_a), hashes(&track_b));
    assert!(ha.len() > 8, "{} segments", ha.len());
    assert_eq!(ha, hb);
}

/// No triangle of any chunk lies inside the clearance envelope of any segment (the R8 checklist's
/// "no rock ever intersects the rails or the cart"), and the first metres of every seed mesh to
/// something.
#[test]
fn no_rock_inside_the_clearance_envelope() {
    let params = DensityParams::default();
    for seed in [1u64, 7, 18] {
        let track = seed_track(seed, 600.0);
        let field = DensityField::new(&track, seed, params);
        let chunks = field.chunks(&leaf_ends(&track));
        let mut tris = 0;
        for &c in chunks.iter().take(30) {
            let m = mesh_chunk(&field.chunk_field(c), c, params.cell_size);
            tris += m.triangles();
            for p in &m.positions {
                let w =
                    field.to_world(DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64) + m.origin);
                let Some(l) = field.local_at(w) else { continue };
                let inside = l.z_pen < 1e-6
                    && l.x.abs() < ENVELOPE_HALF_WIDTH - 1e-3
                    && l.y > -ENVELOPE_BELOW + 1e-3
                    && l.y < ENVELOPE_ABOVE - 1e-3;
                assert!(
                    !inside,
                    "seed {seed}: vertex {w:?} inside the envelope at s = {:.1} ({:.2}, {:.2})",
                    l.s, l.x, l.y
                );
            }
        }
        assert!(tris > 5000, "seed {seed}: {tris} triangles");
    }
    // The envelope corners themselves are air (a direct check of the hard clamp).
    let track = seed_track(1, 300.0);
    let field = DensityField::new(
        &track,
        1,
        DensityParams {
            tunnel_radius: 1.6,
            floor: -0.35,
            ..params
        },
    );
    for seg in track.segments().take(3) {
        let f = seg.eval(seg.s_start() + 5.0);
        let (right, up) = level_basis(f.tangent);
        assert!(field.density(f.pos + right * 1.05 + up * 1.25) < 0.0);
    }
}

/// The ballast's clear zone (user, 2026-12-17: "gravel ~1.7m away from the track and not
/// dirt"): beside and under a bedded piece no rock vertex of the lattice mesh rises above
/// 0.3 m under the rails within 1.7 m of the centre line (the gravel's top is 0.24 m under),
/// over the first chunks of three seeds; and the dirt is there (the zone is not a hole).
#[test]
fn no_dirt_over_the_ballast() {
    let params = DensityParams::default();
    let space = crate::space::SpaceParams::default();
    for seed in [1u64, 7, 18] {
        let track = seed_track(seed, 600.0);
        let field = DensityField::new_with_space(&track, seed, params, space);
        let chunks = field.chunks(&leaf_ends(&track));
        let mut floor_vertices = 0;
        for &c in chunks.iter().take(40) {
            let m = mesh_chunk(&field.chunk_field(c), c, params.cell_size);
            for p in &m.positions {
                let w =
                    field.to_world(DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64) + m.origin);
                let Some(l) = field.local_at(w) else { continue };
                if !l.bed || l.z_pen > 1e-6 || l.x.abs() > 1.7 || l.y > 1.0 {
                    continue;
                }
                floor_vertices += 1;
                assert!(
                    l.y < -0.3,
                    "seed {seed}: rock at {:.2} m under the rails, {:.2} m out, s = {:.1}",
                    -l.y,
                    l.x,
                    l.s
                );
            }
        }
        assert!(
            floor_vertices > 100,
            "seed {seed}: {floor_vertices} floor vertices"
        );
    }
}

/// With `gravel_reach` set (off by default since the zone's floor is a plane), the rock beside a
/// bedded piece is shaded as gravel out to it (user, 2026-12-17: "making the dirt look just like
/// gravel in those areas"), fading to the dirt past it; a floor point well away keeps the dirt.
#[test]
fn the_floor_beside_the_bed_is_gravel() {
    let params = DensityParams {
        gravel_reach: 1.75,
        ..DensityParams::default()
    };
    let track = seed_track(18, 600.0);
    let field = DensityField::new(&track, 18, params);
    let seg = track
        .segments()
        .find(|sg| {
            !crate::density::segment_timbered(sg) && sg.hazards.is_empty() && sg.len() > 20.0
        })
        .expect("a bedded piece");
    let s = (seg.s_start() + seg.s_end()) * 0.5;
    let f = seg.eval(s);
    let (right, up) = level_basis(f.tangent);
    let dist = |c: [f32; 3], t: [f32; 3]| (0..3).map(|k| (c[k] - t[k]).abs()).sum::<f32>();
    let shade = |x: f64| {
        let p = f.pos + right * x + up * -0.8;
        field.shade_at(p, up, 0.0, field.local_at(p))
    };
    for x in [-1.6, -1.0, 1.2, 1.7] {
        let c = shade(x);
        assert!(
            dist(c, params.gravel) < dist(c, params.dirt),
            "{x} m out: {c:?} is not gravel"
        );
    }
    let c = shade(2.6);
    assert!(
        dist(c, params.dirt) < dist(c, params.gravel),
        "2.6 m out: {c:?}"
    );
}

/// A field whose block classifier knows nothing, so every point is sampled.
struct Flat<'a>(crate::density::ChunkField<'a>);

impl Field for Flat<'_> {
    fn density(&self, p: DVec3) -> f64 {
        self.0.density(p)
    }
    fn shade(&self, c: DVec3, n: DVec3) -> [f32; 3] {
        self.0.shade(c, n)
    }
    fn classify(&self, _c: DVec3, _h: f64) -> BlockClass {
        BlockClass::Mixed
    }
    fn shade_probed(&self, c: DVec3, n: DVec3, solid: &dyn Fn(DVec3) -> bool) -> [f32; 3] {
        self.0.shade_probed(c, n, solid)
    }
    fn exact_cut(&self, a: DVec3, b: DVec3) -> Option<f64> {
        self.0.exact_cut(a, b)
    }
}

/// SPEC R9 hierarchical sampling: the coarse-first sampler (deep rock and deep air blocks
/// classified, not sampled) produces bit-identical lattice chunks to sampling every point,
/// over the first 40 chunks of three seeds (a pit, a Trap pocket, a plugged stub included),
/// and skips most of the points.
#[test]
fn coarse_first_sampling_matches_sampling_every_point() {
    let params = DensityParams::default();
    let mut checked = 0;
    let mut sampled = 0usize;
    for seed in [1u64, 9, 18] {
        let mut track = Track::new();
        let mut planner = Planner::new(seed, params_for(seed));
        planner.plan_to(&mut track, 900.0);
        let mut field = DensityField::new(&track, seed, params);
        for seg in track.segments().filter(|s| s.stub && s.ends_dead()) {
            field.add_plug(seg);
        }
        let chunks = field.chunks(&leaf_ends(&track));
        for &c in chunks.iter().take(40) {
            let cf = field.chunk_field(c);
            let base = [
                c.0 as i64 * crate::mesh::CHUNK_CELLS as i64,
                c.1 as i64 * crate::mesh::CHUNK_CELLS as i64,
                c.2 as i64 * crate::mesh::CHUNK_CELLS as i64,
            ];
            let (coarse, n_coarse) = crate::mesh::sample_grid(&cf, base, params.cell_size, true);
            let (full, n_full) = crate::mesh::sample_grid(&cf, base, params.cell_size, false);
            sampled += n_coarse;
            assert_eq!(n_full, full.len());
            for (i, (a, b)) in coarse.iter().zip(full.iter()).enumerate() {
                assert_eq!(
                    a > &0.0,
                    b > &0.0,
                    "seed {seed} chunk {c:?} point {i}: coarse {a} vs full {b}"
                );
            }
            let a = mesh_chunk_styled(&cf, c, params.cell_size, MeshStyle::Lattice);
            let b = mesh_chunk_styled(&Flat(cf), c, params.cell_size, MeshStyle::Lattice);
            assert_eq!(a.hash, b.hash, "seed {seed} chunk {c:?}");
            assert_eq!(a.positions, b.positions);
            checked += 1;
        }
    }
    assert!(checked >= 100);
    let full = checked * 33 * 33 * 33;
    println!(
        "coarse-first sampled {sampled} of {full} points ({:.1} %)",
        100.0 * sampled as f64 / full as f64
    );
    assert!(sampled * 4 < full, "coarse-first saves less than 4×");
}

/// Bed or timber is decided per piece and carved with it (the floor drop, the bed's clear
/// zone): a branch cut to a stub keeps the way it was carried when it was planned, even when
/// the cut removed its steep or banked part, so its dressing still matches its carve.
#[test]
fn a_cut_stub_keeps_the_carry_it_was_carved_with() {
    use std::collections::HashMap;
    let mut cut = 0;
    for seed in 1..=24u64 {
        let mut track = Track::new();
        let mut planner = Planner::new(seed, PlanParams::default());
        let mut carried: HashMap<crate::track::SegmentId, bool> = HashMap::new();
        let mut s = PlanParams::default().start_s + 1.0;
        while s < 2_500.0 {
            planner.maintain(&mut track, s);
            for seg in track.segments() {
                carried
                    .entry(seg.id)
                    .or_insert_with(|| crate::density::segment_timbered(seg));
            }
            if let Some(sw) = track.next_switch().copied() {
                if s >= sw.frog_s {
                    let lean = planner.safe_lean(&track, &sw);
                    let res = planner.resolve(&mut track, sw.id, lean);
                    for id in &res.cut.truncated {
                        let seg = track.segment_by_id(*id).unwrap();
                        cut += 1;
                        assert_eq!(
                            crate::density::segment_timbered(seg),
                            carried[id],
                            "seed {seed}: the stub ending at {:.0} m changed its carry when cut",
                            seg.s_end()
                        );
                    }
                }
            }
            s += 5.0;
        }
    }
    assert!(cut > 20, "{cut} stubs cut");
}

/// Realism check (R10 review; the user's "rock in the cart's way"): along every piece of five
/// seeds to 3 km (both branches of every fork, stubs, halls entered by a second track, sky
/// cuts), the cart's clearance envelope over the rails is air in the field the chunks are
/// meshed from.
#[test]
fn no_rock_in_the_carts_way_on_any_branch() {
    let params = DensityParams::default();
    let space = crate::space::SpaceParams::default();
    let mut probed = 0;
    // `MINECART_SEEDS=n` adds the seeds 8..=n (a wider sweep by hand).
    let more: u64 = std::env::var("MINECART_SEEDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let seeds = [13466426571386268339u64, 14519638718076575443, 1, 4, 7, 17]
        .into_iter()
        .chain(8..=more);
    for seed in seeds {
        let mut track = Track::new();
        Planner::new(seed, PlanParams::default()).plan_to(&mut track, 3_000.0);
        let field = DensityField::new_with_space(&track, seed, params, space);
        for seg in track.segments() {
            for smp in seg.samples.iter().step_by(2) {
                // The rails past a rockfall's face are buried (the cart stops at the face).
                if crate::density::scree_start(seg).is_some_and(|s0| smp.s > s0 - 1e-6) {
                    continue;
                }
                let f = &smp.frame;
                let (right, up) = level_basis(f.tangent);
                for (x, y) in [
                    (-1.0, -0.2),
                    (1.0, -0.2),
                    (-1.0, 0.5),
                    (1.0, 0.5),
                    (-1.0, 1.2),
                    (1.0, 1.2),
                    (0.0, 1.2),
                    (0.0, -0.2),
                ] {
                    let d = field.density(f.pos + right * x + up * y);
                    probed += 1;
                    assert!(
                        d < 0.0,
                        "seed {seed}: rock ({d:.2}) at ({x}, {y}) on {} {} at s = {:.1} (stub {}, {:?})",
                        seg.info.index,
                        seg.piece.name(),
                        smp.s,
                        seg.stub,
                        field.carve.halls.place(seg.id, smp.s, f.pos, 0.0)
                    );
                }
            }
        }
    }
    assert!(probed > 100_000, "{probed}");
}

/// Consistency check (R10 review): every piece asks for the rock chunks around its own rails,
/// also where it makes no pills because it runs inside another track's hall. The streamer
/// meshes a chunk only for a live piece that asks for it, and the hall's owner stops asking
/// when its branch is cut at a fork: the hall then stayed unmeshed around the track the
/// player chose.
#[test]
fn every_piece_asks_for_the_chunks_around_its_rails() {
    use std::collections::HashSet;
    let params = DensityParams::default();
    let space = crate::space::SpaceParams::default();
    let (mut probed, mut inside) = (0, 0);
    for seed in [13466426571386268339u64, 14519638718076575443, 1, 4, 7, 17] {
        let mut track = Track::new();
        Planner::new(seed, PlanParams::default()).plan_to(&mut track, 3_000.0);
        let field = DensityField::new_with_space(&track, seed, params, space);
        for seg in track.segments() {
            let asked: HashSet<_> = field
                .chunks_of_segment(seg.id)
                .into_iter()
                .map(|(c, _, _)| c)
                .collect();
            for smp in seg.samples.iter().step_by(2) {
                let f = &smp.frame;
                let (right, up) = level_basis(f.tangent);
                let place = field.carve.halls.place(seg.id, smp.s, f.pos, 0.0);
                if matches!(place, crate::halls::HallPlace::Inside { .. }) {
                    inside += 1;
                }
                // The floor under the rails, the walls of a tunnel and the air over the rails.
                for (x, y) in [(0.0, -1.5), (-3.0, 1.0), (3.0, 1.0), (0.0, 3.0)] {
                    let g = field.to_grid(f.pos + right * x + up * y);
                    let c = crate::mesh::ChunkCoord::of_point(g, params.cell_size);
                    probed += 1;
                    assert!(
                        asked.contains(&c),
                        "seed {seed}: {} {} does not ask for the chunk at ({x}, {y}) from its rails at s = {:.1} ({place:?})",
                        seg.info.index,
                        seg.piece.name(),
                        smp.s
                    );
                }
            }
        }
    }
    assert!(
        probed > 50_000 && inside > 50,
        "{probed} probes, {inside} inside a hall"
    );
}

fn params_for(_seed: u64) -> PlanParams {
    PlanParams::default()
}

/// R9 streaming: a field grown a segment at a time, in a different order, with segments
/// truncated and discarded as the choices are made, carves exactly what the static field of
/// the same segments carves (the chunk hashes agree), and the plug closes a cut stub: rock
/// across the stub's tunnel past its last rail, air before it, and the envelope of the chosen
/// branch untouched.
#[test]
fn streaming_field_matches_the_static_field_and_plugs_cut_stubs() {
    let params = DensityParams::default();
    let seed = 4u64;
    // Walk the plan like the app: segments are added as they are planned, cuts applied.
    let mut track = Track::new();
    let mut planner = Planner::new(seed, PlanParams::default());
    let mut field = DensityField::empty(seed, params);
    let mut known: Vec<crate::track::SegmentId> = Vec::new();
    // Everything the walk did to the field, in order, to replay into a second field.
    enum Op {
        Add(Box<crate::track::Segment>),
        Truncate(crate::track::SegmentId, f64),
        Discard(crate::track::SegmentId),
        Plug(Box<crate::track::Segment>),
    }
    let mut ops: Vec<Op> = Vec::new();
    let mut s = PlanParams::default().start_s + 1.0;
    let mut plugged = Vec::new();
    while s < 900.0 {
        planner.maintain(&mut track, s);
        if let Some(sw) = track.next_switch().copied() {
            if s >= sw.frog_s {
                let lean = planner.safe_lean(&track, &sw);
                let res = planner.resolve(&mut track, sw.id, lean);
                for id in &res.cut.truncated {
                    let end = track.segment_by_id(*id).unwrap().s_end();
                    field.carve.truncate_segment(*id, end);
                    ops.push(Op::Truncate(*id, end));
                }
                for id in &res.cut.removed {
                    field.carve.discard_segment(*id);
                    ops.push(Op::Discard(*id));
                }
            }
        }
        for seg in track.segments() {
            if !known.contains(&seg.id) {
                known.push(seg.id);
                field.add_segment(seg);
                ops.push(Op::Add(Box::new(seg.clone())));
            }
        }
        for seg in track.segments().filter(|sg| sg.stub && sg.ends_dead()) {
            if !field.add_plug(seg).is_empty() {
                plugged.push(seg.id);
                ops.push(Op::Plug(Box::new(seg.clone())));
            }
        }
        s += 5.0;
    }
    assert!(!plugged.is_empty(), "seed 4 resolves a switch within 900 m");
    // The same walk replayed into a second field gives the same chunks: the field depends
    // only on what was planned and in which order (since R10 item 16 the world halls are
    // placed by the first track planned through a span, so a field rebuilt from the live
    // graph alone, without the cut branches, could differ where a cut branch owned a hall).
    let mut replayed = DensityField::empty(seed, params);
    for op in &ops {
        match op {
            Op::Add(seg) => {
                replayed.add_segment(seg);
            }
            Op::Truncate(id, end) => replayed.carve.truncate_segment(*id, *end),
            Op::Discard(id) => replayed.carve.discard_segment(*id),
            Op::Plug(seg) => {
                replayed.add_plug(seg);
            }
        }
    }
    let mut compared = 0;
    for c in field.chunks(&leaf_ends(&track)).into_iter().take(60) {
        let cf_a = field.chunk_field(c);
        let cf_b = replayed.chunk_field(c);
        if cf_a.candidate_key() != cf_b.candidate_key() {
            continue;
        }
        let a = mesh_chunk_styled(&cf_a, c, params.cell_size, MeshStyle::Lattice);
        let b = mesh_chunk_styled(&cf_b, c, params.cell_size, MeshStyle::Lattice);
        assert_eq!(a.hash, b.hash, "chunk {c:?}");
        compared += 1;
    }
    assert!(compared >= 10, "{compared} chunks compared");
    // The plug, on a stub ending in plain tunnel (a stub ending in a hall, where forks are
    // allowed since R10 item 16, ends in the hall's air).
    let stub = plugged
        .iter()
        .filter_map(|id| track.segment_by_id(*id))
        .find(|sg| {
            true && field
                .carve
                .space
                .open_spans(sg.s_end() - 60.0, sg.s_end() + 60.0)
                .is_empty()
        })
        .expect("a stub plugged in a tunnel");
    let f = stub.eval(stub.s_end());
    let (_, up) = level_basis(f.tangent);
    let axis = f.pos + up * params.axis_height;
    assert!(
        field.density(axis - f.tangent * 2.0) < 0.0,
        "air before the stub end"
    );
    // A stub that is a Trap's own end is closed by its scree slope instead: buried from a
    // rockfall's face on, or rising from just past a collapse's last rail.
    let scree = crate::density::scree_start(stub);
    if scree.is_none_or(|s0| s0 >= stub.s_end()) {
        assert!(
            field.density(axis + f.tangent * 0.5) < 0.0,
            "the pocket past the last rail"
        );
    }
    let zs = if scree.is_some() {
        [2.5, 3.5, 4.5]
    } else {
        [1.5, 2.5, 3.5]
    };
    for z in zs {
        assert!(
            field.density(axis + f.tangent * z) > 0.0,
            "rock in the plug at {z} m"
        );
        assert!(
            field.density(f.pos + f.tangent * z + up * (-0.5)) > 0.0,
            "rock at the floor"
        );
        assert!(
            field.density(f.pos + f.tangent * z + up * 3.0) > 0.0,
            "rock up high"
        );
    }
    // Beyond the plug the discarded tunnel is still carved (discarding never un-carves).
    assert!(field.density(axis + f.tangent * 8.0) < 0.0);
    // The envelope of every live segment is still air.
    for seg in track.live_segments() {
        for smp in seg.samples.iter().step_by(8) {
            let fr = &smp.frame;
            let (r, u) = level_basis(fr.tangent);
            for (x, y) in [(0.0, 0.0), (1.05, 1.25), (-1.05, -0.25)] {
                assert!(field.density(fr.pos + r * x + u * y) < 0.0, "s = {}", smp.s);
            }
        }
    }
    // Forgetting far-behind segments leaves the rest untouched.
    let before = field.density(axis + f.tangent * 8.0);
    let gone = field.carve.forget_before(200.0);
    assert!(!gone.is_empty());
    assert_eq!(field.density(axis + f.tangent * 8.0), before);
}

/// How long a chunk takes to mesh, split into field sampling and face shading (printed; the
/// budget numbers in the round notes come from here).
#[test]
fn chunk_meshing_cost_is_printed() {
    use crate::mesh::{mesh_chunk_styled, Field, MeshStyle};
    use std::cell::Cell;
    use std::time::Instant;
    struct Counting<'a> {
        inner: crate::density::ChunkField<'a>,
        density_calls: Cell<usize>,
        shade_calls: Cell<usize>,
        shade: bool,
    }
    // `Cell` is not `Sync`; the mesher only needs `Sync` for the task pool, and this test is
    // single-threaded.
    unsafe impl Sync for Counting<'_> {}
    impl Field for Counting<'_> {
        fn density(&self, p: DVec3) -> f64 {
            self.density_calls.set(self.density_calls.get() + 1);
            self.inner.density(p)
        }
        fn shade(&self, c: DVec3, n: DVec3) -> [f32; 3] {
            self.shade_calls.set(self.shade_calls.get() + 1);
            if self.shade {
                self.inner.shade(c, n)
            } else {
                [0.5; 3]
            }
        }
        fn classify(&self, centre: DVec3, half_diag: f64) -> crate::mesh::BlockClass {
            self.inner.classify(centre, half_diag)
        }
        fn shade_probed(&self, c: DVec3, n: DVec3, solid: &dyn Fn(DVec3) -> bool) -> [f32; 3] {
            self.shade_calls.set(self.shade_calls.get() + 1);
            if self.shade {
                self.inner.shade_probed(c, n, solid)
            } else {
                [0.5; 3]
            }
        }
    }
    let params = DensityParams::default();
    let track = seed_track(1, 700.0);
    let field = DensityField::new(&track, 1, params);
    let chunks = field.chunks(&leaf_ends(&track));
    let n = chunks.len().min(20);
    let mut report = String::new();
    for (label, style, shade) in [
        ("lattice, no shading", MeshStyle::Lattice, false),
        ("lattice", MeshStyle::Lattice, true),
        ("smooth", MeshStyle::Smooth, true),
    ] {
        let t0 = Instant::now();
        let (mut tris, mut cands, mut dens, mut shades) = (0, 0, 0, 0);
        for &c in chunks.iter().take(n) {
            let cf = Counting {
                inner: field.chunk_field(c),
                density_calls: Cell::new(0),
                shade_calls: Cell::new(0),
                shade,
            };
            cands += cf.inner.candidates();
            tris += mesh_chunk_styled(&cf, c, params.cell_size, style).triangles();
            dens += cf.density_calls.get();
            shades += cf.shade_calls.get();
        }
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        report.push_str(&format!(
            "  {label}: {n} chunks in {ms:.0} ms ({:.1} ms each), {tris} triangles ({} per chunk), {} density samples and {} faces per chunk, {} candidate pills per chunk\n",
            ms / n as f64,
            tris / n,
            dens / n,
            shades / n,
            cands / n
        ));
        assert!(tris > 0);
    }
    println!(
        "meshing cost ({} chunks for 700 m, carve {} pills):\n{report}",
        chunks.len(),
        field.carve.samples.len()
    );
    let _ = ChunkCoord(0, 0, 0);
}
