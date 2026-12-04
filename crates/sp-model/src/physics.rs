//! Point-mass mechanics of a carved turn on an inclined plane.
//!
//! Sources (see `docs/research/turn-physics.md`):
//! - [K]  Komissarov, "Modelling of carving turns in alpine skiing", arXiv:1812.02539.
//! - [JF] Jentschura & Fahrbach, Can. J. Phys. 82:249 (2004).
//!
//! # Frame and sign conventions
//! Slope frame: `x` across the slope (horizontal), `y` down the fall line, `z` out of the snow.
//! Heading `ψ` is measured from the fall line: `u = (sin ψ, cos ψ, 0)`. `ψ = 0` is straight
//! down the fall line, `±90°` is traversing. Curvature `κ = dψ/ds`. For `κ > 0` the centre of the
//! turn lies along `n = du/dψ = (cos ψ, −sin ψ, 0)`.
//!
//! Edge angle `Ψ` and lean `Φ` are signed: positive means tilted toward `n`, the inside of a
//! `κ > 0` turn. Komissarov's traverse angle is `β = ψ + 90°`.

/// Gravitational acceleration, m/s².
pub const G: f64 = 9.81;

/// Largest edge angle the model accepts; beyond this `cos Ψ` makes the radius vanish.
pub const MAX_EDGE: f64 = 85.0 * std::f64::consts::PI / 180.0;

/// Radius an ideally carving ski cuts at edge angle `edge` (rad): `R = R_sc · cos Ψ` [K 34, JF 6].
pub fn carved_radius(r_sidecut: f64, edge: f64) -> f64 {
    r_sidecut * edge.abs().min(MAX_EDGE).cos()
}

