//! Fit a 3D skeleton to 2D image points with an unknown camera (weak perspective):
//! `y ≈ s · R₂ · x + t`, where `R₂` is the top two rows of a rotation.
//!
//! Start from the closed-form orthogonal Procrustes solution, then refine rotation and scale with
//! a few damped Gauss–Newton steps. The translation is always the optimal one for the current
//! rotation and scale.

#![allow(clippy::needless_range_loop)] // small fixed-size matrix code reads clearest with indices

pub type V3 = [f64; 3];
pub type V2 = [f64; 2];
type M3 = [[f64; 3]; 3];

/// Camera found by the fit.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub r: M3,
    pub s: f64,
    pub t: V2,
}

impl Camera {
    pub fn project(&self, x: V3) -> V2 {
        let r = &self.r;
        [
            self.s * (r[0][0] * x[0] + r[0][1] * x[1] + r[0][2] * x[2]) + self.t[0],
            self.s * (r[1][0] * x[0] + r[1][1] * x[1] + r[1][2] * x[2]) + self.t[1],
        ]
    }
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize(a: V3) -> V3 {
    let n = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-12);
    [a[0] / n, a[1] / n, a[2] / n]
}

fn matmul(a: &M3, b: &M3) -> M3 {
    let mut c = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            c[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    c
}

/// Rotation matrix for the rotation vector `w` (Rodrigues).
fn rodrigues(w: V3) -> M3 {
    let th = (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt();
    if th < 1e-12 {
        return [[1.0, -w[2], w[1]], [w[2], 1.0, -w[0]], [-w[1], w[0], 1.0]];
    }
    let k = [w[0] / th, w[1] / th, w[2] / th];
    let (s, c) = th.sin_cos();
    let v = 1.0 - c;
    [
        [
            c + k[0] * k[0] * v,
            k[0] * k[1] * v - k[2] * s,
            k[0] * k[2] * v + k[1] * s,
        ],
        [
            k[1] * k[0] * v + k[2] * s,
            c + k[1] * k[1] * v,
            k[1] * k[2] * v - k[0] * s,
        ],
        [
            k[2] * k[0] * v - k[1] * s,
            k[2] * k[1] * v + k[0] * s,
            c + k[2] * k[2] * v,
        ],
    ]
}

/// What a real camera must satisfy. Broadcast and pan-tilt cameras are upright (the world's
/// vertical points up in the image) and above the snow.
#[derive(Clone, Copy, Debug)]
pub struct Constraints {
    /// World "up" (against gravity), in the skeleton's frame.
    pub up: V3,
    /// Snow-surface normal, in the skeleton's frame.
    pub snow_normal: V3,
    /// Roll allowed without penalty (rad).
    pub roll_free: f64,
}

/// Camera roll: angle between the projected world "up" and the image's up direction (rad).
pub fn roll(r: &M3, up: V3) -> f64 {
    let vx = r[0][0] * up[0] + r[0][1] * up[1] + r[0][2] * up[2];
    let vy = r[1][0] * up[0] + r[1][1] * up[1] + r[1][2] * up[2];
    vx.atan2(-vy)
}

/// Penalty in the same units as the squared residuals: each 10° of roll beyond the free range, or
/// each 0.1 of the viewing direction pointing out of the snow, costs like a residual of 5% of the
/// skier's size at every joint.
fn penalty(r: &M3, s: f64, n: usize, c: &Constraints) -> f64 {
    let unit = n as f64 * (s * 0.05 * 1.8).powi(2);
    let excess = (roll(r, c.up).abs() - c.roll_free).max(0.0) / 10f64.to_radians();
    let view = r[2];
    let below =
        ((view[0] * c.snow_normal[0] + view[1] * c.snow_normal[1] + view[2] * c.snow_normal[2])
            + 0.02)
            .max(0.0)
            / 0.1;
    unit * (excess * excess + below * below)
}

/// A roll-free camera looking along `view` (flipped to look down onto the snow if needed).
fn upright_camera(view: V3, c: &Constraints) -> M3 {
    let dn = view[0] * c.snow_normal[0] + view[1] * c.snow_normal[1] + view[2] * c.snow_normal[2];
    let view = if dn > 0.0 {
        normalize([
            view[0] - 2.0 * dn * c.snow_normal[0],
            view[1] - 2.0 * dn * c.snow_normal[1],
            view[2] - 2.0 * dn * c.snow_normal[2],
        ])
    } else {
        view
    };
    let du = view[0] * c.up[0] + view[1] * c.up[1] + view[2] * c.up[2];
    let down = normalize([
        -c.up[0] + du * view[0],
        -c.up[1] + du * view[1],
        -c.up[2] + du * view[2],
    ]);
    let right = cross(down, view);
    [right, down, view]
}

/// Sum of squared residuals for rotation `r` and scale `s`, with the best translation.
fn cost(r: &M3, s: f64, a: &[V3], b: &[V2]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(x, y)| {
            let p0 = s * (r[0][0] * x[0] + r[0][1] * x[1] + r[0][2] * x[2]) - y[0];
            let p1 = s * (r[1][0] * x[0] + r[1][1] * x[1] + r[1][2] * x[2]) - y[1];
            p0 * p0 + p1 * p1
        })
        .sum()
}

/// Initial rotation from the polar decomposition of the 3×2 cross-covariance.
fn procrustes(a: &[V3], b: &[V2]) -> M3 {
    // C = Σ a bᵀ (3×2). R₂ = (C (CᵀC)^(-1/2))ᵀ.
    let mut c = [[0.0; 2]; 3];
    for (x, y) in a.iter().zip(b) {
        for i in 0..3 {
            for j in 0..2 {
                c[i][j] += x[i] * y[j];
            }
        }
    }
    let ctc = [
        [
            (0..3).map(|k| c[k][0] * c[k][0]).sum::<f64>(),
            (0..3).map(|k| c[k][0] * c[k][1]).sum::<f64>(),
        ],
        [0.0, (0..3).map(|k| c[k][1] * c[k][1]).sum::<f64>()],
    ];
    let (p, q, r) = (ctc[0][0], ctc[0][1], ctc[1][1]);
    // Eigen-decomposition of the symmetric 2×2 [[p q][q r]].
    let tr = p + r;
    let disc = ((p - r) * (p - r) / 4.0 + q * q).sqrt();
    let (l1, l2) = ((tr / 2.0 + disc).max(1e-12), (tr / 2.0 - disc).max(1e-12));
    let v1 = if q.abs() > 1e-12 {
        normalize2([l1 - r, q])
    } else if p >= r {
        [1.0, 0.0]
    } else {
        [0.0, 1.0]
    };
    let v2 = [-v1[1], v1[0]];
    // (CᵀC)^(-1/2) = Σ λ^(-1/2) v vᵀ.
    let mut inv = [[0.0; 2]; 2];
    for (l, v) in [(l1, v1), (l2, v2)] {
        for i in 0..2 {
            for j in 0..2 {
                inv[i][j] += v[i] * v[j] / l.sqrt();
            }
        }
    }
    let mut r1 = [0.0; 3];
    let mut r2 = [0.0; 3];
    for k in 0..3 {
        r1[k] = c[k][0] * inv[0][0] + c[k][1] * inv[1][0];
        r2[k] = c[k][0] * inv[0][1] + c[k][1] * inv[1][1];
    }
    let r1 = normalize(r1);
    // Re-orthogonalise r2 against r1.
    let d = r1[0] * r2[0] + r1[1] * r2[1] + r1[2] * r2[2];
    let r2 = normalize([r2[0] - d * r1[0], r2[1] - d * r1[1], r2[2] - d * r1[2]]);
    [r1, r2, cross(r1, r2)]
}

fn normalize2(a: V2) -> V2 {
    let n = (a[0] * a[0] + a[1] * a[1]).sqrt().max(1e-12);
    [a[0] / n, a[1] / n]
}

fn best_scale(r: &M3, a: &[V3], b: &[V2]) -> f64 {
    let (mut num, mut den) = (0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        let p0 = r[0][0] * x[0] + r[0][1] * x[1] + r[0][2] * x[2];
        let p1 = r[1][0] * x[0] + r[1][1] * x[1] + r[1][2] * x[2];
        num += p0 * y[0] + p1 * y[1];
        den += p0 * p0 + p1 * p1;
    }
    (num / den.max(1e-12)).max(1e-9)
}

/// Fit the camera. `refine` = number of Gauss–Newton steps (0 for the quick closed-form fit).
/// With constraints, the fit starts from an upright camera above the snow and is penalised for
/// leaving that. Returns the camera and the root-mean-square residual (penalty excluded) in image
/// units.
pub fn fit(x: &[V3], y: &[V2], refine: usize, con: Option<&Constraints>) -> (Camera, f64) {
    let n = x.len() as f64;
    let xm = x.iter().fold([0.0; 3], |m, p| {
        [m[0] + p[0] / n, m[1] + p[1] / n, m[2] + p[2] / n]
    });
    let ym = y
        .iter()
        .fold([0.0; 2], |m, p| [m[0] + p[0] / n, m[1] + p[1] / n]);
    let a: Vec<V3> = x
        .iter()
        .map(|p| [p[0] - xm[0], p[1] - xm[1], p[2] - xm[2]])
        .collect();
    let b: Vec<V2> = y.iter().map(|p| [p[0] - ym[0], p[1] - ym[1]]).collect();

    let total =
        |r: &M3, s: f64| cost(r, s, &a, &b) + con.map_or(0.0, |c| penalty(r, s, a.len(), c));
    let mut r = procrustes(&a, &b);
    if let Some(con) = con {
        r = upright_camera(r[2], con);
    }
    let mut s = best_scale(&r, &a, &b);
    let mut c = total(&r, s);
    let mut lambda = 1e-3;
    for _ in 0..refine {
        // Numerical gradient and Gauss–Newton approximation on (w, log s).
        let h = 1e-5;
        let eval = |dw: V3, ds: f64| {
            let rr = matmul(&rodrigues(dw), &r);
            total(&rr, s * ds.exp())
        };
        let mut g = [0.0; 4];
        let mut hess = [[0.0; 4]; 4];
        let params = |k: usize, e: f64| -> (V3, f64) {
            let mut w = [0.0; 3];
            let mut ds = 0.0;
            if k < 3 {
                w[k] = e;
            } else {
                ds = e;
            }
            (w, ds)
        };
        for i in 0..4 {
            let (wp, sp) = params(i, h);
            let (wm, sm) = params(i, -h);
            let (fp, fm) = (eval(wp, sp), eval(wm, sm));
            g[i] = (fp - fm) / (2.0 * h);
            hess[i][i] = (fp - 2.0 * c + fm) / (h * h);
        }
        for i in 0..4 {
            for j in (i + 1)..4 {
                let (wi, si) = params(i, h);
                let (wj, sj) = params(j, h);
                let wpp = [wi[0] + wj[0], wi[1] + wj[1], wi[2] + wj[2]];
                let fpp = eval(wpp, si + sj);
                let (fi, fj) = (eval(wi, si), eval(wj, sj));
                hess[i][j] = (fpp - fi - fj + c) / (h * h);
                hess[j][i] = hess[i][j];
            }
        }
        let mut improved = false;
        for _ in 0..6 {
            let mut m = hess;
            for (i, row) in m.iter_mut().enumerate() {
                row[i] += lambda * (1.0 + row[i].abs());
            }
            let Some(step) = solve4(m, g.map(|v| -v)) else {
                break;
            };
            let rr = matmul(&rodrigues([step[0], step[1], step[2]]), &r);
            let ss = s * step[3].exp();
            let cc = total(&rr, ss);
            if cc < c {
                (r, s, c) = (rr, ss, cc);
                lambda = (lambda * 0.3).max(1e-9);
                improved = true;
                break;
            }
            lambda *= 10.0;
        }
        if !improved {
            break;
        }
    }
    let t = [
        ym[0] - s * (r[0][0] * xm[0] + r[0][1] * xm[1] + r[0][2] * xm[2]),
        ym[1] - s * (r[1][0] * xm[0] + r[1][1] * xm[1] + r[1][2] * xm[2]),
    ];
    (Camera { r, s, t }, (cost(&r, s, &a, &b) / n).sqrt())
}

fn solve4(mut m: [[f64; 4]; 4], mut v: [f64; 4]) -> Option<[f64; 4]> {
    for col in 0..4 {
        let piv = (col..4).max_by(|&i, &j| m[i][col].abs().total_cmp(&m[j][col].abs()))?;
        if m[piv][col].abs() < 1e-14 {
            return None;
        }
        m.swap(col, piv);
        v.swap(col, piv);
        for row in 0..4 {
            if row != col {
                let f = m[row][col] / m[col][col];
                for k in col..4 {
                    m[row][k] -= f * m[col][k];
                }
                v[row] -= f * v[col];
            }
        }
    }
    Some([
        v[0] / m[0][0],
        v[1] / m[1][1],
        v[2] / m[2][2],
        v[3] / m[3][3],
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_a_known_camera() {
        let pts: Vec<V3> = vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.2, 0.1],
            [0.3, 1.1, -0.4],
            [-0.5, 0.4, 1.2],
            [0.8, -0.7, 0.5],
            [-0.9, -0.3, -0.6],
        ];
        let truth = Camera {
            r: rodrigues([0.4, -1.1, 0.7]),
            s: 0.37,
            t: [0.5, 0.2],
        };
        let img: Vec<V2> = pts.iter().map(|&p| truth.project(p)).collect();
        let (cam, rms) = fit(&pts, &img, 30, None);
        assert!(rms < 1e-6, "rms {rms}");
        assert!((cam.s - truth.s).abs() < 1e-5);
    }
}
