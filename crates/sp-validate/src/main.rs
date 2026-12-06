//! `skiphys-validate`: check SkiPhys postures against hand-annotated skier poses.
//!
//! Data: the EPFL Ski 2DPose dataset (Bachmann, Spörri, Fua & Rhodin 2019, "Motion Capture from
//! Pan-Tilt Cameras with Unknown Orientation", 3DV). 1,982 frames of race footage with 24 joints
//! annotated in 2D. It is not redistributed with this repository: download it into
//! `data/ski2dpose/` (see `docs/research/validation.md`).
//!
//! For every annotated frame, each candidate posture from a model run (every moment of a left and
//! a right turn) is projected with the best-fitting camera. The best candidate is kept, and its
//! per-joint residuals (in metres at the skier's scale) are reported. The same search is run with
//! a baseline posture (both feet loaded equally, no measured angulation or counter-rotation) so
//! the numbers have something to be compared against.
//!
//! ```text
//! skiphys-validate [--data data/ski2dpose] [--out data/validation] [--overlays N]
//! ```

#![allow(clippy::needless_range_loop)] // small fixed-size solvers read clearest with indices

mod fit;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use fit::{fit, Camera, V2, V3};
use image::{Rgb, RgbImage};
use serde_json::Value;
use sp_model::posture::{pose, Body, Pose, Rules, SegmentData, TurnContext};
use sp_model::{deg, simulate_run, Params};

/// Dataset joint order (Ski 2DPose).
const JOINTS: [&str; 24] = [
    "head",
    "neck",
    "shoulder_r",
    "elbow_r",
    "hand_r",
    "pole_basket_r",
    "shoulder_l",
    "elbow_l",
    "hand_l",
    "pole_basket_l",
    "hip_r",
    "knee_r",
    "ankle_r",
    "hip_l",
    "knee_l",
    "ankle_l",
    "ski_tip_r",
    "toes_r",
    "heel_r",
    "ski_tail_r",
    "ski_tip_l",
    "toes_l",
    "heel_l",
    "ski_tail_l",
];
/// Pole baskets are left out of the fit: the model's poles are a placeholder (no pole swing yet).
const FIT: [bool; 24] = [
    true, true, true, true, true, false, true, true, true, false, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true,
];
/// Lines drawn in overlays.
const BONES: [(usize, usize); 21] = [
    (0, 1),
    (1, 2),
    (2, 3),
    (3, 4),
    (4, 5),
    (1, 6),
    (6, 7),
    (7, 8),
    (8, 9),
    (2, 10),
    (6, 13),
    (10, 13),
    (10, 11),
    (11, 12),
    (13, 14),
    (14, 15),
    (16, 19),
    (20, 23),
    (17, 18),
    (21, 22),
    (12, 17),
];
/// Images are 16:9; x is scaled so both image axes have the same units.
const ASPECT: f64 = 16.0 / 9.0;

struct Frame {
    video: String,
    split: String,
    id: String,
    discipline: String,
    /// Aspect-corrected image points and visibility.
    points: [(V2, bool); 24],
}

struct Scenario {
    name: &'static str,
    /// Model settings tried for this group of frames (label, params). Same slope throughout.
    variants: Vec<(&'static str, Params)>,
}

#[derive(Clone)]
struct Candidate {
    /// Fraction through the two-turn loop, and turn phase name.
    loop_frac: f64,
    phase: &'static str,
    /// Which model settings produced it.
    variant: &'static str,
    points: [V3; 24],
    /// For hand calibration: shoulders, the trunk's frame (forward, up, toward the skier's
    /// right), and which hand is on the outside of the turn.
    shoulder: [V3; 2],
    trunk: [V3; 3],
    outside: usize,
}

fn v_sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn v_unit(a: V3) -> V3 {
    let n = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-12);
    [a[0] / n, a[1] / n, a[2] / n]
}
fn v_cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The trunk's frame of a posed skier: forward (facing), up (pelvis → neck), right.
fn trunk_frame(p: &Pose) -> [V3; 3] {
    let up = v_unit(v_sub(p.neck, p.pelvis));
    let front = p.facing;
    let mut right = v_unit(v_cross(up, front));
    let s = v_sub(p.shoulder[0], p.shoulder[1]);
    if right[0] * s[0] + right[1] * s[1] + right[2] * s[2] < 0.0 {
        right = [-right[0], -right[1], -right[2]];
    }
    [front, up, right]
}