/// Smooth 0→1 ramp (cubic smoothstep) for `x` in `[0, 1]`, clamped outside.
pub fn smoothstep(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Curvature of the full sidecut arc at this edge angle: `1 / (R_sc cos Ψ)` (1/m).
pub fn sidecut_curvature(edge: f64, r_sidecut: f64) -> f64 {
    1.0 / carved_radius(r_sidecut, edge)
}

/// Curvature a stacked skier balances at edge `Ψ` (lean = edge), for a turn toward `+n` at speed
/// `v` and heading `ψ`: solve `tan Ψ = (v²κ + g sin α sin ψ)/(g cos α)` for `κ`.
///
/// It can be negative: with the edges nearly flat while still crossing the hill, gravity drifts
/// the skis down toward the fall line, i.e. the path starts to bend into the next turn. That drift
/// is the crossover, and it keeps the lean continuous through the edge change.
pub fn balance_curvature(edge: f64, v: f64, slope: f64, heading: f64) -> f64 {
    (G * slope.cos() * edge.tan() - G * slope.sin() * heading.sin()) / (v * v)
}

/// Curvature (1/m) of the arc a ski edged at `Ψ ≥ 0` actually follows, turning toward `+n`.
///
/// The ski bends toward its sidecut arc `R_sc cos Ψ` ([K 34], [JF 6]), but only as far as the
/// skier's balance can load it: an arc that needs more lean than the edge angle opens up. So the
/// curvature is the smaller of the sidecut arc and the balance limit. **Model assumption:** a
/// partly bent ski still carves a wider arc rather than skidding. It reproduces two measured
/// facts (Reid et al. 2020): radii well above `R_sc cos Ψ` at low edge angles, and near-straight
/// running at the edge change. With the edges almost flat the path may bend gently the other way
/// (drifting into the next turn), limited to the same sidecut curvature.
pub fn carved_curvature(edge: f64, r_sidecut: f64, v: f64, slope: f64, heading: f64) -> f64 {
    let e = edge.clamp(0.0, MAX_EDGE);
    let limit = sidecut_curvature(e, r_sidecut);
    balance_curvature(e, v, slope, heading).clamp(-limit, limit)
}

/// Lateral snow force per unit mass needed to follow the path (m/s²), signed along `n`.
/// `v²κ` is the centripetal demand, and `g sin α sin ψ` is the part of gravity across the track.
pub fn lateral_demand(v: f64, kappa: f64, slope: f64, heading: f64) -> f64 {
    v * v * kappa + G * slope.sin() * heading.sin()
}

/// Lean `Φ` needed for balance (rad, signed): `tan Φ = (v²κ + g sin α sin ψ)/(g cos α)`.
/// Same as [K 26] / [JF 27]: `tan Φ = v²/(gR cos α) − tan α cos β`.
pub fn balance_lean(v: f64, kappa: f64, slope: f64, heading: f64) -> f64 {
    (lateral_demand(v, kappa, slope, heading) / (G * slope.cos())).atan()
}

/// Felt load in multiples of body weight: `cos α / cos Φ` [K 33].
pub fn g_load(slope: f64, lean: f64) -> f64 {
    slope.cos() / lean.cos()
}

/// Inputs to the speed equation that stay fixed during a run.
#[derive(Clone, Copy, Debug)]
pub struct Resistance {
    /// Ski–snow friction coefficient μ.
    pub mu: f64,
    /// `1 / L_g = ½ ρ C_d A / m` (1/m).
    pub inv_aero_length: f64,
}

/// Along-track acceleration (m/s²) [K 21]: gravity along the track minus friction
/// (μ × the full snow reaction) minus air drag.
pub fn speed_rate(v: f64, slope: f64, heading: f64, lean: f64, r: Resistance) -> f64 {
    G * slope.sin() * heading.cos() - r.mu * G * g_load(slope, lean) - r.inv_aero_length * v * v
}

/// Above this speed no balanced pure carve exists without angulation: `V_sc = √(g R_sc cos α)`
/// [K 44, JF 36].
pub fn carving_speed_limit(r_sidecut: f64, slope: f64) -> f64 {
    (G * r_sidecut * slope.cos()).sqrt()
}

/// Edge angle a stacked skier (no angulation) needs straight down the fall line at speed `v`:
/// `sin Ψ = v² / (g R_sc cos α)`. `None` when `v ≥ V_sc`.
pub fn pure_carve_edge_at_fall_line(v: f64, r_sidecut: f64, slope: f64) -> Option<f64> {
    let s = v * v / (G * r_sidecut * slope.cos());
    (s < 1.0).then(|| s.asin())
}

/// Offset of the centre of mass from the ski contact line in the slope frame, for a skier whose
/// CoM sits `height` above the snow along a line tilted by the lean `Φ` toward `n`.
pub fn com_offset(height: f64, heading: f64, lean: f64) -> [f64; 3] {
    let (n_x, n_y) = (heading.cos(), -heading.sin());
    let side = height * lean.sin();
    [side * n_x, side * n_y, height * lean.cos()]
}

/// Edge angle a stacked skier (no angulation) needs at this instant to carve cleanly at speed
/// `v`, heading `ψ`, turning toward `+n`: the smallest `Ψ ≥ 0` with
/// `tan Ψ = v²/(g R_sc cos Ψ cos α) + tan α sin ψ` (the ideal-carving equation [K 35] solved for
/// the edge). `None` when no edge up to `MAX_EDGE` is enough.
pub fn pure_carve_edge(v: f64, r_sidecut: f64, slope: f64, heading: f64) -> Option<f64> {
    // Multiply through by cos Ψ: f(Ψ) = sin Ψ − a − b cos Ψ, increasing on [0, MAX_EDGE].
    let a = v * v / (G * r_sidecut * slope.cos());
    let b = slope.tan() * heading.sin();
    let f = |e: f64| e.sin() - a - b * e.cos();
    if f(0.0) >= 0.0 {
        return Some(0.0);
    }
    if f(MAX_EDGE) < 0.0 {
        return None;
    }
    let (mut lo, mut hi) = (0.0, MAX_EDGE);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if f(mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some(0.5 * (lo + hi))
}
