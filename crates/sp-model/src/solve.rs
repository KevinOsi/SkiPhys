//! Find the linked turn that holds the chosen speed.
//!
//! A skier on a steady run controls speed with turn shape: finishing further across the hill
//! bleeds more speed. Two unknowns are solved for:
//! - the heading at the edge change, `−c` (how far across the hill turns start and end)
//! - how long the peak edge is held
//!
//! They satisfy two conditions: the turn ends mirrored (`ψ_end = +c`), and with the same speed it
//! started with. An outer loop adjusts the edge-change speed until the turn's *average* speed
//! equals the slider value.
//!
//! Carved turns shed little energy, so on all but gentle slopes pure carving can't hold a
//! moderate speed ([K §VII–VIII]). Then the turn is fixed at the most completed shape allowed
//! (`C_MAX`), and the solver finds how much speed must be scrubbed by skidding the top of each
//! turn instead.

use crate::params::Params;
use crate::turn::{self, Controls, HalfCycle, SimError};

/// Smallest and largest edge-change headings searched (rad from the fall line). The most
/// completed turn finishes straight across the hill (90°), as in Komissarov's simulated runs.
/// Finishing uphill bleeds more speed, but at low speed on steep slopes it stops the skier, and
/// it makes the solution jump as sliders move. **Assumption.**
const C_MIN: f64 = 1.0 * std::f64::consts::PI / 180.0;
pub const C_MAX: f64 = 90.0 * std::f64::consts::PI / 180.0;
const C_SCAN_STEPS: usize = 30;
/// Longest hold considered (s).
const HOLD_MAX: f64 = 30.0;

