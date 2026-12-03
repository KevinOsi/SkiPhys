//! One half-cycle: from one edge change to the next, turning toward `+n` (positive curvature).
//!
//! The edge angle follows a fixed schedule:
//! 1. roll up from flat to the peak over `edge_ramp_time` (the **initiation**)
//! 2. hold the peak for `hold` seconds (**shaping**, then **finish** after the fall line)
//! 3. roll back to flat over `edge_ramp_time` (the **transition**)
//!
//! The solver in `solve.rs` picks `hold` and the starting heading so the turns link up.

use crate::params::Params;
use crate::physics::{self, smoothstep, Resistance};

/// Below this speed the skier has stopped and the run is abandoned (m/s).
const STALL_SPEED: f64 = 0.5;

/// The arc counts as limited by the edge angle when it opens up by more than this fraction.
const EDGE_LIMIT_TOLERANCE: f64 = 0.01;

/// Coaching-style phase of the turn (PSIA/USSS terms; see `docs/research/coaching-frameworks.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Phase {
    /// Edges rolling from flat to the peak angle.
    Initiation,
    /// Peak edge held, above the fall line.
    Shaping,
    /// Peak edge held, past the fall line.
    Finish,
    /// Edges rolling back to flat ahead of the next turn.
    Transition,
}

impl Phase {
    /// Name used in CSV output and the UI.
    pub fn name(self) -> &'static str {
        match self {
            Phase::Initiation => "initiation",
            Phase::Shaping => "shaping",
            Phase::Finish => "finish",
            Phase::Transition => "transition",
        }
    }
}

/// The integrated state.
#[derive(Clone, Copy, Debug)]
pub struct State {
    /// Time since the half-cycle began (s).
    pub t: f64,
    /// Ski position across the slope (m).
    pub x: f64,
    /// Ski position down the fall line (m).
    pub y: f64,
    /// Heading ψ from the fall line (rad).
    pub heading: f64,
    /// Speed (m/s).
    pub speed: f64,
}

/// Everything derived at one instant, in the frame of the half-cycle (positive turn).
#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub t: f64,
    pub x: f64,
    pub y: f64,
    pub heading: f64,
    pub speed: f64,
    /// Edge angle Ψ (rad).
    pub edge: f64,
    /// Path curvature (1/m).
    pub curvature: f64,
    /// Lean Φ needed for balance (rad).
    pub lean: f64,
    /// Ψ − Φ in the direction of the turn: positive is a safety margin against sliding sideways
    /// ([K §III.2, §IX]). Never negative here, because the arc opens up instead.
    pub angulation: f64,
    /// Curvature of the full sidecut arc at this edge angle (1/m).
    pub sidecut_curvature: f64,
    /// Felt load in body weights.
    pub g_load: f64,
    /// Total snow reaction (N).
    pub snow_force: f64,
    /// Friction force along the track (N).
    pub friction_force: f64,
    /// Air drag (N).
    pub drag_force: f64,
    /// Rate of speed change (m/s²).
    pub accel_along: f64,
    /// Centre of mass relative to the ski position, slope frame (m).
    pub com_offset: [f64; 3],
    pub phase: Phase,
    /// The edge angle is too low for this speed: the arc opens up wider than the sidecut arc
    /// (a real ski would also start to skid). Only flagged while the peak edge is held (shaping
    /// and finish): in the initiation and transition the edge is still building or releasing.
    pub edge_limited: bool,
    /// Edge angle a stacked skier would need here to carve cleanly at this speed and heading
    /// (rad); NaN when no edge is enough.
    pub edge_needed: f64,
    /// Extra deceleration from skidding the top of the turn to control speed (m/s²).
    pub skid_brake: f64,
}

/// The fixed edge-angle schedule of one half-cycle.
#[derive(Clone, Copy, Debug)]
pub struct EdgeSchedule {
    pub peak: f64,
    pub ramp: f64,
    pub hold: f64,
}

impl EdgeSchedule {
    pub fn duration(&self) -> f64 {
        2.0 * self.ramp + self.hold
    }

    pub fn edge(&self, t: f64) -> f64 {
        if t < self.ramp {
            self.peak * smoothstep(t / self.ramp)
        } else if t < self.ramp + self.hold {
            self.peak
        } else {
            self.peak * (1.0 - smoothstep((t - self.ramp - self.hold) / self.ramp))
        }
    }

    fn phase(&self, t: f64, heading: f64) -> Phase {
        if t < self.ramp {
            Phase::Initiation
        } else if t >= self.ramp + self.hold {
            Phase::Transition
        } else if heading < 0.0 {
            Phase::Shaping
        } else {
            Phase::Finish
        }
    }
}

/// Why a half-cycle couldn't be integrated.
#[derive(Clone, Debug, PartialEq)]
pub enum SimError {
    /// Speed fell to nothing before the turn ended.
    Stalled,
}

/// Result of integrating one half-cycle.
#[derive(Clone, Debug)]
pub struct HalfCycle {
    pub start: State,
    pub end: State,
    pub schedule: EdgeSchedule,
    /// Heading when the edges start to release (rad).
    pub release_heading: f64,
    /// Time-averaged speed (m/s).
    pub mean_speed: f64,
    /// Recorded samples (empty unless requested).
    pub samples: Vec<Sample>,
}

/// What the solver controls in one half-cycle.
#[derive(Clone, Copy, Debug)]
pub struct Controls {
    /// Heading at the edge change that starts the turn (rad, negative for a `+n` turn).
    pub start_heading: f64,
    /// Speed at that edge change (m/s).
    pub start_speed: f64,
    /// How long the peak edge is held (s).
    pub hold: f64,
    /// Deceleration from skidding (brushing) the top of the turn during initiation (m/s²).
    /// Zero for a pure carve. **Assumption**: the speed control is placed in the initiation,
    /// where coaches describe a "redirect" (USSS L100 p. 34).
    pub brake: f64,
}

