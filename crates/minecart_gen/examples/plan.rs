//! Print the planner's output for a seed without opening a window:
//!
//! ```text
//! cargo run -p minecart_gen --example plan -- --seed 1 --dist 3000
//! cargo run -p minecart_gen --example plan -- --seeds 50        # rejection statistics only
//! ```

use minecart_gen::track::{Piece, PlanParams, Planner, Reject, Track};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut seed = 1u64;
    let mut dist = 3000.0;
    let mut seeds = 0u64;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--seed" => {
                seed = args.get(i + 1).and_then(|v| v.parse().ok()).unwrap_or(seed);
                i += 1;
            }
            "--dist" => {
                dist = args.get(i + 1).and_then(|v| v.parse().ok()).unwrap_or(dist);
                i += 1;
            }
            "--seeds" => {
                seeds = args.get(i + 1).and_then(|v| v.parse().ok()).unwrap_or(20);
                i += 1;
            }
            other => eprintln!("unknown argument {other}"),
        }
        i += 1;
    }
    let params = PlanParams::default();
    if seeds > 0 {
        let mut total = minecart_gen::track::PlanStats::default();
        let mut kinds = std::collections::BTreeMap::new();
        for s in 1..=seeds {
            let mut planner = Planner::new(s, params);
            let mut track = Track::new();
            planner.plan_to(&mut track, dist);
            for seg in track.segments() {
                *kinds.entry(seg.piece.name()).or_insert(0u64) += 1;
            }
            let st = &planner.stats;
            if st.forced > 0 {
                let forced: Vec<String> = track
                    .segments()
                    .filter(|seg| seg.info.forced)
                    .map(|seg| format!("{:.0} m ({})", seg.s_start(), seg.info.kind.name()))
                    .collect();
                println!("seed {s}: {} forced at {}", st.forced, forced.join(", "));
            }
            total.segments += st.segments;
            total.candidates += st.candidates;
            total.fallbacks += st.fallbacks;
            total.forced += st.forced;
            total.switches += st.switches;
            total.switch_rejects += st.switch_rejects;
            total.frog_hidden += st.frog_hidden;
            total.gaps += st.gaps;
            total.jumps += st.jumps;
            total.dead_ends += st.dead_ends;
            total.gap_rejects += st.gap_rejects;
            total.tail_forced += st.tail_forced;
            total.obstacles += st.obstacles;
            total.obstacle_rejects += st.obstacle_rejects;
            total.chains += st.chains;
            total.chain_misses += st.chain_misses;
            total.buffer_stops += st.buffer_stops;
            total.rockfalls += st.rockfalls;
            for (a, b) in total.rejections.iter_mut().zip(st.rejections) {
                *a += b;
            }
        }
        println!("{seeds} seeds to {dist:.0} m: {} segments from {} candidates ({:.2} per segment), {} fallbacks, {} forced, {} switches ({} attempts failed, {} with the frog out of sight so no Trap)",
            total.segments, total.candidates, total.candidates as f64 / total.segments as f64, total.fallbacks, total.forced, total.switches, total.switch_rejects, total.frog_hidden);
        println!("hazards: {} one-sided gaps ({} draws unplaceable), {} side obstacles ({} unplaceable), {} full gaps, {} dead ends ({} tails forced; {} buffer stops, {} rockfalls), {} chained pairs ({} chain requests without room)",
            total.gaps, total.gap_rejects, total.obstacles, total.obstacle_rejects, total.jumps, total.dead_ends, total.tail_forced, total.buffer_stops, total.rockfalls, total.chains, total.chain_misses);
        for (r, n) in Reject::ALL.iter().zip(total.rejections) {
            println!("  rejected for {:<36} {n}", r.name());
        }
        println!("pieces: {kinds:?}");
        return;
    }
    let mut planner = Planner::new(seed, params);
    let mut track = Track::new();
    planner.plan_to(&mut track, dist);
    println!(
        "seed {seed}, planned to {dist:.0} m, clearance {} m, horizon ≥ {} m",
        params.clearance, params.horizon_min
    );
    println!(
        "{:>3} {:>7} {:>6} {:<22} {:>5} {:>6} {:>11} {:>16} {:<9} detail",
        "#", "s", "len", "piece", "d", "fric", "v_lo/v_hi", "window", "branch"
    );
    for seg in track.segments() {
        let info = &seg.info;
        let window = info
            .window
            .map(|(a, b)| format!("{a:4.1}-{b:4.1}@{:.0}", info.window_s))
            .unwrap_or_else(|| "-".into());
        let flight = info
            .flight
            .map(|(a, b)| format!(" flight {:.0}→{:.0} m", a, b))
            .unwrap_or_default();
        let branch = match (seg.stub, seg.branch) {
            (true, Some(b)) => format!(
                "STUB {} {}{}",
                b.route.name(),
                b.kind.name(),
                if b.default { " *" } else { "" }
            ),
            (true, None) => "STUB".to_string(),
            (false, Some(b)) => format!(
                "{} {} ρ{:.1}{}",
                b.route.name(),
                b.kind.name(),
                info.rho,
                if b.default { " *" } else { "" }
            ),
            (false, None) if info.kind != minecart_gen::track::BranchKind::Trunk => {
                format!("({})", info.kind.name())
            }
            _ => String::new(),
        };
        let hazards: String = seg
            .hazards
            .iter()
            .map(|h| {
                format!(
                    " [{} {:.0}-{:.0} m, tell from {:.0} m = {:.1} s at {:.0} m/s]",
                    h.name(),
                    h.s0,
                    h.s1,
                    h.see_from_s,
                    h.tell_dist() / h.v_hi.max(0.1),
                    h.v_hi
                )
            })
            .collect();
        println!(
            "{:>3} {:>7.0} {:>6.0} {:<22} {:>5.2} {:>6.2} {:>5.1}/{:<5.1} {:>16} {:<9} {}{flight}{}{hazards}{}",
            info.index,
            seg.s_start(),
            seg.len(),
            seg.piece.name(),
            info.d,
            info.friction_scale,
            info.band_end.lo,
            info.band_end.hi,
            window,
            branch,
            describe(&seg.piece),
            if info.forced { " FORCED" } else { "" },
            if seg.ends_dead() && !seg.stub { " DEAD END" } else { "" }
        );
    }
    let st = &planner.stats;
    println!(
        "\n{} segments from {} candidates, {} fallbacks, {} forced; {} switches ({} failed, {} without a Trap: frog hidden), {} choices ({} by default, * = default route); {} gaps, {} jumps, {} dead ends; {} clearance samples",
        st.segments,
        st.candidates,
        st.fallbacks,
        st.forced,
        st.switches,
        st.switch_rejects,
        st.frog_hidden,
        st.choices,
        st.defaults,
        st.gaps,
        st.jumps,
        st.dead_ends,
        planner.clearance_samples()
    );
    for (r, n) in Reject::ALL.iter().zip(st.rejections) {
        if n > 0 {
            println!("  rejected for {:<36} {n}", r.name());
        }
    }
    let end = track
        .live_segments()
        .map(|s| s.samples.last().unwrap().frame.pos.y)
        .fold(0.0, f64::min);
    println!("descended {:.0} m over {dist:.0} m", -end);
}

