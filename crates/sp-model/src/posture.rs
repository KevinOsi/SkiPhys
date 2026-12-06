//! Posture v2: joint positions of a simplified skier for one instant of a turn.
//!
//! Spec and sources: `docs/research/body-mechanics.md` §9.
//!
//! - **The load point.** The snow's push acts at a point between the feet, weighted toward the
//!   outside ski: 50% at the edge change, rising to about 75% after the fall line (Falda-Buscaiot
//!   2017; Gao 2024; Heinrich 2022). The centre of mass (CoM) must lie on the physics lean line
//!   *from that point*. Without this the skier banks in on both feet.
//! - **The body is built up from the outside foot.**
//!   - The shank follows the ski's edge angle (the boot holds it).
//!   - Above it, the knee, hip and spine break sideways by the angles Kim 2020 measured for
//!     carving, by turn phase. Counter-rotation of the pelvis and trunk also follows Kim 2020.
//!   - The outside knee flexes as Zorko 2015 measured: crunched at the edge change, extending
//!     through initiation, flexing into the finish.
//! - **Two corrections are solved:**
//!   - an extra angulation (70% at the hip, 30% at the knee: Yoon 2017 / LeMaster prefer hip
//!     angulation) puts the CoM exactly on the lean line from the load point
//!   - the ankle bend puts the CoM at the measured fore/aft position over the outside foot
//!     (Spörri 2012, scaled)
//! - **The inside leg** is whatever keeps the inside ski on the snow (two-bone IK), so it folds
//!   up on its own: "long outside leg, short inside leg" (Fasel 2017; Alhammoud 2020).
//!
//! Angles in this module are worked in the *turn frame*: positive tilts lean toward the inside of
//! the current turn. Positions are in the slope frame relative to the point on the snow midway
//! between the feet. Foot/leg index 0 is on the `+n` side, 1 on the `−n` side.

use crate::run::{Run, RunSample};
use crate::turn::Phase;

type V3 = [f64; 3];

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}
fn unit(a: V3) -> V3 {
    let n = norm(a);
    if n > 0.0 {
        mul(a, 1.0 / n)
    } else {
        a
    }
}
fn lerp(a: V3, b: V3, t: f64) -> V3 {
    add(a, mul(sub(b, a), t))
}
fn deg(d: f64) -> f64 {
    d.to_radians()
}

/// Body and equipment dimensions.
#[derive(Clone, Debug)]
pub struct Body {
    /// Standing height (m).
    pub stature: f64,
    /// Ski length (m).
    pub ski_length: f64,
    /// Ankle joint height above the ski base: boot sole plus binding (m). **Assumption.**
    pub ankle_height: f64,
    /// Distance between the feet across the skis, on the snow (m). Default: USSS L100 p. 12,
    /// feet hip-width apart. See [`STANCES`] for the presets.
    pub stance_width: f64,
    /// Mass of one boot plus one ski with binding (kg). **Assumption** (body-model.md).
    pub equipment_per_leg: f64,
}

impl Default for Body {
    fn default() -> Self {
        Self {
            stature: 1.78,
            ski_length: 1.65,
            ankle_height: 0.12,
            stance_width: 0.22,
            equipment_per_leg: 4.5,
        }
    }
}

/// A named stance width (m between the feet across the snow) and where it comes from.
pub struct Stance {
    pub name: &'static str,
    pub width: f64,
    pub note: &'static str,
}

/// Stance presets for the viewer.
pub const STANCES: [Stance; 3] = [
    Stance {
        name: "Narrow",
        width: 0.12,
        note: "Feet and knees close together, the older straight-ski style. Assumption.",
    },
    Stance {
        name: "Hip width",
        width: 0.22,
        note: "USSS L100: feet hip-width apart. The free-skiing default.",
    },
    Stance {
        name: "Race",
        width: RACE_STANCE,
        note:
            "Wider, as racers ski: the best fit to about 2,000 annotated race frames (Ski 2DPose).",
    },
];

/// Race stance width (m). Fitted: refitting posture v2 to the Ski 2DPose race frames at stance
/// widths 0.16–0.52 m gives the lowest median error at 0.34 m over all frames (GS best at
/// 0.34–0.40, slalom at 0.28–0.34). Ankle and ski errors drop by 2–2.5 cm from the 0.22 m
/// default. See docs/research/validation.md.
pub const RACE_STANCE: f64 = 0.34;

impl Body {
    // Segment lengths as fractions of stature. **Assumption:** the classic Drillis & Contini
    // proportions as commonly reproduced (e.g. Winter); not yet checked against the source.
    pub fn thigh(&self) -> f64 {
        0.245 * self.stature
    }
    pub fn shank(&self) -> f64 {
        0.246 * self.stature
    }
    pub fn trunk(&self) -> f64 {
        0.288 * self.stature
    }
    pub fn neck_to_head_centre(&self) -> f64 {
        0.09 * self.stature
    }
    pub fn upper_arm(&self) -> f64 {
        0.186 * self.stature
    }
    pub fn forearm(&self) -> f64 {
        0.146 * self.stature
    }
    pub fn hip_width(&self) -> f64 {
        0.10 * self.stature
    }
    pub fn shoulder_width(&self) -> f64 {
        0.20 * self.stature
    }
    pub fn pole_length(&self) -> f64 {
        0.68 * self.stature
    }
}