/// Why no steady linked turn exists for these inputs.
#[derive(Clone, Debug, PartialEq)]
pub enum SolveError {
    InvalidParams(String),
    /// Even the shallowest turns this edge angle allows lose speed: friction and drag beat
    /// gravity.
    TooFlat,
    /// The arc this edge angle carves drops so far that the skier speeds up even when scrubbing
    /// speed hard at the top of the turn: too slow for this turn size on this slope.
    ArcTooBigForSpeed,
    /// The skier stopped.
    Stalled,
    /// The root finder failed to converge (a model bug, not a skiing limit).
    NoConvergence(&'static str),
}

impl SolveError {
    /// Plain-language explanation for the UI.
    pub fn explain(&self) -> String {
        match self {
            SolveError::InvalidParams(m) => format!("Invalid input: {m}."),
            SolveError::TooFlat => "This slope is too gentle to hold this speed: friction and air \
                drag slow you down even in the shallowest turns this edge angle allows. Try less \
                speed, less edge or a steeper slope."
                .into(),
            SolveError::ArcTooBigForSpeed => {
                "Too slow for this arc on this slope: the arc this edge \
                angle carves drops so far that you speed up even if you scrub speed hard at the \
                top of every turn. Slow skiing on steep slopes needs shorter, skidded turns (not \
                modelled yet), or more edge angle for a tighter arc."
                    .into()
            }
            SolveError::Stalled => "The skier comes to a stop with these settings.".into(),
            SolveError::NoConvergence(what) => format!("The solver did not converge ({what})."),
        }
    }
}

impl From<SimError> for SolveError {
    fn from(e: SimError) -> Self {
        match e {
            SimError::Stalled => SolveError::Stalled,
        }
    }
}

/// A steady linked turn.
#[derive(Clone, Debug)]
pub struct Solution {
    /// Recorded positive half-cycle (one turn).
    pub turn: HalfCycle,
    pub controls: Controls,
    /// Speed scrubbed by skidding in each turn (m/s); zero for a pure carve.
    pub skid_speed_loss: f64,
}

impl Solution {
    /// Heading magnitude at each edge change (rad from the fall line).
    pub fn edge_change_heading(&self) -> f64 {
        -self.controls.start_heading
    }
}

/// Solve for the steady turn whose average speed equals `p.speed`.
pub fn solve(p: &Params) -> Result<Solution, SolveError> {
    p.validate().map_err(SolveError::InvalidParams)?;
    // Secant iteration on the edge-change speed: mean(v_start) − target = 0.
    let error_at = |v: f64| -> Result<(f64, Controls), SolveError> {
        let controls = solve_at_start_speed(p, v)?;
        Ok((
            turn::simulate(p, controls, false)?.mean_speed - p.speed,
            controls,
        ))
    };
    let mut v0 = p.speed;
    let (mut e0, mut ctl) = error_at(v0)?;
    let mut v1 = v0 - e0;
    for _ in 0..30 {
        if e0.abs() < 1e-5 {
            let turn = turn::simulate(p, ctl, true)?;
            return Ok(Solution {
                skid_speed_loss: ctl.brake * p.edge_ramp_time,
                turn,
                controls: ctl,
            });
        }
        if v1 <= 0.0 {
            return Err(SolveError::Stalled);
        }
        let (e1, c1) = error_at(v1)?;
        let slope = (e1 - e0) / (v1 - v0);
        let next = if slope.is_finite() && slope.abs() > 1e-6 {
            v1 - e1 / slope
        } else {
            v1 - e1
        };
        (v0, e0, ctl) = (v1, e1, c1);
        v1 = next;
    }
    Err(SolveError::NoConvergence("average speed"))
}

/// Outcome of one trial turn shape.
enum Gain {
    /// The edge ramps alone turn further than this shape allows.
    Overshoot,
    /// The skier stops partway (counts as losing all speed).
    Stalled,
    /// Speed gained over the turn (m/s), with the controls that produced it.
    Value(f64, Controls),
}

impl Gain {
    /// Numeric value for root finding: stalls count as losing all speed, overshoots are invalid.
    fn number(&self, v_start: f64) -> f64 {
        match self {
            Gain::Overshoot => f64::NAN,
            Gain::Stalled => -v_start,
            Gain::Value(g, _) => *g,
        }
    }
}

/// Mirrored turn starting at heading `−c` with skid braking `brake`; how much speed it gains.
fn gain(p: &Params, v_start: f64, c: f64, brake: f64) -> Result<Gain, SolveError> {
    let ctl = Controls {
        start_heading: -c,
        start_speed: v_start,
        hold: 0.0,
        brake,
    };
    let hold = match hold_for_mirror(p, ctl) {
        Ok(Some(h)) => h,
        Ok(None) => return Ok(Gain::Overshoot),
        Err(SolveError::Stalled) => return Ok(Gain::Stalled),
        Err(e) => return Err(e),
    };
    let ctl = Controls { hold, ..ctl };
    match turn::simulate(p, ctl, false) {
        Ok(t) => Ok(Gain::Value(t.end.speed - v_start, ctl)),
        Err(SimError::Stalled) => Ok(Gain::Stalled),
    }
}

/// For a given edge-change speed, find controls so the turn is mirrored and speed repeats.
fn solve_at_start_speed(p: &Params, v_start: f64) -> Result<Controls, SolveError> {
    let value = |c: f64, b: f64| {
        gain(p, v_start, c, b)
            .map(|g| g.number(v_start))
            .unwrap_or(f64::NAN)
    };
    let controls_at = |c: f64, b: f64| match gain(p, v_start, c, b)? {
        Gain::Value(_, ctl) => Ok(ctl),
        _ => Err(SolveError::NoConvergence("turn at the solution")),
    };

    // Pure carving: speed gain falls as turns finish further across the hill. Scan for the
    // change from gaining (+) to losing (−) speed. A turn finished uphill can stop the skier
    // outright; past that point no pure carve exists, so the scan ends there.
    let mut prev: Option<(f64, f64)> = None;
    for i in 0..=C_SCAN_STEPS {
        let c = C_MIN + (C_MAX - C_MIN) * i as f64 / C_SCAN_STEPS as f64;
        let g = match gain(p, v_start, c, 0.0)? {
            Gain::Overshoot => continue,
            Gain::Stalled => break,
            Gain::Value(g, _) => g,
        };
        match prev {
            None if g < 0.0 => return Err(SolveError::TooFlat),
            Some((c0, g0)) if g <= 0.0 => {
                let c = illinois(|c| value(c, 0.0), (c0, g0), (c, g), 1e-9)
                    .ok_or(SolveError::NoConvergence("edge-change heading"))?;
                return controls_at(c, 0.0);
            }
            _ => prev = Some((c, g)),
        }
    }
    let Some((c_last, _)) = prev else {
        return Err(SolveError::NoConvergence(
            "no turn shape fits this edge angle",
        ));
    };

    // Still gaining speed at the most completed turn that doesn't stop the skier: scrub the
    // excess by skidding the top of the turn. Stalls count as losing all speed, so the bracket
    // closes; if the root sits on a stall, try a slightly less completed turn.
    let step = 5f64.to_radians();
    let mut c = c_last;
    while c > 45f64.to_radians() {
        if let Some(ctl) = braking_at(p, v_start, c, &value)? {
            return Ok(ctl);
        }
        c -= step;
    }
    Err(SolveError::ArcTooBigForSpeed)
}

/// Skid braking that holds speed for a turn shape `c`, or `None` if that shape stalls.
fn braking_at(
    p: &Params,
    v_start: f64,
    c: f64,
    value: &impl Fn(f64, f64) -> f64,
) -> Result<Option<Controls>, SolveError> {
    let g0 = value(c, 0.0);
    if g0.is_nan() || g0 <= 0.0 {
        return Ok(None);
    }
    let mut hi = 1.0;
    let g_hi = loop {
        let g = value(c, hi);
        if g <= 0.0 {
            break g.min(-f64::EPSILON);
        }
        if !(g.is_finite() && hi < 64.0) {
            return Ok(None);
        }
        hi *= 2.0;
    };
    let Some(brake) = illinois(|b| value(c, b), (0.0, g0), (hi, g_hi), 1e-9) else {
        return Ok(None);
    };
    Ok(match gain(p, v_start, c, brake)? {
        Gain::Value(g, ctl) if g.abs() < 1e-6 => Some(ctl),
        _ => None,
    })
}

/// Hold time that makes the turn end mirrored (`ψ_end = −ψ_start`). `None` when the edge ramps
/// alone already turn further than that (the turn can't be this short at this edge angle).
fn hold_for_mirror(p: &Params, ctl: Controls) -> Result<Option<f64>, SolveError> {
    let target = -ctl.start_heading;
    let miss = |hold: f64| -> Result<f64, SolveError> {
        Ok(turn::simulate(p, Controls { hold, ..ctl }, false)?
            .end
            .heading
            - target)
    };
    let m0 = miss(0.0)?;
    if m0 > 0.0 {
        return Ok(None);
    }
    if m0 == 0.0 {
        return Ok(Some(0.0));
    }
    let mut hi = 0.25;
    let mut m_hi = miss(hi)?;
    while m_hi < 0.0 {
        if hi >= HOLD_MAX {
            return Err(SolveError::NoConvergence("hold bracket"));
        }
        hi *= 2.0;
        m_hi = miss(hi)?;
    }
    illinois(
        |h| miss(h).unwrap_or(f64::NAN),
        (0.0, m0),
        (hi, m_hi),
        1e-10,
    )
    .map(Some)
    .ok_or(SolveError::NoConvergence("hold"))
}

/// Illinois-modified regula falsi on a bracket `[a, b]` with `f(a)` and `f(b)` of opposite sign.
fn illinois(
    f: impl Fn(f64) -> f64,
    (mut a, mut fa): (f64, f64),
    (mut b, mut fb): (f64, f64),
    tol: f64,
) -> Option<f64> {
    let mut side = 0;
    for _ in 0..100 {
        let c = (a * fb - b * fa) / (fb - fa);
        let fc = f(c);
        if !fc.is_finite() {
            return None;
        }
        if fc.abs() < tol || (b - a).abs() < tol {
            return Some(c);
        }
        if fc * fb > 0.0 {
            b = c;
            fb = fc;
            if side == -1 {
                fa *= 0.5;
            }
            side = -1;
        } else {
            a = c;
            fa = fc;
            if side == 1 {
                fb *= 0.5;
            }
            side = 1;
        }
    }
    None
}