/// Model points in the dataset's joint order (index 0 of the model = the skier's right).
fn model_points(p: &Pose, body: &Body) -> [V3; 24] {
    let add = |a: V3, b: V3, k: f64| [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
    let (f, nrm) = (p.ski_forward, p.ski_normal);
    let half = 0.5 * body.ski_length;
    let ski = |i: usize, along: f64, up: f64| add(add(p.ski_centre[i], f, along), nrm, up);
    let side = |i: usize| {
        [
            p.shoulder[i],
            p.elbow[i],
            p.hand[i],
            p.pole_tip[i],
            p.hip[i],
            p.knee[i],
            p.ankle[i],
            ski(i, half, 0.02),
            ski(i, 0.14, 0.07),
            ski(i, -0.14, 0.07),
            ski(i, -half, 0.02),
        ]
    };
    let (r, l) = (side(0), side(1));
    [
        p.head, p.neck, r[0], r[1], r[2], r[3], l[0], l[1], l[2], l[3], r[4], r[5], r[6], l[4],
        l[5], l[6], r[7], r[8], r[9], r[10], l[7], l[8], l[9], l[10],
    ]
}

fn candidates(sc: &Scenario, rules: &Rules, body: &Body, step: usize) -> Vec<Candidate> {
    let mut out = Vec::new();
    for &(label, ref params) in &sc.variants {
        let run = simulate_run(params, 2).unwrap_or_else(|e| panic!("{label}: {}", e.explain()));
        let ctx = TurnContext::from_run(&run);
        let total = run.samples.last().map(|r| r.t).unwrap_or(1.0).max(1e-9);
        out.extend(run.samples.iter().step_by(step).map(|r| {
            let p = pose(r, &ctx, body, rules, params.mass);
            Candidate {
                loop_frac: r.t / total,
                phase: r.s.phase.name(),
                variant: label,
                points: model_points(&p, body),
                shoulder: p.shoulder,
                trunk: trunk_frame(&p),
                outside: p.outside,
            }
        }));
    }
    out
}

struct Match {
    cand: usize,
    cam: Camera,
    /// Per-joint residual in metres at the skier's scale (None if not used).
    resid_m: [Option<f64>; 24],
    mean_m: f64,
}

fn best_match(frame: &Frame, cands: &[Candidate], con: &fit::Constraints) -> Option<Match> {
    let used: Vec<usize> = (0..24).filter(|&j| FIT[j] && frame.points[j].1).collect();
    if used.len() < 10 {
        return None;
    }
    let y: Vec<V2> = used.iter().map(|&j| frame.points[j].0).collect();
    // Quick closed-form fit for every candidate, then refine the best few.
    let mut quick: Vec<(f64, usize)> = cands
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let x: Vec<V3> = used.iter().map(|&j| c.points[j]).collect();
            let (cam, rms) = fit(&x, &y, 0, Some(con));
            (rms / cam.s, i)
        })
        .collect();
    quick.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut best: Option<Match> = None;
    for &(_, i) in quick.iter().take(12) {
        let x: Vec<V3> = used.iter().map(|&j| cands[i].points[j]).collect();
        let (cam, _) = fit(&x, &y, 25, Some(con));
        let mut resid_m = [None; 24];
        let mut sum = 0.0;
        for &j in &used {
            let p = cam.project(cands[i].points[j]);
            let d = ((p[0] - frame.points[j].0[0]).powi(2) + (p[1] - frame.points[j].0[1]).powi(2))
                .sqrt()
                / cam.s;
            resid_m[j] = Some(d);
            sum += d;
        }
        let mean_m = sum / used.len() as f64;
        if best.as_ref().map_or(true, |b| mean_m < b.mean_m) {
            best = Some(Match {
                cand: i,
                cam,
                resid_m,
                mean_m,
            });
        }
    }
    best
}