/// Values at the middle of the four phases Kim 2020 used (initiation, steering 1 = to the fall
/// line, steering 2 = after it, completion), in degrees or metres.
type PhaseMeans = [f64; 4];

/// Measured segment angles relative to the outside ski for one turn type (Kim 2020, Korean J
/// Sport Biomech 30(3):205, Tables 1–2; 19 instructors). Breaks are differences between
/// neighbouring segments' frontal-plane tilts (positive = the upper segment is more upright, i.e.
/// angulated back out of the turn). Counter: positive faces into the turn, negative outward.
#[derive(Clone, Debug)]
pub struct SegmentData {
    pub knee_break: PhaseMeans,
    pub hip_break: PhaseMeans,
    pub spine_break: PhaseMeans,
    pub pelvis_counter: PhaseMeans,
    pub trunk_counter: PhaseMeans,
}

impl SegmentData {
    /// Carving long turns: thigh−shank, pelvis−thigh, trunk−pelvis from Table 1; rotations from
    /// Table 2.
    pub fn carving_long() -> Self {
        Self {
            knee_break: [12.93 - 1.66, 17.19 - 1.09, 19.10 - 0.46, 13.22 + 0.46],
            hip_break: [11.63 - 12.93, 21.41 - 17.19, 23.64 - 19.10, 15.58 - 13.22],
            spine_break: [8.11 - 11.63, 18.58 - 21.41, 21.49 - 23.64, 14.97 - 15.58],
            pelvis_counter: [8.73, -0.98, -4.63, -10.39],
            trunk_counter: [5.38, -15.69, -21.25, -15.11],
        }
    }

    /// Carving short turns (same tables, "carving short" column).
    pub fn carving_short() -> Self {
        Self {
            knee_break: [7.87 - 1.70, 18.67 - 2.42, 18.09 - 1.86, 7.76 - 0.46],
            hip_break: [9.91 - 7.87, 27.01 - 18.67, 30.29 - 18.09, 19.45 - 7.76],
            spine_break: [4.35 - 9.91, 21.69 - 27.01, 26.42 - 30.29, 17.24 - 19.45],
            pelvis_counter: [10.64, 2.50, -7.93, -14.47],
            trunk_counter: [6.09, -7.32, -17.05, -18.05],
        }
    }
}

/// Posture rule settings.
#[derive(Clone, Debug)]
pub struct Rules {
    pub segments: SegmentData,
    /// Outside-ski share of the load after the fall line. Measured 0.6–0.8 for skilled skiers
    /// (Gao 2024 range; Falda-Buscaiot ≈0.75); a beginner can be near 0.99.
    pub outside_share_peak: f64,
    /// Outside-knee flexion (deg) at the edge change and at the middle of each phase. Shape from
    /// Zorko 2015 (carving, outside knee 42–66°, crunched at the transition); **values partly an
    /// Assumption**.
    pub outside_knee_at_edge_change: f64,
    pub outside_knee: PhaseMeans,
    /// CoM fore/aft relative to the outside ankle along the ski (m, + = forward), at the edge
    /// change and by phase. Spörri 2012 (GS racer): +0.08 to +0.12 m on average, furthest back
    /// after the gate; USSS L100 p. 35: forward at initiation, toward the heel at the finish.
    /// Values chosen inside that range so the ankle bend stays near Heinrich 2022's 17–27°:
    /// **Assumption**.
    pub fore_aft_at_edge_change: f64,
    pub fore_aft: PhaseMeans,
    /// Forward pitch of the trunk from the slope normal (rad). With the knee and ankle angles this
    /// gives hip flexion near the 50–80° Heinrich 2022 reports. **Assumption.**
    pub trunk_pitch: f64,
    /// Share of the solved angulation correction taken at the hip (rest at the knee) when *more*
    /// angulation is needed. When less is needed, the same share comes off the knee first. Both
    /// follow the advice to prefer hip over knee angulation (Yoon 2017, LeMaster 2010).
    pub hip_share_of_correction: f64,
    /// Where each hand sits relative to its shoulder, in the trunk's frame (m): forward, down,
    /// and out to that hand's side. Outside-of-the-turn hand and inside hand separately.
    pub hand_outside: [f64; 3],
    pub hand_inside: [f64; 3],
    /// Which way each elbow points, in the trunk's frame: weights on (out to that arm's side,
    /// back, down). Outside and inside arm.
    pub elbow_outside: [f64; 3],
    pub elbow_inside: [f64; 3],
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            segments: SegmentData::carving_long(),
            outside_share_peak: 0.75,
            outside_knee_at_edge_change: 64.0,
            outside_knee: [50.0, 48.0, 53.0, 62.0],
            fore_aft_at_edge_change: 0.08,
            fore_aft: [0.10, 0.08, 0.04, 0.05],
            trunk_pitch: deg(30.0),
            hip_share_of_correction: 0.7,
            // Calibrated against about 3,000 annotated hands in Ski 2DPose GS and slalom frames,
            // iterated with the camera fits until stable (docs/research/validation.md). The first
            // guess, [0.32, 0.38, 0.12] from USSS L100 p. 12 ("hands out and in front"), held the
            // hands too low and too narrow.
            hand_outside: [0.35, 0.19, 0.17],
            hand_inside: [0.34, 0.26, 0.20],
            // The photos barely constrain this (the arm is only slightly bent, and the best
            // direction flipped between calibration rounds), so it is the average of the fitted
            // directions: mostly back and down, a little out. The first guess (out and back) put
            // the elbows ~12 cm off once the hands were raised.
            elbow_outside: [0.3, 0.6, 0.45],
            elbow_inside: [0.3, 0.6, 0.45],
        }
    }
}

