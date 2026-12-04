//! The solved run, slider values, playback clock, and the mapping from slope frame to world.

use bevy::prelude::*;
use sp_model::posture::{self, Body, Pose, Rules, TurnContext};
use sp_model::run::RunSample;
use sp_model::turn::Sample;
use sp_model::{deg, simulate_run, Params, Run};

/// Turns simulated; the loop plays turns `LOOP_FIRST..LOOP_FIRST + 2` so tracks extend both ways.
pub const TURNS: usize = 6;
pub const LOOP_FIRST: usize = 2;

/// Slider values as the user sees them.
#[derive(Clone, Copy, PartialEq)]
pub struct Inputs {
    pub speed_kmh: f64,
    pub slope_deg: f64,
    pub sidecut_m: f64,
    pub edge_deg: f64,
}

impl Default for Inputs {
    fn default() -> Self {
        let p = Params::default();
        Self {
            speed_kmh: p.speed * 3.6,
            slope_deg: p.slope.to_degrees(),
            sidecut_m: p.sidecut_radius,
            edge_deg: p.peak_edge.to_degrees(),
        }
    }
}

impl Inputs {
    pub fn params(&self) -> Params {
        Params {
            speed: self.speed_kmh / 3.6,
            slope: deg(self.slope_deg),
            sidecut_radius: self.sidecut_m,
            peak_edge: deg(self.edge_deg),
            ..Params::default()
        }
    }
}

/// The model the viewer is showing.
#[derive(Resource)]
pub struct Model {
    pub inputs: Inputs,
    /// Inputs of the run on display (sliders may have moved since).
    pub shown: Inputs,
    pub run: Run,
    /// Message when the latest inputs had no solution (the previous run stays on screen).
    pub error: Option<String>,
    /// First sample index and length of the looped pair of turns.
    pub loop_start: usize,
    pub loop_len: usize,
    /// Slope-frame position mapped to the world origin.
    pub origin: [f64; 3],
    pub body: Body,
    pub rules: Rules,
    /// Where the phases fall in the solved turn (for the posture profiles).
    pub ctx: TurnContext,
    /// Bumped on every new run so scene systems can rebuild.
    pub generation: u32,
}

impl Model {
    pub fn new() -> Self {
        let inputs = Inputs::default();
        let run = simulate_run(&inputs.params(), TURNS).expect("default inputs solve");
        let run_for_ctx = run.clone();
        let mut m = Self {
            inputs,
            shown: inputs,
            run,
            error: None,
            loop_start: 0,
            loop_len: 0,
            origin: [0.0; 3],
            body: Body::default(),
            rules: Rules::default(),
            ctx: TurnContext::from_run(&run_for_ctx),
            generation: 0,
        };
        m.index_loop();
        m
    }

    /// Solve for the current slider values. Keeps the old run if there is no solution.
    pub fn resolve(&mut self) {
        match simulate_run(&self.inputs.params(), TURNS) {
            Ok(run) => {
                self.ctx = TurnContext::from_run(&run);
                self.run = run;
                self.shown = self.inputs;
                self.error = None;
                self.index_loop();
                self.generation += 1;
            }
            Err(e) => self.error = Some(e.explain()),
        }
    }

    fn index_loop(&mut self) {
        let s = &self.run.samples;
        self.loop_start = s.iter().position(|r| r.turn == LOOP_FIRST).unwrap_or(0);
        let end = s
            .iter()
            .position(|r| r.turn == LOOP_FIRST + 2)
            .unwrap_or(s.len());
        self.loop_len = end - self.loop_start;
        self.origin = s[self.loop_start].ski;
    }

    /// Duration of the looped pair of turns (s).
    pub fn loop_duration(&self) -> f64 {
        2.0 * self.run.summary.turn_duration
    }

    pub fn slope(&self) -> f64 {
        self.run.params.slope
    }

    /// Slope frame (x across, y down the fall line, z out of the snow) → world (Y up, downhill
    /// toward +Z), relative to the loop start.
    pub fn to_world(&self, p: [f64; 3]) -> Vec3 {
        let a = self.slope();
        let (x, y, z) = (
            p[0] - self.origin[0],
            p[1] - self.origin[1],
            p[2] - self.origin[2],
        );
        Vec3::new(
            (-x) as f32,
            (-y * a.sin() + z * a.cos()) as f32,
            (y * a.cos() + z * a.sin()) as f32,
        )
    }

    /// A direction (no origin shift) from slope frame to world.
    pub fn dir_to_world(&self, d: [f64; 3]) -> Vec3 {
        let a = self.slope();
        Vec3::new(
            (-d[0]) as f32,
            (-d[1] * a.sin() + d[2] * a.cos()) as f32,
            (d[1] * a.cos() + d[2] * a.sin()) as f32,
        )
    }

