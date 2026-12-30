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
    let k = find_span(pw.len() - 1, degree, u, knots);
    let mut new_knots = Vec::with_capacity(knots.len() + 1);
    new_knots.extend_from_slice(&knots[..=k]);
    new_knots.push(u);
    new_knots.extend_from_slice(&knots[(k + 1)..]);
    let new_pw = (0..=pw.len())
        .map(|i| boehm_pole(i, k, degree, u, knots, pw))
        .collect();
    (new_knots, new_pw)
}

fn boehm_pole(i: usize, k: usize, deg: usize, u: f64, knots: &[f64], pw: &[[f64; 4]]) -> [f64; 4] {
    if i <= k - deg {
        return pw[i];
    }
    if i > k {
        return pw[i - 1];
    }
    let denom = knots[i + deg] - knots[i];
    let alpha = if denom.abs() > crate::tolerances::MACHINE_GUARD_TOL {
        (u - knots[i]) / denom
    } else {
        0.0
    };
    [0, 1, 2, 3].map(|c| (1.0 - alpha) * pw[i - 1][c] + alpha * pw[i][c])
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
    let (ts, cum) = arc_length_table(curve, (fracs.len() * 8).max(128));
    let (t0, t1) = curve.domain();
    let total = *cum.last().unwrap_or(&0.0);
    fracs
        .iter()
        .map(|&f| invert_arc_fraction(curve, (&ts, &cum), (t0, t1, total), f.clamp(0.0, 1.0)))
        .collect()
}

fn arc_length_table(curve: &NurbsCurve3D, steps: usize) -> (Vec<f64>, Vec<f64>) {
    let (t0, t1) = curve.domain();
    let dt = (t1 - t0) / steps as f64;
    let (mut ts, mut cum) = (vec![t0], vec![0.0]);
    for i in 0..steps {
        let a = t0 + i as f64 * dt;
        ts.push(a + dt);
        cum.push(cum[i] + curve.arc_length_between(a, a + dt, 1));
    }
    (ts, cum)
}

fn invert_arc_fraction(
    curve: &NurbsCurve3D,
    (ts, cum): (&[f64], &[f64]),
    (t0, t1, total): (f64, f64, f64),
    fc: f64,
) -> f64 {
    if fc <= 0.0 || total <= GEOM_EPS {
        return t0;
    }
    if fc >= 1.0 {
        return t1;
    }
    let target = total * fc;
    let idx = cum.partition_point(|&s| s < target).clamp(1, cum.len() - 1);
    bisect_arc_interval(curve, ts[idx - 1], ts[idx], target - cum[idx - 1])
}

fn bisect_arc_interval(curve: &NurbsCurve3D, t_start: f64, mut hi: f64, rem: f64) -> f64 {
    let mut lo = t_start;
    for _ in 0..24 {
        let mid = 0.5 * (lo + hi);
        if curve.arc_length_between(t_start, mid, 1) < rem {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

pub(crate) fn closest_point_distance(curve: &NurbsCurve3D, target: [f64; 3], t_init: f64) -> f64 {
    closest_point(curve, target, t_init).1
}

/// The parameter of the point nearest to `target` from `t_init` on, and its distance.
pub(crate) fn closest_point(curve: &NurbsCurve3D, target: [f64; 3], t_init: f64) -> (f64, f64) {
    let (t0, t1) = curve.domain();
    let mut t = t_init.clamp(t0, t1);
    let mut best_d = vec3::dist(curve.eval(t), target);
    for _ in 0..6 {
        let d = curve.derivatives(t, 2);
        let diff = vec3::sub(d[0], target);
        let fpp = vec3::norm_sq(d[1]) + vec3::dot(diff, d[2]);
        if fpp.abs() <= GEOM_EPS {
            break;
        }
        let t_next = (t - vec3::dot(diff, d[1]) / fpp).clamp(t0, t1);
        let next_d = vec3::dist(curve.eval(t_next), target);
        if next_d >= best_d {
            break;
        }
        (best_d, t) = (next_d, t_next);
    }
    (t, best_d)
}