/// Where the phases fall in one turn of a solved run (fractions of the turn).
#[derive(Clone, Debug)]
pub struct TurnContext {
    pub shaping_start: f64,
    pub finish_start: f64,
    pub transition_start: f64,
}

impl TurnContext {
    pub fn from_run(run: &Run) -> Self {
        let s = &run.solution.turn.samples;
        let dur = run.solution.turn.end.t.max(1e-9);
        let start_of = |p: Phase, fallback: f64| {
            s.iter()
                .find(|x| x.phase == p)
                .map(|x| x.t / dur)
                .unwrap_or(fallback)
        };
        let shaping = start_of(Phase::Shaping, 0.15);
        let finish = start_of(Phase::Finish, shaping).max(shaping);
        let transition = start_of(Phase::Transition, 0.85).max(finish);
        Self {
            shaping_start: shaping,
            finish_start: finish,
            transition_start: transition,
        }
    }

    /// Continuous phase coordinate: 0 at the edge change, 1, 2, 3 at the phase boundaries, 4 at
    /// the next edge change. Phase means sit at 0.5, 1.5, 2.5, 3.5.
    pub fn phase_coord(&self, progress: f64) -> f64 {
        let p = progress.clamp(0.0, 1.0);
        let b = [
            0.0,
            self.shaping_start,
            self.finish_start,
            self.transition_start,
            1.0,
        ];
        for i in 0..4 {
            if p <= b[i + 1] || i == 3 {
                let w = (b[i + 1] - b[i]).max(1e-9);
                return i as f64 + ((p - b[i]) / w).clamp(0.0, 1.0);
            }
        }
        4.0
    }
}

/// Interpolate a phase profile at coordinate `u` (0..4) with values `at_start`/`at_end` at the
/// edge changes and `means` at the phase middles. Eased between knots.
fn profile(u: f64, means: &PhaseMeans, at_start: f64, at_end: f64) -> f64 {
    let knots = [
        (0.0, at_start),
        (0.5, means[0]),
        (1.5, means[1]),
        (2.5, means[2]),
        (3.5, means[3]),
        (4.0, at_end),
    ];
    let u = u.clamp(0.0, 4.0);
    for w in knots.windows(2) {
        let ((u0, v0), (u1, v1)) = (w[0], w[1]);
        if u <= u1 {
            let t = ((u - u0) / (u1 - u0)).clamp(0.0, 1.0);
            let t = t * t * (3.0 - 2.0 * t);
            return v0 + (v1 - v0) * t;
        }
    }
    at_end
}

/// A quantity that changes sign between turns (a tilt or rotation toward the inside of the turn):
/// its edge-change value is the average of the initiation value and the mirrored completion value,
/// so it is continuous when the next turn mirrors it.
fn mirrored(u: f64, means: &PhaseMeans) -> f64 {
    let x0 = 0.5 * (means[0] - means[3]);
    profile(u, means, x0, -x0)
}

/// A sign-changing quantity that passes through zero at the edge change (the legs and pelvis are
/// square to the skis when the edges are flat, so the legs can swap roles smoothly).
fn through_zero(u: f64, means: &PhaseMeans) -> f64 {
    profile(u, means, 0.0, 0.0)
}

/// How much the pelvis is placed from the outside leg alone (1) versus midway between both legs
/// (0.5): 0.5 at the edge change, 1 a short way into the turn.
fn outside_leg_weight(u: f64) -> f64 {
    let d = u.min(4.0 - u).max(0.0);
    let t = (d / 0.3).clamp(0.0, 1.0);
    0.5 + 0.5 * t * t * (3.0 - 2.0 * t)
}

