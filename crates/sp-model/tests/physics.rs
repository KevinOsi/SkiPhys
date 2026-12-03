//! Checks of the point-mass equations against hand calculations and published values.
//! Sources: docs/research/turn-physics.md.

use sp_model::deg;
use sp_model::physics::*;

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn carved_radius_follows_sidecut_and_cosine() {
    assert!(close(carved_radius(15.0, deg(60.0)), 7.5, 1e-12));
    assert!(close(carved_radius(15.0, 0.0), 15.0, 1e-12));
}

#[test]
fn balance_on_flat_ground_is_the_textbook_lean() {
    // α = 0: tan Φ = v²/(gR).
    let (v, r) = (10.0, 10.0);
    let lean = balance_lean(v, 1.0 / r, 0.0, deg(30.0));
    assert!(close(lean.tan(), v * v / (G * r), 1e-12));
}

#[test]
fn balance_matches_komissarov_form() {
    // [K 26]: tan Φ = v²/(gR cos α) − tan α cos β, with β = ψ + 90°.
    for &(v, r, a, psi) in &[
        (8.0, 12.0, 15.0, -40.0),
        (12.0, 7.0, 25.0, 30.0),
        (5.0, 20.0, 10.0, 80.0),
    ] {
        let (a, psi) = (deg(a), deg(psi));
        let beta = psi + deg(90.0);
        let expected = v * v / (G * r * a.cos()) - a.tan() * beta.cos();
        assert!(close(
            balance_lean(v, 1.0 / r, a, psi).tan(),
            expected,
            1e-12
        ));
    }
}

#[test]
fn g_load_is_cos_alpha_over_cos_lean() {
    assert!(close(g_load(0.0, deg(60.0)), 2.0, 1e-12));
    assert!(close(
        g_load(deg(15.0), deg(45.0)),
        deg(15.0).cos() * 2f64.sqrt(),
        1e-12
    ));
}

#[test]
fn carving_speed_limit_matches_jentschura_fahrbach_example() {
    // [JF]: R_sc = 14 m, α = 30° → v_limit = 10.91 m/s; v_max = √(g R_sc) = 11.72 m/s.
    assert!(close(carving_speed_limit(14.0, deg(30.0)), 10.91, 0.005));
    assert!(close(carving_speed_limit(14.0, 0.0), 11.72, 0.005));
}

#[test]
fn fall_line_edge_table_from_the_research_notes() {
    // turn-physics.md §3, slope 15°.
    let e = |v: f64, r: f64| pure_carve_edge_at_fall_line(v, r, deg(15.0)).map(f64::to_degrees);
    assert!(close(e(10.0, 13.0).unwrap(), 54.3, 0.05));
    assert!(close(e(10.0, 17.0).unwrap(), 38.4, 0.05));
    assert!(close(e(12.0, 17.0).unwrap(), 63.4, 0.05));
    assert!(e(12.0, 13.0).is_none());
}

#[test]
fn pure_carve_edge_agrees_with_fall_line_formula_and_balances() {
    let (v, r, a) = (9.0, 15.0, deg(12.0));
    let at_fall_line = pure_carve_edge(v, r, a, 0.0).unwrap();
    assert!(close(
        at_fall_line,
        pure_carve_edge_at_fall_line(v, r, a).unwrap(),
        1e-9
    ));
    // Plug back in: carving the sidecut arc at that edge needs exactly that lean.
    for psi in [-60.0, -20.0, 0.0, 40.0, 80.0] {
        let psi = deg(psi);
        let edge = pure_carve_edge(v, r, a, psi).unwrap();
        if edge > 0.0 {
            let lean = balance_lean(v, sidecut_curvature(edge, r), a, psi);
            assert!(
                close(lean, edge, 1e-9),
                "ψ = {psi}: lean {lean} vs edge {edge}"
            );
        }
    }
}

#[test]
fn carved_arc_never_needs_more_lean_than_edge() {
    let (r, a) = (15.0, deg(15.0));
    for v in [4.0, 8.0, 12.0, 16.0] {
        for edge in [5.0, 20.0, 45.0, 70.0] {
            for psi in [-80.0, -30.0, 0.0, 30.0, 80.0] {
                let (edge, psi) = (deg(edge), deg(psi));
                let k = carved_curvature(edge, r, v, a, psi);
                assert!(k <= sidecut_curvature(edge, r) + 1e-12);
                // Where even running straight needs more lean than the edge (low edge while
                // traversing), the arc is clamped at straight and the skis slip; skip those.
                if k > 0.0 {
                    assert!(balance_lean(v, k, a, psi) <= edge + 1e-9);
                }
            }
        }
    }
    // Flat skis run straight.
    assert_eq!(carved_curvature(0.0, r, 10.0, a, 0.0), 0.0);
}
