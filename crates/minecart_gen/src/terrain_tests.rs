//! Chunk-level tests of the density field and mesher against planned tracks (SPEC §14 "chunk
//! hashes", R8 checklist).

use glam::DVec3;

use crate::density::{
    leaf_ends, level_basis, DensityField, DensityParams, ENVELOPE_ABOVE, ENVELOPE_BELOW,
    ENVELOPE_HALF_WIDTH,
};
use crate::mesh::{mesh_chunk, mesh_chunk_styled, BlockClass, ChunkCoord, Field, MeshStyle};
use crate::track::{varied, PlanParams, Planner, Track};

/// The same chunk hashes the same whether it is meshed first or last, from a field built from
/// a track planned to 500 m or to 900 m (the carve list is a set).
#[test]
fn chunk_hashes_do_not_depend_on_build_order_or_plan_length() {
    let params = DensityParams::default();
    let field = |dist: f64| {
        let mut track = Track::new();
        let mut planner = Planner::new(1, PlanParams::yard());
        planner.plan_to(&mut track, dist);
        let field = DensityField::new_with_space(&track, 1, params, planner.space().params);
        (track, field)
    };
    let ((short, f_short), (_, f_long)) = (field(500.0), field(900.0));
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

/// No triangle of any chunk lies inside the clearance envelope of any segment (the R8 checklist's
/// "no rock ever intersects the rails or the cart"), and the first metres of every seed mesh to
/// something.
#[test]
fn no_rock_inside_the_clearance_envelope() {
    let params = DensityParams::default();
    let track = varied::run().1;
    for seed in [1u64, 7, 18] {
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
    let track = varied::run().1;
    for seed in [1u64, 7, 18] {
        let field = DensityField::new(&track, seed, params);
        let chunks = field.chunks(&leaf_ends(&track));
        let mut floor_vertices = 0;
        for &c in chunks.iter().take(80) {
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
    let track = varied::run().1;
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
/// over 40 chunks of each of the tracks (pits, halls, sets, both ways of a switch), and skips
/// most of the points.
#[test]
fn coarse_first_sampling_matches_sampling_every_point() {
    let params = DensityParams::default();
    let mut checked = 0;
    let mut sampled = 0usize;
    for (name, track, space) in varied::all() {
        let field = DensityField::new_with_space(&track, 1, params, space.params);
        let chunks = field.chunks(&leaf_ends(&track));
        for &c in chunks.iter().step_by((chunks.len() / 40).max(1)).take(40) {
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
                    "{name} chunk {c:?} point {i}: coarse {a} vs full {b}"
                );
            }
            let a = mesh_chunk_styled(&cf, c, params.cell_size, MeshStyle::Lattice);
            let b = mesh_chunk_styled(&Flat(cf), c, params.cell_size, MeshStyle::Lattice);
            assert_eq!(a.hash, b.hash, "{name} chunk {c:?}");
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
    use crate::density::segment_timbered;
    let (mut cut, mut would_change) = (0, 0);
    for seg in varied::run().1.segments() {
        let carried = segment_timbered(seg);
        for part in [0.1, 0.3, 0.6] {
            let mut stub = seg.clone();
            cut += u32::from(stub.truncate_at(seg.s_start() + part * seg.len()));
            assert_eq!(segment_timbered(&stub), carried, "{} m", stub.s_end());
            // (Were it asked anew.)
            stub.timbered_before_cut = None;
            would_change += u32::from(segment_timbered(&stub) != carried);
        }
    }
    assert!(cut > 100 && would_change > 3, "{cut} cuts, {would_change}");
}

/// Realism check (R10 review; the user's "rock in the cart's way"): along every piece of the
/// tracks, both ways of a switch too, the cart's clearance envelope over the rails is air in the
/// field the chunks are meshed from. (Halls that a second track enters: `tests/shared_halls.rs`.)
#[test]
fn no_rock_in_the_carts_way_on_any_branch() {
    let params = DensityParams::default();
    let mut probed = 0;
    // `MINECART_SEEDS=n` asks the rock of n seeds (a wider sweep by hand).
    let more: u64 = std::env::var("MINECART_SEEDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3);
    for (seed, (name, track, space)) in
        (1..=more).flat_map(|seed| varied::all().into_iter().map(move |w| (seed, w)))
    {
        // (The yard's rock stands for the yard's own track, not for the switch laid over it.)
        if name == "the switch" {
            continue;
        }
        let field = DensityField::new_with_space(&track, seed, params, space.params);
        for seg in track.segments() {
            for smp in seg.samples.iter().step_by(2) {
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
                        "{name}, seed {seed}: rock ({d:.2}) at ({x}, {y}) on {} {} at s = {:.1} (stub {}, {:?})",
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
/// also where it makes no pills because it runs inside another track's hall (that:
/// `tests/shared_halls.rs`). The streamer
/// meshes a chunk only for a live piece that asks for it, and the hall's owner stops asking
/// when its branch is cut at a fork: the hall then stayed unmeshed around the track the
/// player chose.
#[test]
fn every_piece_asks_for_the_chunks_around_its_rails() {
    use std::collections::HashSet;
    let params = DensityParams::default();
    let mut probed = 0;
    for (name, track, space) in varied::all() {
        let field = DensityField::new_with_space(&track, 1, params, space.params);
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
                // The floor under the rails, the walls of a tunnel and the air over the rails.
                for (x, y) in [(0.0, -1.5), (-3.0, 1.0), (3.0, 1.0), (0.0, 3.0)] {
                    let g = field.to_grid(f.pos + right * x + up * y);
                    let c = crate::mesh::ChunkCoord::of_point(g, params.cell_size);
                    probed += 1;
                    assert!(
                        asked.contains(&c),
                        "{name}: {} {} does not ask for the chunk at ({x}, {y}) from its rails at s = {:.1} ({place:?})",
                        seg.info.index,
                        seg.piece.name(),
                        smp.s
                    );
                }
            }
        }
    }
    assert!(probed > 50_000, "{probed} probes");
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
    let (mut planner, mut track) = varied::open_switch();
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
    let mut s = 1.0;
    let mut plugged = Vec::new();
    while s < 600.0 {
        if let Some(sw) = track.next_switch().copied() {
            if s >= sw.frog_s {
                let res = planner.resolve(&mut track, sw.id, 0.0);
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
    assert!(!plugged.is_empty(), "the switch is taken");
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
    let stub = plugged
        .iter()
        .filter_map(|id| track.segment_by_id(*id))
        .next()
        .expect("a stub plugged in a tunnel");
    let f = stub.eval(stub.s_end());
    let (_, up) = level_basis(f.tangent);
    let axis = f.pos + up * params.axis_height;
    assert!(
        field.density(axis - f.tangent * 2.0) < 0.0,
        "air before the stub end"
    );
    assert!(
        field.density(axis + f.tangent * 0.5) < 0.0,
        "the pocket past the last rail"
    );
    for z in [1.5, 2.5, 3.5] {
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
    let track = varied::run().1;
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
        "meshing cost ({} chunks, carve {} pills):\n{report}",
        chunks.len(),
        field.carve.samples.len()
    );
    let _ = ChunkCoord(0, 0, 0);
}
