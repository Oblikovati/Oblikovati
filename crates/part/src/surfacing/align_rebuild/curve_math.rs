// SPDX-License-Identifier: GPL-2.0-only
//! Internal homogeneous 4D knot insertion, Bezier elevation, arc-length inversion,
//! and closest-point distance helpers for M49 P2 curve editing (#4254).

use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::curves_math::find_span;
use crate::vec3;

pub(crate) const KNOT_EPS: f64 = 1e-12;
pub(crate) const GEOM_EPS: f64 = 1e-12;

pub(crate) fn to_homogeneous(curve: &NurbsCurve3D) -> Vec<[f64; 4]> {
    curve
        .control_points
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let w = curve.weights.as_ref().map_or(1.0, |ws| ws[i]);
            [p[0] * w, p[1] * w, p[2] * w, w]
        })
        .collect()
}

pub(crate) fn from_homogeneous(
    degree: usize,
    knots: Vec<f64>,
    pw: &[[f64; 4]],
    is_rational: bool,
) -> Result<NurbsCurve3D, String> {
    let mut cvs = Vec::with_capacity(pw.len());
    let mut weights = is_rational.then(|| Vec::with_capacity(pw.len()));
    for &h in pw {
        let w = h[3];
        if !w.is_finite() || w <= GEOM_EPS {
            return Err(format!("non-positive homogeneous weight {w}"));
        }
        cvs.push([h[0] / w, h[1] / w, h[2] / w]);
        if let Some(ref mut ws) = weights {
            ws.push(w);
        }
    }
    NurbsCurve3D::from_explicit(degree, cvs, weights, knots)
}

pub(crate) fn boehm_insert_once(
    degree: usize,
    knots: &[f64],
    pw: &[[f64; 4]],
    u: f64,
) -> (Vec<f64>, Vec<[f64; 4]>) {
    let n = pw.len();
    let k = find_span(n - 1, degree, u, knots);
    let mut new_knots = Vec::with_capacity(knots.len() + 1);
    new_knots.extend_from_slice(&knots[..=k]);
    new_knots.push(u);
    new_knots.extend_from_slice(&knots[(k + 1)..]);

    let mut new_pw = Vec::with_capacity(n + 1);
    for i in 0..=n {
        if i <= k - degree {
            new_pw.push(pw[i]);
        } else if i > k {
            new_pw.push(pw[i - 1]);
        } else {
            let denom = knots[i + degree] - knots[i];
            let alpha = if denom.abs() > crate::tolerances::MACHINE_GUARD_TOL {
                (u - knots[i]) / denom
            } else {
                0.0
            };
            let mut pt = [0.0; 4];
            for c in 0..4 {
                pt[c] = (1.0 - alpha) * pw[i - 1][c] + alpha * pw[i][c];
            }
            new_pw.push(pt);
        }
    }
    (new_knots, new_pw)
}

pub(crate) fn elevate_bezier_4d(bez: &[[f64; 4]], p: usize, delta: usize) -> Vec<[f64; 4]> {
    let mut cur = bez.to_vec();
    for deg in p..(p + delta) {
        let mut next = Vec::with_capacity(deg + 2);
        next.push(cur[0]);
        for i in 1..=deg {
            let alpha = i as f64 / (deg + 1) as f64;
            let mut pt = [0.0; 4];
            for c in 0..4 {
                pt[c] = alpha * cur[i - 1][c] + (1.0 - alpha) * cur[i][c];
            }
            next.push(pt);
        }
        next.push(cur[deg]);
        cur = next;
    }
    cur
}

pub(crate) fn compress_knots(knots: &[f64]) -> (Vec<f64>, Vec<usize>) {
    let mut unique: Vec<f64> = Vec::new();
    let mut mults: Vec<usize> = Vec::new();
    for &k in knots {
        if let Some(&last) = unique.last()
            && (k - last).abs() <= KNOT_EPS
        {
            if let Some(m) = mults.last_mut() {
                *m += 1;
            }
        } else {
            unique.push(k);
            mults.push(1);
        }
    }
    (unique, mults)
}

pub(crate) fn snap_to_existing_knot(knots: &[f64], u: f64) -> f64 {
    knots
        .iter()
        .copied()
        .find(|&kv| (kv - u).abs() <= KNOT_EPS)
        .unwrap_or(u)
}

pub(crate) fn count_knot_multiplicity(knots: &[f64], u: f64) -> usize {
    knots
        .iter()
        .filter(|&&kv| (kv - u).abs() <= KNOT_EPS)
        .count()
}

pub(crate) fn sample_curve_at_arc_fractions(curve: &NurbsCurve3D, fracs: &[f64]) -> Vec<[f64; 3]> {
    sample_curve_params_at_arc_fractions(curve, fracs)
        .into_iter()
        .map(|t| curve.eval(t))
        .collect()
}

pub(crate) fn sample_curve_params_at_arc_fractions(
    curve: &NurbsCurve3D,
    fracs: &[f64],
) -> Vec<f64> {
    let (t0, t1) = curve.domain();
    let table_steps = (fracs.len() * 8).max(128);
    let dt = (t1 - t0) / table_steps as f64;
    let mut ts = Vec::with_capacity(table_steps + 1);
    let mut cum = Vec::with_capacity(table_steps + 1);
    ts.push(t0);
    cum.push(0.0);
    for i in 0..table_steps {
        let a = t0 + i as f64 * dt;
        let b = a + dt;
        let seg = curve.arc_length_between(a, b, 1);
        ts.push(b);
        cum.push(cum[i] + seg);
    }
    let total_len = *cum.last().unwrap_or(&0.0);

    fracs
        .iter()
        .map(|&f| {
            let fc = f.clamp(0.0, 1.0);
            if fc <= 0.0 || total_len <= GEOM_EPS {
                return t0;
            }
            if fc >= 1.0 {
                return t1;
            }
            let target = total_len * fc;
            let idx = cum.partition_point(|&s| s < target).clamp(1, cum.len() - 1);
            let mut lo = ts[idx - 1];
            let mut hi = ts[idx];
            let base = cum[idx - 1];
            for _ in 0..24 {
                let mid = 0.5 * (lo + hi);
                let s = base + curve.arc_length_between(ts[idx - 1], mid, 1);
                if s < target {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            0.5 * (lo + hi)
        })
        .collect()
}

pub(crate) fn closest_point_distance(curve: &NurbsCurve3D, target: [f64; 3], t_init: f64) -> f64 {
    let (t0, t1) = curve.domain();
    let mut t = t_init.clamp(t0, t1);
    let mut best_d = vec3::dist(curve.eval(t), target);
    for _ in 0..6 {
        let d = curve.derivatives(t, 2);
        let diff = vec3::sub(d[0], target);
        let fp = vec3::dot(diff, d[1]);
        let fpp = vec3::norm_sq(d[1]) + vec3::dot(diff, d[2]);
        if fpp.abs() <= GEOM_EPS {
            break;
        }
        let t_next = (t - fp / fpp).clamp(t0, t1);
        let next_d = vec3::dist(curve.eval(t_next), target);
        if next_d < best_d {
            best_d = next_d;
            t = t_next;
        } else {
            break;
        }
    }
    best_d
}