fn describe(piece: &Piece) -> String {
    let deg = f64::to_degrees;
    match *piece {
        Piece::Straight { len } => format!("{len:.0} m"),
        Piece::Arc {
            radius,
            angle,
            bank_in,
        } => format!(
            "R {radius:.0}, {:+.0}°, bank {:.0}°",
            deg(angle),
            deg(bank_in)
        ),
        Piece::Drop {
            drop_angle,
            ramp_len,
            hold_len,
        } => format!(
            "{:.0}°, ramp {ramp_len:.0}, hold {hold_len:.0}",
            deg(drop_angle)
        ),
        Piece::SBend {
            radius,
            angle,
            straight_len,
        } => format!("R {radius:.0}, {:+.0}°, mid {straight_len:.0}", deg(angle)),
        Piece::BankedSweeper {
            radius,
            angle,
            bank,
            ..
        } => format!("R {radius:.0}, {:+.0}°, bank {:.0}°", deg(angle), deg(bank)),
        Piece::AdverseBank {
            radius,
            angle,
            bank_out,
        } => format!(
            "R {radius:.0}, {:+.0}°, adverse {:.0}°",
            deg(angle),
            deg(bank_out)
        ),
        Piece::Helix {
            radius,
            angle,
            pitch_delta,
            bank,
            ..
        } => format!(
            "R {radius:.0}, {:+.2} turns, pitch {:+.1}°, bank {:.0}°",
            angle / std::f64::consts::TAU,
            deg(pitch_delta),
            deg(bank)
        ),
        Piece::Crest {
            angle,
            up_len,
            over_len,
            runout_len,
        } => format!(
            "{:.0}°, up {up_len:.0}, over {over_len:.0}, runout {runout_len:.0}",
            deg(angle)
        ),
        Piece::Grade { len, pitch_delta } => format!("{len:.0} m, {:+.1}°", deg(pitch_delta)),
        Piece::Fork { radius, angle, .. } => format!("R {radius:.0}, {:.0}°", deg(angle)),
        Piece::Bend {
            radius,
            angle,
            bank,
            pull,
            lead_len,
            ..
        } => format!(
            "R {radius:.0}, {:+.0}°, bank {:.0}°, pull {:.0}°, lead {lead_len:.0}",
            deg(angle),
            deg(bank),
            deg(pull)
        ),
        Piece::Sweep {
            radii, angle, dip, ..
        } => format!(
            "R {:.0} to {:.0}, {:+.0}°, {:+.0}° steeper",
            radii.0,
            radii.1,
            deg(angle),
            deg(dip)
        ),
        Piece::Jump {
            lip_angle,
            lip_len,
            gap_len,
            runout_len,
        } => format!(
            "lip {:.0}° over {lip_len:.0}, gap {gap_len:.1} m, runout {runout_len:.0}",
            deg(lip_angle)
        ),
        Piece::Plane { len, from, to } => format!("{len:.0} m, bend {from:+.4} to {to:+.4}"),
        Piece::Roll {
            len, slope, bank, ..
        } => format!(
            "{len:.0} m, slope {:.0} to {:.0}, bank {:.0} to {:.0}",
            deg(slope.0),
            deg(slope.1),
            deg(bank.0),
            deg(bank.1)
        ),
        Piece::Shift { len, across } => format!("{len:.0} m, {across:+.1} m over"),
        Piece::Plunge {
            steep,
            lip_len,
            hold_len,
            foot_len,
            ..
        } => format!(
            "{:.0}°, lip {lip_len:.0}, hold {hold_len:.0}, foot {foot_len:.0}",
            deg(steep)
        ),
    }
}