/// Fixed inputs of the right-hand side.
#[derive(Clone, Copy)]
struct Rhs {
    slope: f64,
    sidecut: f64,
    resistance: Resistance,
    schedule: EdgeSchedule,
    brake: f64,
}

impl Rhs {
    /// d/dt of (x, y, heading, speed).
    fn eval(&self, t: f64, s: [f64; 4]) -> [f64; 4] {
        let [_, _, heading, v] = s;
        let edge = self.schedule.edge(t);
        let kappa = physics::carved_curvature(edge, self.sidecut, v, self.slope, heading);
        let lean = physics::balance_lean(v, kappa, self.slope, heading);
        let dv =
            physics::speed_rate(v, self.slope, heading, lean, self.resistance) - self.brake_at(t);
        [v * heading.sin(), v * heading.cos(), v * kappa, dv]
    }

    fn brake_at(&self, t: f64) -> f64 {
        if t < self.schedule.ramp {
            self.brake
        } else {
            0.0
        }
    }
}

/// Integrate one positive half-cycle under the given controls. Set `record` to keep every sample.
pub fn simulate(p: &Params, c: Controls, record: bool) -> Result<HalfCycle, SimError> {
    let Controls {
        start_heading,
        start_speed,
        hold,
        brake,
    } = c;
    let schedule = EdgeSchedule {
        peak: p.peak_edge,
        ramp: p.edge_ramp_time,
        hold: hold.max(0.0),
    };
    let rhs = Rhs {
        slope: p.slope,
        sidecut: p.sidecut_radius,
        resistance: p.resistance(),
        schedule,
        brake,
    };
    let duration = schedule.duration();
    let steps = (duration / p.step).ceil().max(1.0) as usize;
    let dt = duration / steps as f64;
    let release_t = schedule.ramp + schedule.hold;

    let start = State {
        t: 0.0,
        x: 0.0,
        y: 0.0,
        heading: start_heading,
        speed: start_speed,
    };
    let mut s = [0.0, 0.0, start_heading, start_speed];
    let mut t = 0.0;
    let mut speed_integral = 0.0;
    let mut release_heading = f64::NAN;
    let mut samples = Vec::with_capacity(if record { steps + 1 } else { 0 });
    if record {
        samples.push(sample(p, &rhs, t, s));
    }

    for _ in 0..steps {
        let k1 = rhs.eval(t, s);
        let k2 = rhs.eval(t + 0.5 * dt, add(s, k1, 0.5 * dt));
        let k3 = rhs.eval(t + 0.5 * dt, add(s, k2, 0.5 * dt));
        let k4 = rhs.eval(t + dt, add(s, k3, dt));
        let next: [f64; 4] =
            std::array::from_fn(|i| s[i] + dt / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]));

        if release_heading.is_nan() && t + dt >= release_t {
            let f = ((release_t - t) / dt).clamp(0.0, 1.0);
            release_heading = s[2] + f * (next[2] - s[2]);
        }
        speed_integral += 0.5 * (s[3] + next[3]) * dt;
        s = next;
        t += dt;
        if s[3] < STALL_SPEED {
            return Err(SimError::Stalled);
        }
        if record {
            samples.push(sample(p, &rhs, t, s));
        }
    }

    Ok(HalfCycle {
        start,
        end: State {
            t,
            x: s[0],
            y: s[1],
            heading: s[2],
            speed: s[3],
        },
        schedule,
        release_heading,
        mean_speed: speed_integral / duration,
        samples,
    })
}

fn add(s: [f64; 4], k: [f64; 4], h: f64) -> [f64; 4] {
    std::array::from_fn(|i| s[i] + h * k[i])
}

fn sample(p: &Params, rhs: &Rhs, t: f64, s: [f64; 4]) -> Sample {
    let [x, y, heading, v] = s;
    let edge = rhs.schedule.edge(t);
    let kappa = physics::carved_curvature(edge, p.sidecut_radius, v, p.slope, heading);
    let sidecut_kappa = if edge > 0.0 {
        physics::sidecut_curvature(edge, p.sidecut_radius)
    } else {
        0.0
    };
    let lean = physics::balance_lean(v, kappa, p.slope, heading);
    let g_load = physics::g_load(p.slope, lean);
    let weight = p.mass * physics::G;
    let phase = rhs.schedule.phase(t, heading);
    let angulation = edge - lean;
    Sample {
        t,
        x,
        y,
        heading,
        speed: v,
        edge,
        curvature: kappa,
        lean,
        angulation,
        sidecut_curvature: sidecut_kappa,
        g_load,
        snow_force: g_load * weight,
        friction_force: p.mu * g_load * weight,
        drag_force: p.inv_aero_length() * v * v * p.mass,
        accel_along: physics::speed_rate(v, p.slope, heading, lean, rhs.resistance)
            - rhs.brake_at(t),
        com_offset: physics::com_offset(p.com_height, heading, lean),
        phase,
        edge_limited: matches!(phase, Phase::Shaping | Phase::Finish)
            && kappa < (1.0 - EDGE_LIMIT_TOLERANCE) * sidecut_kappa,
        skid_brake: rhs.brake_at(t),
        edge_needed: physics::pure_carve_edge(v, p.sidecut_radius, p.slope, heading)
            .unwrap_or(f64::NAN),
    }
}
