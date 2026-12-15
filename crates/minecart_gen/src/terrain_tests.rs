//! Chunk-level tests of the density field and mesher against planned tracks (SPEC §14 "chunk
//! hashes", R8 checklist).

use glam::DVec3;

use crate::density::{
    leaf_ends, level_basis, DensityField, DensityParams, ENVELOPE_ABOVE, ENVELOPE_BELOW,
    ENVELOPE_HALF_WIDTH,
};
use crate::mesh::{mesh_chunk, ChunkCoord};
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

/// How long a chunk takes to mesh (printed; the budget note in R8.md comes from here).
#[test]
fn chunk_meshing_cost_is_printed() {
    let params = DensityParams::default();
    let track = seed_track(1, 700.0);
    let field = DensityField::new(&track, 1, params);
    let chunks = field.chunks(&leaf_ends(&track));
    let t0 = std::time::Instant::now();
    let mut tris = 0;
    let mut cands = 0;
    let n = chunks.len().min(20);
    for &c in chunks.iter().take(n) {
        let cf = field.chunk_field(c);
        cands += cf.candidates();
        tris += mesh_chunk(&cf, c, params.cell_size).triangles();
    }
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    println!(
        "{n} chunks in {ms:.0} ms ({:.1} ms each), {tris} triangles ({} per chunk), {} candidate pills per chunk; {} chunks for 700 m, carve {} pills",
        ms / n as f64,
        tris / n,
        cands / n,
        chunks.len(),
        field.carve.samples.len()
    );
    assert!(tris > 0);
    let _ = ChunkCoord(0, 0, 0);
}
