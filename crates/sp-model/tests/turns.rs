//! End-to-end checks of the integrator, the solver and the summary.

use sp_model::turn::{simulate, Controls};
use sp_model::{deg, physics::G, simulate_run, Params, SolveError, Warning};

fn kmh(v: f64) -> f64 {
    v / 3.6
}

fn params(speed_kmh: f64, slope: f64, edge: f64, sidecut: f64) -> Params {
    Params {
        speed: kmh(speed_kmh),
        slope: deg(slope),
        peak_edge: deg(edge),
        sidecut_radius: sidecut,
        ..Params::default()
    }
}

#[test]
fn energy_is_conserved_without_friction_or_drag() {
    // v_end² − v_start² = 2 g sin α · Δy when nothing dissipates.
    let p = Params {
        mu: 0.0,
        drag_area: 0.0,
        ..params(36.0, 15.0, 55.0, 15.0)
    };
    let t = simulate(
        &p,
        Controls {
            start_heading: deg(-60.0),
            start_speed: 10.0,
            hold: 1.0,
            brake: 0.0,
        },
        false,
    )
    .unwrap();
    let lhs = t.end.speed.powi(2) - 10.0f64.powi(2);
    let rhs = 2.0 * G * p.slope.sin() * t.end.y;
    assert!(
        (lhs - rhs).abs() < 1e-6 * rhs.abs().max(1.0),
        "{lhs} vs {rhs}"
    );
}

#[test]
fn solved_turn_links_up_and_holds_the_average_speed() {
    let p = Params::default();
    let run = simulate_run(&p, 2).unwrap();
    let half = &run.solution.turn;
    assert!(
        (half.end.heading + half.start.heading).abs() < 1e-6,
        "turn must end mirrored"
    );
    assert!(
        (half.end.speed - half.start.speed).abs() < 1e-4,
        "speed must repeat"
    );
    assert!(
        (half.mean_speed - p.speed).abs() < 1e-4,
        "average speed must match the slider"
    );
}

#[test]
fn halving_the_step_barely_changes_the_answer() {
    let coarse = simulate_run(&Params::default(), 1).unwrap().summary;
    let fine = simulate_run(
        &Params {
            step: 0.0025,
            ..Params::default()
        },
        1,
    )
    .unwrap()
    .summary;
    let rel = |a: f64, b: f64| ((a - b) / b).abs();
    assert!(rel(coarse.turn_duration, fine.turn_duration) < 1e-3);
    assert!(rel(coarse.peak_g, fine.peak_g) < 1e-3);
    assert!(rel(coarse.edge_change_speed, fine.edge_change_speed) < 1e-3);
}

#[test]
fn load_peaks_after_the_fall_line() {
    // Measured: outside-foot load peaks after gate passage / the fall line
    // (Falda-Buscaiot 2017 P3; Klous 2007 ~60% of the turn).
    for p in [
        Params::default(),
        params(30.0, 6.0, 45.0, 15.0),
        params(45.0, 15.0, 65.0, 15.0),
    ] {
        let s = simulate_run(&p, 1).unwrap().summary;
        assert!(
            s.peak_g_heading > 0.0,
            "peak at {}°",
            s.peak_g_heading.to_degrees()
        );
    }
}

#[test]
fn load_is_lightest_at_the_edge_change() {
    // With the edges flat, the skis drift down into the new turn with the skier upright over
    // them: lean 0, felt load cos α, the lightest moment of the turn. (The much lighter feet
    // measured at the edge change, 0.1–0.4 BW per leg (Nakazato 2011), also come from the skier's
    // own up/down movement, which the point mass doesn't have.)
    let p = Params::default();
    let run = simulate_run(&p, 1).unwrap();
    let s = &run.solution.turn.samples;
    assert!(
        (s[0].g_load - p.slope.cos()).abs() < 1e-6,
        "edge-change load {}",
        s[0].g_load
    );
    assert!(s[0].lean.abs() < 1e-6);
    let lightest = s.iter().map(|x| x.g_load).fold(f64::INFINITY, f64::min);
    assert!(lightest >= p.slope.cos() - 1e-6);
}

#[test]
fn lean_is_continuous_through_the_edge_change() {
    let run = simulate_run(&Params::default(), 3).unwrap();
    for w in run.samples.windows(2) {
        let d = (w[1].s.lean - w[0].s.lean).abs();
        assert!(
            d < 2f64.to_radians(),
            "lean jumps {:.2}° at t={:.3}",
            d.to_degrees(),
            w[0].t
        );
    }
}

#[test]
fn gentle_slope_holds_speed_by_pure_carving() {
    let run = simulate_run(&params(30.0, 6.0, 45.0, 15.0), 1).unwrap();
    assert_eq!(run.solution.skid_speed_loss, 0.0);
    assert!(
        run.summary.warnings.is_empty(),
        "{:?}",
        run.summary.warnings
    );
}

#[test]
fn steeper_slope_needs_skidding_to_hold_speed() {
    let run = simulate_run(&params(40.0, 25.0, 60.0, 15.0), 1).unwrap();
    assert!(run.solution.skid_speed_loss > 0.0);
    assert!(run
        .summary
        .warnings
        .iter()
        .any(|w| matches!(w, Warning::NeedsSkidding { .. })));
}

#[test]
fn too_fast_for_the_ski_is_flagged() {
    // 45 km/h is above √(g R_sc cos α) ≈ 43 km/h for a 15 m ski on 15°.
    let s = simulate_run(&params(45.0, 15.0, 65.0, 15.0), 1)
        .unwrap()
        .summary;
    assert!(s
        .warnings
        .iter()
        .any(|w| matches!(w, Warning::AboveCarvingSpeedLimit { .. })));
    assert!(s
        .warnings
        .iter()
        .any(|w| matches!(w, Warning::EdgeLimited { .. })));
}

#[test]
fn slow_on_steep_with_a_big_arc_is_explained() {
    assert_eq!(
        simulate_run(&params(25.0, 20.0, 50.0, 15.0), 1).unwrap_err(),
        SolveError::ArcTooBigForSpeed
    );
}

#[test]
fn too_flat_is_explained() {
    assert_eq!(
        simulate_run(&params(60.0, 2.0, 30.0, 15.0), 1).unwrap_err(),
        SolveError::TooFlat
    );
}

#[test]
fn linked_turns_alternate_and_join_up() {
    let run = simulate_run(&Params::default(), 3).unwrap();
    let first = run.samples.iter().find(|r| r.turn == 1).unwrap();
    let before = run.samples.iter().rev().find(|r| r.turn == 0).unwrap();
    // Positions continue across the join and the second turn goes the other way.
    assert!(
        (first.ski[0] - before.ski[0]).abs() < 0.2 && (first.ski[1] - before.ski[1]).abs() < 0.2
    );
    let mid = |k: usize| {
        run.samples
            .iter()
            .filter(|r| r.turn == k)
            .nth(100)
            .unwrap()
            .s
            .edge
    };
    assert!(mid(0) > 0.0 && mid(1) < 0.0 && mid(2) > 0.0);
}
