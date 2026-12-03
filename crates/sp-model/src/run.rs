//! A run of linked turns built from the solved turn, plus the summary and warnings the UI shows.

use std::collections::HashMap;

use crate::params::Params;
use crate::physics;
use crate::solve::{self, Solution, SolveError};
use crate::turn::{Phase, Sample};

/// One instant of a linked run, in the slope frame. Signs follow the turn direction.
#[derive(Clone, Copy, Debug)]
pub struct RunSample {
    /// Time from the start of the run (s).
    pub t: f64,
    /// Which turn (0, 1, 2…); even turns go one way, odd turns the other.
    pub turn: usize,
    /// Progress through this turn, 0..1.
    pub progress: f64,
    /// Ski position (centre between the feet) and centre of mass, slope frame (m).
    pub ski: [f64; 3],
    pub com: [f64; 3],
    /// The turn sample with angles signed for this turn's direction.
    pub s: Sample,
}

/// Something about the chosen inputs the skier should know.
#[derive(Clone, Debug, PartialEq)]
pub enum Warning {
    /// Pure carving can't hold this speed on this slope, even finishing turns across the hill: the turn
    /// must be skidded at the top to scrub this much speed (m/s per turn).
    NeedsSkidding { speed_scrubbed: f64 },
    /// Average speed above √(g R_sc cos α): no balanced pure carve without angulation.
    AboveCarvingSpeedLimit { limit: f64 },
    /// Part of the turn (outside the transition) needs more lean than the edge angle allows:
    /// the arc opens up wider than the ski's sidecut arc there (a real ski would also skid).
    EdgeLimited {
        /// Share of the turn affected.
        fraction: f64,
        /// Largest shortfall of edge angle against the edge needed (rad); `None` where no edge
        /// angle up to 85° would be enough.
        shortfall: Option<f64>,
        /// Heading where the shortfall is largest (rad, positive = past the fall line).
        at_heading: f64,
    },
    /// Lean beyond about 70° (≈ 3 g), the practical maximum quoted in [K §III.C].
    BeyondPracticalLean { max_lean: f64 },
    /// Lean beyond about 81°, where the snow platform shears ([K eq. 39] example values).
    BeyondSnowStrength { max_lean: f64 },
}

impl Warning {
    pub fn explain(&self) -> String {
        match self {
            Warning::NeedsSkidding { speed_scrubbed } => format!(
                "To hold this speed on this slope, about {:.1} km/h per turn has to be scrubbed by \
                 skidding the top of the turn: purely carved turns, even finished right across \
                 the hill, keep speeding up (Komissarov 2018 finds pure carving holds speed only \
                 on gentle slopes).",
                speed_scrubbed * 3.6
            ),
            Warning::AboveCarvingSpeedLimit { limit } => format!(
                "Faster than this ski can carve cleanly without angulation (limit about {:.1} m/s, \
                 {:.0} km/h). A longer-radius ski raises the limit.",
                limit,
                limit * 3.6
            ),
            Warning::EdgeLimited {
                fraction,
                shortfall,
                at_heading,
            } => format!(
                "Not enough edge for this speed in {:.0}% of the turn ({} at {:.0}° {} the fall \
                 line). There the arc opens up wider than the ski's sidecut arc, and a real ski \
                 would start to skid. Add edge angle or slow down.",
                fraction * 100.0,
                match shortfall {
                    Some(d) => format!("up to {:.0}° short", d.to_degrees()),
                    None => "no edge angle is enough".to_string(),
                },
                at_heading.abs().to_degrees(),
                if *at_heading >= 0.0 { "past" } else { "before" }
            ),
            Warning::BeyondPracticalLean { max_lean } => format!(
                "Peak lean {:.0}° is beyond the roughly 70° (3 g) that top athletes sustain.",
                max_lean.to_degrees()
            ),
            Warning::BeyondSnowStrength { max_lean } => format!(
                "Peak lean {:.0}° is beyond what typical hard snow can hold (about 81°).",
                max_lean.to_degrees()
            ),
        }
    }
}

/// Headline numbers for one steady turn.
#[derive(Clone, Debug)]
pub struct Summary {
    pub mean_speed: f64,
    /// Speed at the edge change (m/s).
    pub edge_change_speed: f64,
    /// Heading at the edge change, from the fall line (rad).
    pub edge_change_heading: f64,
    /// Heading when the edges start to release (rad).
    pub release_heading: f64,
    /// Speed scrubbed per turn by skidding the top of the turn (m/s); zero for a pure carve.
    pub skid_speed_loss: f64,
    /// One turn (edge change to edge change).
    pub turn_duration: f64,
    pub turn_track_length: f64,
    pub turn_drop_along_fall_line: f64,
    pub turn_width: f64,
    pub min_radius: f64,
    pub peak_g: f64,
    /// Heading at peak load (rad); positive means after the fall line.
    pub peak_g_heading: f64,
    pub peak_lean: f64,
    /// Smallest angulation margin while the peak edge is held (rad).
    pub min_angulation: f64,
    pub phase_share: Vec<(Phase, f64)>,
    pub carving_speed_limit: f64,
    /// Edge a stacked skier needs at the fall line at the mean speed (rad), if possible at all.
    pub pure_carve_edge_at_fall_line: Option<f64>,
    pub warnings: Vec<Warning>,
}

/// The solved model output.
#[derive(Clone, Debug)]
pub struct Run {
    pub params: Params,
    pub solution: Solution,
    pub samples: Vec<RunSample>,
    pub summary: Summary,
}