/// Outside-ski share of the load at this instant: 0.5 at each edge change, rising to the peak
/// after the fall line. Shape follows Falda-Buscaiot 2017 (≈50/50 in initiation, ≈75/25 by the
/// end of steering).
pub fn outside_share(r: &RunSample, ctx: &TurnContext, rules: &Rules) -> f64 {
    let u = ctx.phase_coord(r.progress);
    let shape = profile(u, &[0.25, 0.75, 1.0, 0.6], 0.0, 0.0);
    0.5 + (rules.outside_share_peak - 0.5) * shape
}

/// Joint angles and checks for display.
#[derive(Clone, Debug, Default)]
pub struct Angles {
    /// Outside-ski share of the load (0.5–1).
    pub outside_share: f64,
    /// Knee flexion (deg from straight), outside and inside leg.
    pub outside_knee_flexion: f64,
    pub inside_knee_flexion: f64,
    /// Sideways breaks (deg): thigh vs shank, pelvis vs thigh, trunk vs pelvis.
    pub knee_angulation: f64,
    pub hip_angulation: f64,
    pub spine_bend: f64,
    /// Rotation relative to the skis (deg, + into the turn, − counter).
    pub pelvis_counter: f64,
    pub trunk_counter: f64,
    /// Ankle dorsiflexion of the outside leg (deg).
    pub ankle_dorsiflexion: f64,
    /// CoM ahead (+) or behind (−) the outside ankle along the ski (m).
    pub com_fore_aft: f64,
    /// How far the CoM misses the lean line from the load point (rad); ~0 when the solve works.
    pub balance_error: f64,
    /// How far the inside foot can't reach the snow (m); 0 when the inside ski stays down.
    pub inside_ski_gap: f64,
    /// The feet's separation seen along the body's lean line (from the load point to the CoM):
    /// how far apart they look across the body (m), and how much higher up the body the inside
    /// foot sits (m). Leaning over turns snow-surface width into height difference.
    pub feet_across_body: f64,
    pub inside_foot_raised: f64,
}

/// One posed skier. Arrays are indexed 0 = `+n` side, 1 = `−n` side.
#[derive(Clone, Debug)]
pub struct Pose {
    pub ski_centre: [V3; 2],
    /// Unit vectors along the skis (tip direction) and their base normal.
    pub ski_forward: V3,
    pub ski_normal: V3,
    pub ankle: [V3; 2],
    pub knee: [V3; 2],
    pub hip: [V3; 2],
    pub pelvis: V3,
    pub neck: V3,
    pub head: V3,
    /// Direction the face points.
    pub facing: V3,
    pub shoulder: [V3; 2],
    pub elbow: [V3; 2],
    pub hand: [V3; 2],
    pub pole_tip: [V3; 2],
    /// Whole-body centre of mass including equipment.
    pub com: V3,
    /// Where the snow's resultant push acts (on the snow, between the feet).
    pub load_point: V3,
    /// Index of the outside foot.
    pub outside: usize,
    pub angles: Angles,
}

impl Pose {
    /// Body segments to draw: (name, from, to).
    pub fn segments(&self) -> Vec<(&'static str, V3, V3)> {
        vec![
            ("shank+", self.ankle[0], self.knee[0]),
            ("shank-", self.ankle[1], self.knee[1]),
            ("thigh+", self.knee[0], self.hip[0]),
            ("thigh-", self.knee[1], self.hip[1]),
            ("pelvis", self.hip[0], self.hip[1]),
            ("trunk", self.pelvis, self.neck),
            ("shoulders", self.shoulder[0], self.shoulder[1]),
            ("upper_arm+", self.shoulder[0], self.elbow[0]),
            ("upper_arm-", self.shoulder[1], self.elbow[1]),
            ("forearm+", self.elbow[0], self.hand[0]),
            ("forearm-", self.elbow[1], self.hand[1]),
            ("pole+", self.hand[0], self.pole_tip[0]),
            ("pole-", self.hand[1], self.pole_tip[1]),
        ]
    }
}

/// Two-bone IK: middle joint for a chain `root → mid → end` with lengths `a` and `b`, bending
/// toward `pole`. If `end` is out of reach the chain points straight at it.
fn two_bone(root: V3, end: V3, a: f64, b: f64, pole: V3) -> V3 {
    let d_vec = sub(end, root);
    let d = norm(d_vec).clamp(1e-6, a + b - 1e-6);
    let axis = unit(d_vec);
    let x = (a * a - b * b + d * d) / (2.0 * d);
    let h = (a * a - x * x).max(0.0).sqrt();
    let side = unit(sub(pole, mul(axis, dot(pole, axis))));
    add(add(root, mul(axis, x)), mul(side, h))
}