    /// Run sample at time `t` into the loop, interpolated between stored samples.
    pub fn sample_at(&self, t: f64) -> RunSample {
        let s = &self.run.samples[self.loop_start..self.loop_start + self.loop_len];
        let t0 = s[0].t;
        let t = t0 + t.rem_euclid(self.loop_duration());
        let i = s.partition_point(|r| r.t <= t).clamp(1, s.len() - 1);
        let (a, b) = (&s[i - 1], &s[i]);
        let f = if b.t > a.t {
            ((t - a.t) / (b.t - a.t)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        lerp_sample(a, b, f)
    }

    /// Absolute sample index range of the loop.
    pub fn loop_samples(&self) -> &[RunSample] {
        &self.run.samples[self.loop_start..self.loop_start + self.loop_len]
    }

    /// Outside-ski share of the load at a sample (cheap: no posture solve).
    pub fn outside_share(&self, r: &RunSample) -> f64 {
        posture::outside_share(r, &self.ctx, &self.rules)
    }

    pub fn pose(&self, r: &RunSample) -> Pose {
        posture::pose(r, &self.ctx, &self.body, &self.rules, self.run.params.mass)
    }
}

fn mix(a: f64, b: f64, f: f64) -> f64 {
    a + (b - a) * f
}

fn mix3(a: [f64; 3], b: [f64; 3], f: f64) -> [f64; 3] {
    [mix(a[0], b[0], f), mix(a[1], b[1], f), mix(a[2], b[2], f)]
}

fn lerp_sample(a: &RunSample, b: &RunSample, f: f64) -> RunSample {
    let (x, y) = (&a.s, &b.s);
    let near = if f < 0.5 { x } else { y };
    RunSample {
        t: mix(a.t, b.t, f),
        turn: if f < 0.5 { a.turn } else { b.turn },
        // Progress wraps from 1 to 0 at the edge change: don't interpolate across the wrap.
        progress: if b.progress >= a.progress {
            mix(a.progress, b.progress, f)
        } else if f < 0.5 {
            a.progress
        } else {
            b.progress
        },
        ski: mix3(a.ski, b.ski, f),
        com: mix3(a.com, b.com, f),
        s: Sample {
            t: mix(x.t, y.t, f),
            x: mix(x.x, y.x, f),
            y: mix(x.y, y.y, f),
            heading: mix(x.heading, y.heading, f),
            speed: mix(x.speed, y.speed, f),
            edge: mix(x.edge, y.edge, f),
            curvature: mix(x.curvature, y.curvature, f),
            lean: mix(x.lean, y.lean, f),
            angulation: mix(x.angulation, y.angulation, f),
            sidecut_curvature: mix(x.sidecut_curvature, y.sidecut_curvature, f),
            g_load: mix(x.g_load, y.g_load, f),
            snow_force: mix(x.snow_force, y.snow_force, f),
            friction_force: mix(x.friction_force, y.friction_force, f),
            drag_force: mix(x.drag_force, y.drag_force, f),
            accel_along: mix(x.accel_along, y.accel_along, f),
            com_offset: mix3(x.com_offset, y.com_offset, f),
            phase: near.phase,
            edge_limited: near.edge_limited,
            skid_brake: mix(x.skid_brake, y.skid_brake, f),
            edge_needed: mix(x.edge_needed, y.edge_needed, f),
        },
    }
}

/// Playback clock.
#[derive(Resource)]
pub struct Playback {
    /// Time into the loop (s).
    pub t: f64,
    pub playing: bool,
    /// Playback rate (1 = real time).
    pub rate: f64,
    /// Optional A–B loop as fractions of the loop duration.
    pub ab: Option<(f64, f64)>,
    /// Pending A marker while choosing B.
    pub a_mark: Option<f64>,
}

impl Default for Playback {
    fn default() -> Self {
        Self {
            t: 0.0,
            playing: true,
            rate: 1.0,
            ab: None,
            a_mark: None,
        }
    }
}

pub fn advance_clock(time: Res<Time>, model: Res<Model>, mut pb: ResMut<Playback>) {
    if !pb.playing {
        return;
    }
    let dur = model.loop_duration();
    pb.t += time.delta_secs_f64() * pb.rate;
    match pb.ab {
        Some((a, b)) if b > a => {
            let (ta, tb) = (a * dur, b * dur);
            if pb.t < ta || pb.t >= tb {
                pb.t = ta + (pb.t - ta).rem_euclid(tb - ta);
            }
        }
        _ => pb.t = pb.t.rem_euclid(dur),
    }
}