/// Solve the steady turn and lay out `turns` linked turns.
pub fn simulate_run(p: &Params, turns: usize) -> Result<Run, SolveError> {
    let solution = solve::solve(p)?;
    let half = &solution.turn;
    let duration = half.end.t;
    let mut samples = Vec::with_capacity(half.samples.len() * turns.max(1));
    let mut origin = [0.0, 0.0];
    for k in 0..turns.max(1) {
        let sign = if k % 2 == 0 { 1.0 } else { -1.0 };
        let last = k + 1 == turns.max(1);
        let n = if last {
            half.samples.len()
        } else {
            half.samples.len() - 1
        };
        for s in &half.samples[..n] {
            let mut m = *s;
            m.x = origin[0] + sign * s.x;
            m.heading *= sign;
            m.edge *= sign;
            m.curvature *= sign;
            m.lean *= sign;
            m.edge_needed *= sign;
            m.com_offset[0] *= sign;
            let ski = [m.x, origin[1] + s.y, 0.0];
            samples.push(RunSample {
                t: k as f64 * duration + s.t,
                turn: k,
                progress: s.t / duration,
                ski,
                com: [
                    ski[0] + m.com_offset[0],
                    ski[1] + m.com_offset[1],
                    m.com_offset[2],
                ],
                s: Sample { y: ski[1], ..m },
            });
        }
        origin = [origin[0] + sign * half.end.x, origin[1] + half.end.y];
    }
    let summary = summarise(p, &solution);
    Ok(Run {
        params: p.clone(),
        solution,
        samples,
        summary,
    })
}

fn summarise(p: &Params, sol: &Solution) -> Summary {
    let half = &sol.turn;
    let s = &half.samples;
    let dt_of = |i: usize| {
        if i + 1 < s.len() {
            s[i + 1].t - s[i].t
        } else {
            0.0
        }
    };
    let duration = half.end.t;

    let mut track = 0.0;
    let mut phase_time: HashMap<Phase, f64> = HashMap::new();
    let mut limited_time = 0.0;
    for (i, x) in s.iter().enumerate() {
        let dt = dt_of(i);
        track += x.speed * dt;
        *phase_time.entry(x.phase).or_default() += dt;
        if x.edge_limited {
            limited_time += dt;
        }
    }
    let peak = s
        .iter()
        .max_by(|a, b| a.g_load.total_cmp(&b.g_load))
        .expect("samples");
    let peak_lean = s.iter().map(|x| x.lean.abs()).fold(0.0, f64::max);
    let min_radius = s
        .iter()
        .filter(|x| x.curvature.abs() > 1e-9)
        .map(|x| 1.0 / x.curvature.abs())
        .fold(f64::INFINITY, f64::min);
    let min_angulation = s
        .iter()
        .filter(|x| matches!(x.phase, Phase::Shaping | Phase::Finish))
        .map(|x| x.angulation.max(0.0))
        .fold(f64::INFINITY, f64::min);
    let xs = s.iter().map(|x| x.x);
    let width = xs.clone().fold(f64::NEG_INFINITY, f64::max) - xs.fold(f64::INFINITY, f64::min);

    let limit = physics::carving_speed_limit(p.sidecut_radius, p.slope);
    let mut warnings = Vec::new();
    if sol.skid_speed_loss > 0.0 {
        warnings.push(Warning::NeedsSkidding {
            speed_scrubbed: sol.skid_speed_loss,
        });
    }
    if half.mean_speed > limit {
        warnings.push(Warning::AboveCarvingSpeedLimit { limit });
    }
    if limited_time > 0.0 {
        // NaN edge_needed (no edge is enough) sorts as the worst case.
        let short = |x: &Sample| {
            if x.edge_needed.is_nan() {
                f64::INFINITY
            } else {
                x.edge_needed - x.edge
            }
        };
        let worst = s
            .iter()
            .filter(|x| x.edge_limited)
            .max_by(|a, b| short(a).total_cmp(&short(b)))
            .expect("edge-limited samples");
        warnings.push(Warning::EdgeLimited {
            fraction: limited_time / duration,
            shortfall: short(worst).is_finite().then(|| short(worst)),
            at_heading: worst.heading,
        });
    }
    if peak_lean > 81f64.to_radians() {
        warnings.push(Warning::BeyondSnowStrength {
            max_lean: peak_lean,
        });
    } else if peak_lean > 70f64.to_radians() {
        warnings.push(Warning::BeyondPracticalLean {
            max_lean: peak_lean,
        });
    }

    let order = [
        Phase::Initiation,
        Phase::Shaping,
        Phase::Finish,
        Phase::Transition,
    ];
    Summary {
        mean_speed: half.mean_speed,
        edge_change_speed: half.start.speed,
        edge_change_heading: sol.edge_change_heading(),
        release_heading: half.release_heading,
        skid_speed_loss: sol.skid_speed_loss,
        turn_duration: duration,
        turn_track_length: track,
        turn_drop_along_fall_line: half.end.y,
        turn_width: width,
        min_radius,
        peak_g: peak.g_load,
        peak_g_heading: peak.heading,
        peak_lean,
        min_angulation,
        phase_share: order
            .iter()
            .map(|ph| (*ph, phase_time.get(ph).copied().unwrap_or(0.0) / duration))
            .collect(),
        carving_speed_limit: limit,
        pure_carve_edge_at_fall_line: physics::pure_carve_edge_at_fall_line(
            half.mean_speed,
            p.sidecut_radius,
            p.slope,
        ),
        warnings,
    }
}