/// Hand offsets (forward, down, out) relative to the shoulder, outside and inside hand, that best
/// explain the annotated hands given each frame's fitted camera and posture. Linear least squares,
/// solved twice: the second pass drops residuals over 3× the median (annotation slips, occlusion
/// guesses). Returns (outside, inside, used, median error before, median error after) in metres.
fn calibrate_hands(
    frames: &[Frame],
    matches: &[Option<Match>],
    pools: &[Vec<Candidate>],
    current: ([f64; 3], [f64; 3]),
) -> ([f64; 3], [f64; 3], usize, f64, f64) {
    // One observation: 2×3 Jacobian rows (in metres at the skier's scale), target, role.
    struct Obs {
        j: [[f64; 3]; 2],
        b: V2,
        role: usize,
        before: f64,
    }
    let mut obs = Vec::new();
    for (f, m) in frames.iter().zip(matches) {
        let Some(m) = m else { continue };
        if !matches!(
            f.discipline.as_str(),
            "Giant Slalom" | "Slalom" | "Combined Slalom"
        ) {
            continue;
        }
        let c = &pools[scenario_for(&f.discipline)][m.cand];
        for (j, idx) in [(4usize, 0usize), (8, 1)] {
            let (y, visible) = f.points[j];
            if !visible {
                continue;
            }
            let side = if idx == 0 { 1.0 } else { -1.0 };
            let [front, up, right] = c.trunk;
            let cols = [
                front,
                [-up[0], -up[1], -up[2]],
                [side * right[0], side * right[1], side * right[2]],
            ];
            let r = &m.cam.r;
            let mut jac = [[0.0; 3]; 2];
            for row in 0..2 {
                for (col, v) in cols.iter().enumerate() {
                    jac[row][col] = r[row][0] * v[0] + r[row][1] * v[1] + r[row][2] * v[2];
                }
            }
            // Target in metres: (annotation − projected shoulder) / scale.
            let sh = m.cam.project(c.shoulder[idx]);
            let b = [(y[0] - sh[0]) / m.cam.s, (y[1] - sh[1]) / m.cam.s];
            let role = if idx == c.outside { 0 } else { 1 };
            let th = if role == 0 { current.0 } else { current.1 };
            let pred = [
                jac[0][0] * th[0] + jac[0][1] * th[1] + jac[0][2] * th[2],
                jac[1][0] * th[0] + jac[1][1] * th[1] + jac[1][2] * th[2],
            ];
            let before = ((pred[0] - b[0]).powi(2) + (pred[1] - b[1]).powi(2)).sqrt();
            obs.push(Obs {
                j: jac,
                b,
                role,
                before,
            });
        }
    }
    let solve = |keep: &dyn Fn(&Obs) -> bool| -> [[f64; 3]; 2] {
        let mut out = [[0.0; 3]; 2];
        for (role, slot) in out.iter_mut().enumerate() {
            let mut n = [[0.0; 3]; 3];
            let mut g = [0.0; 3];
            for o in obs.iter().filter(|o| o.role == role && keep(o)) {
                for row in 0..2 {
                    for a in 0..3 {
                        g[a] += o.j[row][a] * o.b[row];
                        for b in 0..3 {
                            n[a][b] += o.j[row][a] * o.j[row][b];
                        }
                    }
                }
            }
            *slot = solve3(n, g);
        }
        out
    };
    let resid = |o: &Obs, th: &[[f64; 3]; 2]| {
        let t = th[o.role];
        let p0 = o.j[0][0] * t[0] + o.j[0][1] * t[1] + o.j[0][2] * t[2];
        let p1 = o.j[1][0] * t[0] + o.j[1][1] * t[1] + o.j[1][2] * t[2];
        ((p0 - o.b[0]).powi(2) + (p1 - o.b[1]).powi(2)).sqrt()
    };
    let first = solve(&|_| true);
    let mut r1: Vec<f64> = obs.iter().map(|o| resid(o, &first)).collect();
    let cut = 3.0 * median(&mut r1);
    let keep = |o: &Obs| resid(o, &first) <= cut;
    let th = solve(&keep);
    let mut before: Vec<f64> = obs.iter().map(|o| o.before).collect();
    let mut after: Vec<f64> = obs.iter().map(|o| resid(o, &th)).collect();
    let used = obs.iter().filter(|o| keep(o)).count();
    (th[0], th[1], used, median(&mut before), median(&mut after))
}

/// Elbow bend direction (weights on out, back, down in the trunk's frame) that best explains the
/// annotated elbows, outside and inside arm, given each frame's camera and posture. Grid search over
/// directions; the elbow is rebuilt by two-bone IK with the model's arm lengths.
fn calibrate_elbows(
    frames: &[Frame],
    matches: &[Option<Match>],
    pools: &[Vec<Candidate>],
    body: &Body,
) -> ([f64; 3], [f64; 3], f64, f64) {
    let (a, b) = (body.upper_arm(), body.forearm());
    let mut dirs: Vec<[f64; 3]> = Vec::new();
    for i in 0..24 {
        for j in 0..12 {
            let th = i as f64 * std::f64::consts::PI / 12.0;
            let ph = (j as f64 + 0.5) * std::f64::consts::PI / 12.0;
            dirs.push([ph.sin() * th.cos(), ph.sin() * th.sin(), ph.cos()]);
        }
    }
    // errors[role][dir] = list of elbow errors (m).
    let mut errors = vec![vec![Vec::new(); dirs.len()]; 2];
    let mut current = [Vec::new(), Vec::new()];
    for (f, m) in frames.iter().zip(matches) {
        let Some(m) = m else { continue };
        if !matches!(
            f.discipline.as_str(),
            "Giant Slalom" | "Slalom" | "Combined Slalom"
        ) {
            continue;
        }
        let c = &pools[scenario_for(&f.discipline)][m.cand];
        let [front, up, right] = c.trunk;
        for (j_el, j_sh, j_ha, idx) in [(3usize, 2usize, 4usize, 0usize), (7, 6, 8, 1)] {
            let (y, visible) = f.points[j_el];
            if !visible {
                continue;
            }
            let role = if idx == c.outside { 0 } else { 1 };
            let side = if idx == 0 { 1.0 } else { -1.0 };
            let (sh, ha) = (c.points[j_sh], c.points[j_ha]);
            let err = |e: V3| {
                let p = m.cam.project(e);
                ((p[0] - y[0]).powi(2) + (p[1] - y[1]).powi(2)).sqrt() / m.cam.s
            };
            current[role].push(err(c.points[j_el]));
            for (k, d) in dirs.iter().enumerate() {
                let aim = [
                    side * d[0] * right[0] - d[1] * front[0] - d[2] * up[0],
                    side * d[0] * right[1] - d[1] * front[1] - d[2] * up[1],
                    side * d[0] * right[2] - d[1] * front[2] - d[2] * up[2],
                ];
                errors[role][k].push(err(two_bone(sh, ha, a, b, aim)));
            }
        }
    }
    let mut best = [[0.0; 3]; 2];
    let mut best_err = [0.0; 2];
    for role in 0..2 {
        let (k, e) = (0..dirs.len())
            .map(|k| (k, median(&mut errors[role][k].clone())))
            .min_by(|x, y| x.1.total_cmp(&y.1))
            .unwrap();
        best[role] = dirs[k];
        best_err[role] = e;
    }
    let before = 0.5 * (median(&mut current[0]) + median(&mut current[1]));
    (best[0], best[1], before, 0.5 * (best_err[0] + best_err[1]))
}