/// Find `x` in `[lo, hi]` with `f(x) = target`, `f` monotonic either way. If the target is out of
/// range, returns the end that comes closest.
fn solve_1d(f: impl Fn(f64) -> f64, target: f64, mut lo: f64, mut hi: f64) -> f64 {
    let (f_lo, f_hi) = (f(lo) - target, f(hi) - target);
    if f_lo * f_hi > 0.0 {
        return if f_lo.abs() < f_hi.abs() { lo } else { hi };
    }
    let rising = f_hi > f_lo;
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        if (f(mid) - target > 0.0) == rising {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    0.5 * (lo + hi)
}

/// Pose the skier for one run sample.
pub fn pose(r: &RunSample, ctx: &TurnContext, body: &Body, rules: &Rules, mass: f64) -> Pose {
    let s = &r.s;
    // Turn frame: even turns go toward +n, odd turns toward −n (the run mirrors them).
    let sigma = if r.turn % 2 == 0 { 1.0 } else { -1.0 };
    let psi = s.heading;
    let z: V3 = [0.0, 0.0, 1.0];
    let n_of = |yaw: f64| -> V3 { [yaw.cos(), -yaw.sin(), 0.0] };
    let f_of = |yaw: f64| -> V3 { [yaw.sin(), yaw.cos(), 0.0] };
    let fwd = f_of(psi);
    let m = mul(n_of(psi), sigma); // toward the inside of the turn
    let edge = sigma * s.edge; // ≥ 0 in the turn frame
    let lean = sigma * s.lean;
    let u = ctx.phase_coord(r.progress);
    let seg = &rules.segments;

    // Direction tilted `tilt` toward the inside (in the plane of `inside` and z) and pitched
    // `pitch` toward `forward`.
    let dir = |tilt: f64, pitch: f64, inside: V3, forward: V3| -> V3 {
        unit(add(
            mul(
                add(mul(inside, tilt.sin()), mul(z, tilt.cos())),
                pitch.cos(),
            ),
            mul(forward, pitch.sin()),
        ))
    };

    // Feet on the snow; the boots tilt with the ski.
    let ski_normal = dir(edge, 0.0, m, fwd);
    let foot_in = mul(m, 0.5 * body.stance_width);
    let foot_out = mul(m, -0.5 * body.stance_width);
    let ankle_in = add(foot_in, mul(ski_normal, body.ankle_height));
    let ankle_out = add(foot_out, mul(ski_normal, body.ankle_height));
    let (outside, inside) = if sigma > 0.0 { (1, 0) } else { (0, 1) };

    // Profiles at this point in the turn.
    let knee_break0 = deg(through_zero(u, &seg.knee_break));
    let hip_break0 = deg(through_zero(u, &seg.hip_break));
    let spine_break = deg(through_zero(u, &seg.spine_break));
    let pelvis_counter = deg(through_zero(u, &seg.pelvis_counter));
    let w_out = outside_leg_weight(u);
    let trunk_counter = deg(mirrored(u, &seg.trunk_counter));
    let knee_flex = deg(profile(
        u,
        &rules.outside_knee,
        rules.outside_knee_at_edge_change,
        rules.outside_knee_at_edge_change,
    ));
    let fore_aft_target = profile(
        u,
        &rules.fore_aft,
        rules.fore_aft_at_edge_change,
        rules.fore_aft_at_edge_change,
    );
    let share = outside_share(r, ctx, rules);
    let load_point = lerp(foot_in, foot_out, share);

    let yaw_pelvis = psi + sigma * pelvis_counter;
    let yaw_trunk = psi + sigma * trunk_counter;
    let m_pelvis = mul(n_of(yaw_pelvis), sigma);
    let (m_trunk, f_trunk) = (mul(n_of(yaw_trunk), sigma), f_of(yaw_trunk));

    // Build the whole body for an angulation correction `corr` and ankle dorsiflexion `dorsi`.
    let build = |corr: f64, dorsi: f64| -> Pose {
        let hip_part = if corr >= 0.0 {
            rules.hip_share_of_correction
        } else {
            1.0 - rules.hip_share_of_correction
        };
        let knee_break = knee_break0 + (1.0 - hip_part) * corr;
        let hip_break = hip_break0 + hip_part * corr;
        let shank_tilt = edge;
        let thigh_tilt = shank_tilt - knee_break;
        let pelvis_tilt = thigh_tilt - hip_break;
        let trunk_tilt = pelvis_tilt - spine_break;

        // Each leg built up from its boot as if it carried the body; the outside leg does,
        // except near the edge change where the pelvis sits between the two.
        let pelvis_across = sub(mul(m_pelvis, pelvis_tilt.cos()), mul(z, pelvis_tilt.sin()));
        let chain = |ankle: V3| -> (V3, V3) {
            let knee = add(ankle, mul(dir(shank_tilt, dorsi, m, fwd), body.shank()));
            let hip = add(
                knee,
                mul(dir(thigh_tilt, dorsi - knee_flex, m, fwd), body.thigh()),
            );
            (knee, hip)
        };
        let (knee_out_fk, hip_out_fk) = chain(ankle_out);
        let (knee_in_fk, hip_in_fk) = chain(ankle_in);
        let pelvis_from_out = add(hip_out_fk, mul(pelvis_across, 0.5 * body.hip_width()));
        let pelvis_from_in = sub(hip_in_fk, mul(pelvis_across, 0.5 * body.hip_width()));
        let pelvis = lerp(pelvis_from_in, pelvis_from_out, w_out);
        let hip_out = sub(pelvis, mul(pelvis_across, 0.5 * body.hip_width()));
        let hip_in = add(pelvis, mul(pelvis_across, 0.5 * body.hip_width()));
        // Knees: two-bone IK aimed where each leg's own chain puts its knee (forward, and into the
        // turn by the knee angulation). Away from the edge change the outside knee lands exactly
        // on its chain.
        let aim = |hip: V3, ankle: V3, knee_fk: V3| sub(knee_fk, lerp(hip, ankle, 0.5));
        let knee_out = two_bone(
            hip_out,
            ankle_out,
            body.thigh(),
            body.shank(),
            aim(hip_out, ankle_out, knee_out_fk),
        );
        let knee_in = two_bone(
            hip_in,
            ankle_in,
            body.thigh(),
            body.shank(),
            aim(hip_in, ankle_in, knee_in_fk),
        );

        // Trunk, counter-rotated and pitched forward.
        let up = dir(trunk_tilt, rules.trunk_pitch, m_trunk, f_trunk);
        let n_trunk = n_of(yaw_trunk);
        let across = unit(sub(n_trunk, mul(up, dot(n_trunk, up)))); // toward +n
        let front = {
            let f = unit(cross(across, up));
            if dot(f, f_trunk) < 0.0 {
                mul(f, -1.0)
            } else {
                f
            }
        };
        let neck = add(pelvis, mul(up, body.trunk()));
        let head = add(neck, mul(up, body.neck_to_head_centre()));
        let shoulder = [
            add(neck, mul(across, 0.5 * body.shoulder_width())),
            add(neck, mul(across, -0.5 * body.shoulder_width())),
        ];
        // Hands relative to the shoulders, in the trunk's frame; kept within arm's reach.
        let reach = 0.97 * (body.upper_arm() + body.forearm());
        let hand = [0, 1].map(|i| {
            let side = if i == 0 { 1.0 } else { -1.0 };
            // The two hands swap roles at the edge change, so blend toward their average there.
            let k = 2.0 * (w_out - 0.5);
            let role = if i == outside {
                rules.hand_outside
            } else {
                rules.hand_inside
            };
            let [fwd_m, down_m, out_m]: [f64; 3] = std::array::from_fn(|c| {
                0.5 * (rules.hand_outside[c] + rules.hand_inside[c]) * (1.0 - k) + role[c] * k
            });
            let offset = add(
                add(mul(front, fwd_m), mul(up, -down_m)),
                mul(across, side * out_m),
            );
            let len = norm(offset);
            let offset = if len > reach {
                mul(offset, reach / len)
            } else {
                offset
            };
            add(shoulder[i], offset)
        });
        let elbow = [0, 1].map(|i| {
            let side = if i == 0 { 1.0 } else { -1.0 };
            let k = 2.0 * (w_out - 0.5);
            let role = if i == outside {
                rules.elbow_outside
            } else {
                rules.elbow_inside
            };
            let [aim_out, aim_back, aim_down]: [f64; 3] = std::array::from_fn(|c| {
                0.5 * (rules.elbow_outside[c] + rules.elbow_inside[c]) * (1.0 - k) + role[c] * k
            });
            let aim = add(
                add(mul(across, side * aim_out), mul(front, -aim_back)),
                mul(up, -aim_down),
            );
            two_bone(shoulder[i], hand[i], body.upper_arm(), body.forearm(), aim)
        });
        // Poles trail back from the hands with the tips just above the snow (no pole swing or
        // touch timing yet). If the hand is too high for that, the pole hangs steeper.
        let pole_tip = hand.map(|h| {
            let len = body.pole_length();
            let drop = (h[2] - 0.05).clamp(0.0, len);
            let back = (len * len - drop * drop).sqrt();
            add(add(h, mul(fwd, -back)), mul(z, -drop))
        });

        let mut ankle = [[0.0; 3]; 2];
        let mut knee = [[0.0; 3]; 2];
        let mut hip = [[0.0; 3]; 2];
        let mut feet = [[0.0; 3]; 2];
        (ankle[outside], knee[outside], hip[outside], feet[outside]) =
            (ankle_out, knee_out, hip_out, foot_out);
        (ankle[inside], knee[inside], hip[inside], feet[inside]) =
            (ankle_in, knee_in, hip_in, foot_in);

        let mut p = Pose {
            ski_centre: feet,
            ski_forward: fwd,
            ski_normal,
            ankle,
            knee,
            hip,
            pelvis,
            neck,
            head,
            facing: front,
            shoulder,
            elbow,
            hand,
            pole_tip,
            com: [0.0; 3],
            load_point,
            outside,
            angles: Angles {
                outside_share: share,
                outside_knee_flexion: knee_flex.to_degrees(),
                knee_angulation: knee_break.to_degrees(),
                hip_angulation: hip_break.to_degrees(),
                spine_bend: spine_break.to_degrees(),
                pelvis_counter: pelvis_counter.to_degrees(),
                trunk_counter: trunk_counter.to_degrees(),
                ankle_dorsiflexion: dorsi.to_degrees(),
                ..Angles::default()
            },
        };
        p.com = centre_of_mass(&p, body, mass);
        p
    };

    // Balance: the CoM's angle from the load point, in the (inside, z) plane, must equal the
    // physics lean; its position along the ski must match the fore/aft target. The two are only
    // weakly coupled, so alternate a few times.
    let lean_of = |p: &Pose| {
        let c = sub(p.com, p.load_point);
        dot(c, m).atan2(dot(c, z))
    };
    let fore_aft_of = |p: &Pose| dot(sub(p.com, ankle_out), fwd);
    let (mut corr, mut dorsi) = (0.0, deg(20.0));
    for _ in 0..4 {
        corr = solve_1d(|c| lean_of(&build(c, dorsi)), lean, deg(-50.0), deg(70.0));
        dorsi = solve_1d(
            |d| fore_aft_of(&build(corr, d)),
            fore_aft_target,
            deg(0.0),
            deg(45.0),
        );
    }
    let mut p = build(corr, dorsi);

    let thigh_in = sub(p.hip[inside], p.knee[inside]);
    let shank_in = sub(p.ankle[inside], p.knee[inside]);
    let interior = (dot(thigh_in, shank_in) / (norm(thigh_in) * norm(shank_in)))
        .clamp(-1.0, 1.0)
        .acos();
    p.angles.inside_knee_flexion = 180.0 - interior.to_degrees();
    p.angles.com_fore_aft = fore_aft_of(&p);
    p.angles.balance_error = (lean_of(&p) - lean).abs();
    p.angles.inside_ski_gap =
        (norm(sub(ankle_in, p.hip[inside])) - body.thigh() - body.shank()).max(0.0);
    let axis = unit(sub(p.com, p.load_point));
    let apart = sub(foot_in, foot_out);
    p.angles.inside_foot_raised = dot(apart, axis);
    p.angles.feet_across_body = norm(sub(apart, mul(axis, p.angles.inside_foot_raised)));
    p
}

/// Mass-weighted centre of mass: de Leva (1996) male segment fractions and CoM locations, plus
/// boots and skis at the feet.
pub fn centre_of_mass(p: &Pose, body: &Body, mass: f64) -> V3 {
    let equipment = 2.0 * body.equipment_per_leg;
    let m_body = (mass - equipment).max(1.0);
    // (mass fraction, proximal point, distal point, CoM fraction from proximal).
    let mut parts: Vec<(f64, V3, V3, f64)> = Vec::new();
    for i in 0..2 {
        parts.push((0.1416, p.hip[i], p.knee[i], 0.4095)); // thigh
        parts.push((0.0433, p.knee[i], p.ankle[i], 0.4395)); // shank
        parts.push((0.0137, p.ankle[i], p.ski_centre[i], 0.5)); // foot (approximate)
        parts.push((0.0271, p.shoulder[i], p.elbow[i], 0.5772)); // upper arm
        parts.push((0.0162, p.elbow[i], p.hand[i], 0.4574)); // forearm
        parts.push((0.0061, p.hand[i], p.hand[i], 0.0)); // hand
    }
    parts.push((0.4346, p.neck, p.pelvis, 0.4486)); // trunk (suprasternale → mid-hip)
    parts.push((0.0694, p.head, p.head, 0.0)); // head
    let mut sum = [0.0; 3];
    let mut total = 0.0;
    for (frac, a, b, c) in parts {
        let m = frac * m_body;
        sum = add(sum, mul(lerp(a, b, c), m));
        total += m;
    }
    for i in 0..2 {
        let at = lerp(p.ski_centre[i], p.ankle[i], 0.3);
        sum = add(sum, mul(at, body.equipment_per_leg));
        total += body.equipment_per_leg;
    }
    mul(sum, 1.0 / total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{deg as rad, simulate_run, Params};

    fn run_poses(p: &Params) -> (Run, Vec<Pose>) {
        let run = simulate_run(p, 3).unwrap();
        let ctx = TurnContext::from_run(&run);
        let (body, rules) = (Body::default(), Rules::default());
        let poses = run
            .samples
            .iter()
            .map(|r| pose(r, &ctx, &body, &rules, p.mass))
            .collect();
        (run, poses)
    }

    #[test]
    fn com_lies_on_the_lean_line_from_the_load_point() {
        let gentle = Params {
            slope: rad(6.0),
            speed: 30.0 / 3.6,
            peak_edge: rad(45.0),
            ..Params::default()
        };
        for p in [Params::default(), gentle] {
            let (run, poses) = run_poses(&p);
            for (r, pose) in run.samples.iter().zip(&poses) {
                assert!(
                    pose.angles.balance_error < 2e-3,
                    "balance error {} at t={} (phase {:?})",
                    pose.angles.balance_error,
                    r.t,
                    r.s.phase
                );
            }
        }
    }

    #[test]
    fn outside_ski_takes_more_load_after_the_fall_line() {
        let (run, poses) = run_poses(&Params::default());
        for (r, pose) in run.samples.iter().zip(&poses) {
            let a = &pose.angles;
            assert!((0.5..=0.76).contains(&a.outside_share));
            if r.s.phase == Phase::Finish {
                assert!(
                    a.outside_share > 0.65,
                    "share {} in the finish",
                    a.outside_share
                );
            }
        }
        assert!((poses[0].angles.outside_share - 0.5).abs() < 1e-9);
    }

    #[test]
    fn bones_keep_their_lengths_and_inside_leg_is_bent_more() {
        let body = Body::default();
        let (run, poses) = run_poses(&Params::default());
        for (r, pose) in run.samples.iter().zip(&poses) {
            for i in 0..2 {
                assert!((norm(sub(pose.knee[i], pose.ankle[i])) - body.shank()).abs() < 1e-6);
                assert!((norm(sub(pose.hip[i], pose.knee[i])) - body.thigh()).abs() < 1e-3);
            }
            for t in pose.pole_tip {
                assert!(t[2] > 0.0, "pole tip below the snow: {}", t[2]);
            }
            if matches!(r.s.phase, Phase::Shaping | Phase::Finish) {
                let a = &pose.angles;
                assert!(
                    a.inside_knee_flexion > a.outside_knee_flexion,
                    "inside {} vs outside {}",
                    a.inside_knee_flexion,
                    a.outside_knee_flexion
                );
                assert!(
                    a.inside_ski_gap < 1e-6,
                    "inside ski lifted by {}",
                    a.inside_ski_gap
                );
            }
        }
    }

    #[test]
    fn posture_is_continuous_including_the_edge_change() {
        // Joints move at most a few centimetres between 5 ms samples, even when the outside foot
        // switches sides.
        let (run, poses) = run_poses(&Params::default());
        let joints = |p: &Pose| {
            [
                p.pelvis, p.neck, p.head, p.knee[0], p.knee[1], p.hip[0], p.hip[1], p.hand[0],
                p.hand[1],
            ]
        };
        for (i, w) in poses.windows(2).enumerate() {
            for (a, b) in joints(&w[0]).iter().zip(joints(&w[1]).iter()) {
                let d = norm(sub(*a, *b));
                assert!(
                    d < 0.05,
                    "jump of {d:.3} m at sample {i} (t={:.3})",
                    run.samples[i].t
                );
            }
        }
    }

    #[test]
    fn joint_angles_are_in_measured_ranges_mid_turn() {
        let (run, poses) = run_poses(&Params::default());
        for (r, pose) in run.samples.iter().zip(&poses) {
            if r.s.phase == Phase::Finish {
                let a = &pose.angles;
                // Outside knee 42–66° (Zorko 2015); dorsiflexion 17–27° (Heinrich 2022), allow 5–40.
                assert!((40.0..=70.0).contains(&a.outside_knee_flexion));
                assert!(
                    (5.0..=40.0).contains(&a.ankle_dorsiflexion),
                    "dorsiflexion {}",
                    a.ankle_dorsiflexion
                );
                // Trunk counters (faces outward) after the fall line (Kim 2020).
                assert!(a.trunk_counter < -10.0);
            }
        }
    }

    #[test]
    fn stance_width_reshapes_the_body_but_keeps_it_balanced() {
        // Across the viewer's range: balance holds and the inside ski stays down. Wider feet fold
        // the inside leg more and look wider across the body.
        let p = Params::default();
        let run = simulate_run(&p, 3).unwrap();
        let ctx = TurnContext::from_run(&run);
        let rules = Rules::default();
        let mut last: Option<(f64, f64)> = None;
        for w in [0.10, 0.22, 0.34, 0.50] {
            let body = Body {
                stance_width: w,
                ..Body::default()
            };
            let (mut fold, mut across, mut n) = (0.0, 0.0, 0.0);
            for r in &run.samples {
                let a = pose(r, &ctx, &body, &rules, p.mass).angles;
                assert!(
                    a.balance_error < 2e-3,
                    "w={w}: balance error {}",
                    a.balance_error
                );
                assert!(a.inside_ski_gap < 1e-6, "w={w}: inside ski lifted");
                assert!(
                    a.inside_knee_flexion < 140.0,
                    "w={w}: knee {}",
                    a.inside_knee_flexion
                );
                if r.s.phase == Phase::Shaping {
                    fold += a.inside_knee_flexion;
                    across += a.feet_across_body;
                    n += 1.0;
                }
            }
            let now = (fold / n, across / n);
            if let Some(prev) = last {
                assert!(
                    now.0 > prev.0 && now.1 > prev.1,
                    "w={w}: {now:?} vs {prev:?}"
                );
            }
            last = Some(now);
        }
    }
}