/// Two-bone IK (same rule as the posture model).
fn two_bone(root: V3, end: V3, a: f64, b: f64, pole: V3) -> V3 {
    let d_vec = v_sub(end, root);
    let d = (d_vec[0] * d_vec[0] + d_vec[1] * d_vec[1] + d_vec[2] * d_vec[2])
        .sqrt()
        .clamp(1e-6, a + b - 1e-6);
    let axis = v_unit(d_vec);
    let x = (a * a - b * b + d * d) / (2.0 * d);
    let h = (a * a - x * x).max(0.0).sqrt();
    let pd = pole[0] * axis[0] + pole[1] * axis[1] + pole[2] * axis[2];
    let side = v_unit([
        pole[0] - pd * axis[0],
        pole[1] - pd * axis[1],
        pole[2] - pd * axis[2],
    ]);
    [
        root[0] + axis[0] * x + side[0] * h,
        root[1] + axis[1] * x + side[1] * h,
        root[2] + axis[2] * x + side[2] * h,
    ]
}

fn solve3(mut m: [[f64; 3]; 3], mut v: [f64; 3]) -> [f64; 3] {
    for col in 0..3 {
        let piv = (col..3)
            .max_by(|&i, &j| m[i][col].abs().total_cmp(&m[j][col].abs()))
            .unwrap_or(col);
        m.swap(col, piv);
        v.swap(col, piv);
        if m[col][col].abs() < 1e-12 {
            return [f64::NAN; 3];
        }
        for row in 0..3 {
            if row != col {
                let f = m[row][col] / m[col][col];
                for k in 0..3 {
                    m[row][k] -= f * m[col][k];
                }
                v[row] -= f * v[col];
            }
        }
    }
    [v[0] / m[0][0], v[1] / m[1][1], v[2] / m[2][2]]
}

fn load(dir: &Path) -> Result<Vec<Frame>, String> {
    let read = |name: &str| -> Result<Value, String> {
        let text = fs::read_to_string(dir.join(name))
            .map_err(|e| format!("{}: {e}", dir.join(name).display()))?;
        serde_json::from_str(&text).map_err(|e| format!("{name}: {e}"))
    };
    let labels = read("ski2dpose_labels.json")?;
    let info = read("ski2dpose_info.json")?;
    let mut frames = Vec::new();
    for (video, splits) in labels.as_object().ok_or("labels: not an object")? {
        let discipline = info[video]["video_info"]["type"]
            .as_str()
            .unwrap_or("?")
            .to_string();
        for (split, images) in splits.as_object().ok_or("labels: bad split")? {
            for (id, im) in images.as_object().ok_or("labels: bad images")? {
                let ann = im["annotation"].as_array().ok_or("labels: no annotation")?;
                if ann.len() != 24 {
                    continue;
                }
                let mut points = [([0.0, 0.0], false); 24];
                for (j, a) in ann.iter().enumerate() {
                    let x = a[0].as_f64().unwrap_or(0.0) * ASPECT;
                    let y = a[1].as_f64().unwrap_or(0.0);
                    points[j] = ([x, y], a[2].as_f64().unwrap_or(0.0) > 0.5);
                }
                frames.push(Frame {
                    video: video.clone(),
                    split: split.clone(),
                    id: id.clone(),
                    discipline: discipline.clone(),
                    points,
                });
            }
        }
    }
    frames.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(frames)
}

fn median(v: &mut [f64]) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        0.5 * (v[n / 2 - 1] + v[n / 2])
    }
}

/// Upright camera above the snow, for a scenario's slope (slope frame: y down the fall line,
/// z out of the snow).
fn constraints(sc: &Scenario) -> fit::Constraints {
    let a = sc.variants[0].1.slope;
    fit::Constraints {
        up: [0.0, -a.sin(), a.cos()],
        snow_normal: [0.0, 0.0, 1.0],
        roll_free: 15f64.to_radians(),
    }
}

fn scenario_for(discipline: &str) -> usize {
    match discipline {
        "Slalom" | "Combined Slalom" => 2,
        _ => 1,
    }
}

fn draw_line(img: &mut RgbImage, a: V2, b: V2, colour: Rgb<u8>, width: i32) {
    let (w, h) = (img.width() as f64, img.height() as f64);
    let to_px = |p: V2| (p[0] / ASPECT * w, p[1] * h);
    let (a, b) = (to_px(a), to_px(b));
    let steps = ((b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil() as usize).max(1);
    for k in 0..=steps {
        let t = k as f64 / steps as f64;
        let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        for dx in -width / 2..=width / 2 {
            for dy in -width / 2..=width / 2 {
                let (px, py) = (x as i64 + dx as i64, y as i64 + dy as i64);
                if px >= 0 && py >= 0 && (px as u32) < img.width() && (py as u32) < img.height() {
                    img.put_pixel(px as u32, py as u32, colour);
                }
            }
        }
    }
}

fn overlay(
    dir: &Path,
    out: &Path,
    frame: &Frame,
    fits: &[(&Candidate, &Match, Rgb<u8>)],
) -> Result<PathBuf, String> {
    let path = dir
        .join("Images_webp")
        .join(&frame.video)
        .join(&frame.split)
        .join(format!("{}.webp", frame.id));
    let mut img = image::open(&path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .to_rgb8();
    for (cand, m, colour) in fits {
        let proj: Vec<V2> = cand.points.iter().map(|&p| m.cam.project(p)).collect();
        for &(a, b) in &BONES {
            draw_line(&mut img, proj[a], proj[b], *colour, 3);
        }
    }
    for &(a, b) in &BONES {
        let (pa, pb) = (frame.points[a], frame.points[b]);
        if pa.1 && pb.1 {
            draw_line(&mut img, pa.0, pb.0, Rgb([40, 220, 60]), 2);
        }
    }
    let file = out.join(format!("{}.png", frame.id));
    img.save(&file)
        .map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(file)
}

/// Stance widths tried by the sweep (m between the feet across the snow).
const STANCES: [f64; 7] = [0.16, 0.22, 0.28, 0.34, 0.40, 0.46, 0.52];

/// Refit every frame with posture v2 at each stance width; report the errors and which width each
/// frame fits best.
fn stance_sweep(
    rep: &mut String,
    frames: &[Frame],
    scenarios: &[Scenario],
    rules: &Rules,
    body: &Body,
) {
    let groups: [(&str, &[usize]); 4] = [
        ("knees", &[11, 14]),
        ("ankles", &[12, 15]),
        ("skis", &[16, 17, 18, 19, 20, 21, 22, 23]),
        ("hips", &[10, 13]),
    ];
    // results[w][frame]
    let results: Vec<Vec<Option<Match>>> = STANCES
        .iter()
        .map(|&w| {
            let b = Body {
                stance_width: w,
                ..body.clone()
            };
            let pools: Vec<Vec<Candidate>> = scenarios
                .iter()
                .map(|sc| candidates(sc, rules, &b, 4))
                .collect();
            frames
                .iter()
                .map(|f| {
                    let k = scenario_for(&f.discipline);
                    best_match(f, &pools[k], &constraints(&scenarios[k]))
                })
                .collect()
        })
        .collect();
    let ok: Vec<usize> = (0..frames.len())
        .filter(|&i| results.iter().all(|r| r[i].is_some()))
        .collect();

    let _ = writeln!(
        rep,
        "\n## Stance width sweep (posture v2, median cm)\n\nThe same fit with the feet set \
         further apart across the snow. Body default: {:.2} m.\n",
        body.stance_width
    );
    let header: Vec<String> = STANCES.iter().map(|w| format!("{w:.2} m")).collect();
    let _ = writeln!(rep, "| | {} |", header.join(" | "));
    let _ = writeln!(rep, "|---|{}", "---|".repeat(STANCES.len()));
    for d in ["Giant Slalom", "Slalom", "Super G", "all"] {
        let cells: Vec<String> = results
            .iter()
            .map(|r| {
                let mut v: Vec<f64> = ok
                    .iter()
                    .filter(|&&i| d == "all" || frames[i].discipline == d)
                    .map(|&i| r[i].as_ref().unwrap().mean_m * 100.0)
                    .collect();
                format!("{:.2}", median(&mut v))
            })
            .collect();
        let _ = writeln!(rep, "| {d}, per frame | {} |", cells.join(" | "));
    }
    for (g, joints) in groups {
        let cells: Vec<String> = results
            .iter()
            .map(|r| {
                let mut v: Vec<f64> = ok
                    .iter()
                    .flat_map(|&i| {
                        let m = r[i].as_ref().unwrap();
                        joints.iter().filter_map(move |&j| m.resid_m[j])
                    })
                    .map(|x| x * 100.0)
                    .collect();
                format!("{:.1}", median(&mut v))
            })
            .collect();
        let _ = writeln!(rep, "| {g}, all frames | {} |", cells.join(" | "));
    }

    let _ = writeln!(
        rep,
        "\nFrames whose best fit is at each width (posture v2):\n"
    );
    let _ = writeln!(rep, "| | {} |", header.join(" | "));
    let _ = writeln!(rep, "|---|{}", "---|".repeat(STANCES.len()));
    for d in ["Giant Slalom", "Slalom", "Super G", "all"] {
        let mut count = vec![0usize; STANCES.len()];
        for &i in ok
            .iter()
            .filter(|&&i| d == "all" || frames[i].discipline == d)
        {
            let best = (0..STANCES.len())
                .min_by(|&a, &b| {
                    let ea = results[a][i].as_ref().unwrap().mean_m;
                    let eb = results[b][i].as_ref().unwrap().mean_m;
                    ea.total_cmp(&eb)
                })
                .unwrap();
            count[best] += 1;
        }
        let cells: Vec<String> = count.iter().map(|c| c.to_string()).collect();
        let _ = writeln!(rep, "| {d} | {} |", cells.join(" | "));
    }
}

fn main() -> Result<(), String> {
    let mut data = PathBuf::from("data/ski2dpose");
    let mut out = PathBuf::from("data/validation");
    let mut n_overlays = 12usize;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let v = args.next().ok_or(format!("{a} needs a value"))?;
        match a.as_str() {
            "--data" => data = v.into(),
            "--out" => out = v.into(),
            "--overlays" => n_overlays = v.parse().map_err(|_| "--overlays: not a number")?,
            _ => return Err(format!("unknown option {a}")),
        }
    }
    let frames = load(&data)?;
    fs::create_dir_all(out.join("overlays")).map_err(|e| e.to_string())?;

    let body = Body::default();
    // Race-like settings: (label, km/h, slope °, ski radius m, peak edge °).
    let race = |label: &'static str, kmh: f64, slope: f64, sidecut: f64, edge: f64| {
        (
            label,
            Params {
                speed: kmh / 3.6,
                slope: deg(slope),
                sidecut_radius: sidecut,
                peak_edge: deg(edge),
                ..Params::default()
            },
        )
    };
    let scenarios = [
        Scenario {
            name: "free carve (36 km/h, 12°, 15 m ski, 60° edge)",
            variants: vec![("free 60°", Params::default())],
        },
        Scenario {
            name: "GS-like: 20° slope, 30 m ski; 50 km/h & 55° edge, 55 km/h & 60°, 60 km/h & 65°",
            variants: vec![
                race("GS 55°", 50.0, 20.0, 30.0, 55.0),
                race("GS 60°", 55.0, 20.0, 30.0, 60.0),
                race("GS 65°", 60.0, 20.0, 30.0, 65.0),
            ],
        },
        Scenario {
            name: "SL-like: 18° slope, 13 m ski; 32 km/h & 55° edge, 36 km/h & 62°, 40 km/h & 70°",
            variants: vec![
                race("SL 55°", 32.0, 18.0, 13.0, 55.0),
                race("SL 62°", 36.0, 18.0, 13.0, 62.0),
                race("SL 70°", 40.0, 18.0, 13.0, 70.0),
            ],
        },
    ];
    let v2 = Rules::default();
    let zero = [0.0; 4];
    let baseline = Rules {
        segments: SegmentData {
            knee_break: zero,
            hip_break: zero,
            spine_break: zero,
            pelvis_counter: zero,
            trunk_counter: zero,
        },
        outside_share_peak: 0.5,
        ..Rules::default()
    };
    let models = [
        ("posture v2", &v2),
        ("baseline: banked on both feet", &baseline),
    ];
    let pools: Vec<Vec<Vec<Candidate>>> = models
        .iter()
        .map(|(_, rules)| {
            scenarios
                .iter()
                .map(|sc| candidates(sc, rules, &body, 4))
                .collect()
        })
        .collect();

    // Per model: per-frame matches.
    let mut results: Vec<Vec<Option<Match>>> = Vec::new();
    for (mi, (name, _)) in models.iter().enumerate() {
        eprintln!("fitting {} frames with {name}…", frames.len());
        results.push(
            frames
                .iter()
                .map(|f| {
                    let k = scenario_for(&f.discipline);
                    best_match(f, &pools[mi][k], &constraints(&scenarios[k]))
                })
                .collect(),
        );
    }

    // Report.
    let mut rep = String::new();
    let _ = writeln!(rep, "# Ski 2DPose fit report\n");
    let _ = writeln!(
        rep,
        "Frames: {} (matched scenario per discipline). Pole baskets not fitted. Camera kept upright \
         (±15° roll) and above the snow.\n",
        frames.len()
    );
    for sc in &scenarios {
        let _ = writeln!(rep, "- scenario: {}", sc.name);
    }
    let disciplines: BTreeMap<&str, usize> = frames.iter().fold(BTreeMap::new(), |mut m, f| {
        *m.entry(f.discipline.as_str()).or_default() += 1;
        m
    });
    let _ = writeln!(
        rep,
        "\n## Mean joint error per frame (cm at the skier's scale)\n"
    );
    let _ = writeln!(
        rep,
        "| discipline | frames | {} median | {} median | v2 better in |",
        models[0].0, models[1].0
    );
    let _ = writeln!(rep, "|---|---|---|---|---|");
    for (d, _) in disciplines
        .iter()
        .map(|(d, n)| (*d, *n))
        .chain(std::iter::once(("all", 0)))
    {
        let idx: Vec<usize> = (0..frames.len())
            .filter(|&i| {
                (d == "all" || frames[i].discipline == d)
                    && results[0][i].is_some()
                    && results[1][i].is_some()
            })
            .collect();
        let mut a: Vec<f64> = idx
            .iter()
            .map(|&i| results[0][i].as_ref().unwrap().mean_m * 100.0)
            .collect();
        let mut b: Vec<f64> = idx
            .iter()
            .map(|&i| results[1][i].as_ref().unwrap().mean_m * 100.0)
            .collect();
        let better = idx
            .iter()
            .filter(|&&i| {
                results[0][i].as_ref().unwrap().mean_m < results[1][i].as_ref().unwrap().mean_m
            })
            .count();
        let _ = writeln!(
            rep,
            "| {d} | {} | {:.1} | {:.1} | {:.0}% |",
            idx.len(),
            median(&mut a),
            median(&mut b),
            100.0 * better as f64 / idx.len().max(1) as f64
        );
    }
    let _ = writeln!(rep, "\n## Median error by joint (cm), all fitted frames\n");
    let _ = writeln!(rep, "| joint | {} | {} |", models[0].0, models[1].0);
    let _ = writeln!(rep, "|---|---|---|");
    for (j, name) in JOINTS.iter().enumerate() {
        if !FIT[j] {
            continue;
        }
        let col = |m: usize| {
            let mut v: Vec<f64> = results[m]
                .iter()
                .flatten()
                .filter_map(|r| r.resid_m[j])
                .map(|d| d * 100.0)
                .collect();
            median(&mut v)
        };
        let _ = writeln!(rep, "| {name} | {:.1} | {:.1} |", col(0), col(1));
    }
    // Hand calibration from the posture v2 fits.
    let (h_out, h_in, used, before, after) = calibrate_hands(
        &frames,
        &results[0],
        &pools[0],
        (v2.hand_outside, v2.hand_inside),
    );
    let _ = writeln!(
        rep,
        "\n## Hand calibration (GS and slalom frames, posture v2 fits)\n"
    );
    let _ = writeln!(
        rep,
        "Hand offset from its shoulder in the trunk's frame (m): forward, down, out.\n"
    );
    let fmt3 = |v: [f64; 3]| format!("[{:.3}, {:.3}, {:.3}]", v[0], v[1], v[2]);
    let _ = writeln!(rep, "| hand | current rule | best fit |");
    let _ = writeln!(rep, "|---|---|---|");
    let _ = writeln!(
        rep,
        "| outside | {} | {} |",
        fmt3(v2.hand_outside),
        fmt3(h_out)
    );
    let _ = writeln!(
        rep,
        "| inside | {} | {} |",
        fmt3(v2.hand_inside),
        fmt3(h_in)
    );
    let _ = writeln!(
        rep,
        "\nHand observations used: {used}. Median hand error with cameras held fixed: {:.1} cm now, {:.1} cm with the fitted offsets.",
        before * 100.0,
        after * 100.0
    );

    let (e_out, e_in, e_before, e_after) = calibrate_elbows(&frames, &results[0], &pools[0], &body);
    let _ = writeln!(
        rep,
        "\nElbow bend direction (out, back, down): outside [{:.2}, {:.2}, {:.2}] (rule [{:.2}, {:.2}, {:.2}]), \
         inside [{:.2}, {:.2}, {:.2}] (rule [{:.2}, {:.2}, {:.2}]). Median elbow error {:.1} cm now, {:.1} cm \
         with these.",
        e_out[0], e_out[1], e_out[2], v2.elbow_outside[0], v2.elbow_outside[1], v2.elbow_outside[2],
        e_in[0], e_in[1], e_in[2], v2.elbow_inside[0], v2.elbow_inside[1], v2.elbow_inside[2],
        e_before * 100.0,
        e_after * 100.0
    );

    // Diagnostic: best error when only one phase's postures are allowed.
    let _ = writeln!(
        rep,
        "\n## Best fit when restricted to one phase (median cm, {})\n",
        models[0].0
    );
    let _ = writeln!(
        rep,
        "| discipline | initiation | shaping | finish | transition |"
    );
    let _ = writeln!(rep, "|---|---|---|---|---|");
    for d in ["Giant Slalom", "Slalom", "Super G"] {
        let k = scenario_for(d);
        let con = constraints(&scenarios[k]);
        let mut cells = Vec::new();
        for ph in ["initiation", "shaping", "finish", "transition"] {
            let sub: Vec<Candidate> = pools[0][k]
                .iter()
                .filter(|c| c.phase == ph)
                .cloned()
                .collect();
            let mut errs: Vec<f64> = frames
                .iter()
                .filter(|f| f.discipline == d)
                .filter_map(|f| best_match(f, &sub, &con))
                .map(|m| m.mean_m * 100.0)
                .collect();
            cells.push(format!("{:.1}", median(&mut errs)));
        }
        let _ = writeln!(rep, "| {d} | {} |", cells.join(" | "));
    }
    let _ = writeln!(
        rep,
        "\n## Which part of the turn the real frames match best ({})\n",
        models[0].0
    );
    let mut phases: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for (i, r) in results[0].iter().enumerate() {
        if let Some(m) = r {
            let c = &pools[0][scenario_for(&frames[i].discipline)][m.cand];
            *phases.entry((c.variant, c.phase)).or_default() += 1;
        }
    }
    let _ = writeln!(
        rep,
        "| settings | initiation | shaping | finish | transition |"
    );
    let _ = writeln!(rep, "|---|---|---|---|---|");
    let variants: std::collections::BTreeSet<&str> = phases.keys().map(|k| k.0).collect();
    for v in variants {
        let cell = |ph: &str| phases.get(&(v, ph)).copied().unwrap_or(0);
        let _ = writeln!(
            rep,
            "| {v} | {} | {} | {} | {} |",
            cell("initiation"),
            cell("shaping"),
            cell("finish"),
            cell("transition")
        );
    }

    // Stance width: refit posture v2 with the feet set wider or narrower apart.
    eprintln!("stance sweep…");
    stance_sweep(&mut rep, &frames, &scenarios, &v2, &body);

    // Overlays: evenly spread GS frames with most joints visible.
    let mut chosen: Vec<usize> = (0..frames.len())
        .filter(|&i| frames[i].discipline == "Giant Slalom" && results[0][i].is_some())
        .filter(|&i| frames[i].points.iter().filter(|p| p.1).count() >= 22)
        .collect();
    let stride = (chosen.len() / n_overlays.max(1)).max(1);
    chosen = chosen
        .into_iter()
        .step_by(stride)
        .take(n_overlays)
        .collect();
    let _ = writeln!(rep, "\n## Overlays\n\nGreen: hand annotation. Red: posture v2 best fit. Blue: baseline best fit.\n");
    for &i in &chosen {
        let f = &frames[i];
        let s = scenario_for(&f.discipline);
        let (m2, mb) = (
            results[0][i].as_ref().unwrap(),
            results[1][i].as_ref().unwrap(),
        );
        let fits = [
            (&pools[1][s][mb.cand], mb, Rgb([60, 110, 255])),
            (&pools[0][s][m2.cand], m2, Rgb([235, 40, 40])),
        ];
        match overlay(&data, &out.join("overlays"), f, &fits) {
            Ok(path) => {
                let _ = writeln!(
                    rep,
                    "- `{}`: v2 {:.1} cm ({} {} at {:.0}% of the loop), baseline {:.1} cm",
                    path.display(),
                    m2.mean_m * 100.0,
                    pools[0][s][m2.cand].variant,
                    pools[0][s][m2.cand].phase,
                    pools[0][s][m2.cand].loop_frac * 100.0,
                    mb.mean_m * 100.0
                );
            }
            Err(e) => eprintln!("overlay: {e}"),
        }
    }
    let report = out.join("report.md");
    fs::write(&report, &rep).map_err(|e| e.to_string())?;
    print!("{rep}");
    eprintln!("wrote {}", report.display());
    Ok(())
}
