// SPDX-License-Identifier: GPL-2.0-only
//! Missing P2/P3 curve authoring & editing tools: reverse, fillet, break at inflections,
//! planarize, combine curves, stretch, project tangent, and least-squares fit
//! (Milestone M49 Step 6B-2, #4250, #4254, #4261).

pub use super::fillet::{CurveFilletResult, curve_fillet};
use super::math::{
    GEOM_EPS, approx_knots_piegl_969, best_fit_plane, centripetal_params, rotate_vector_minimal,
    validate_point,
};
use crate::surfacing::align_rebuild::detach_curve_at;
use crate::surfacing::blend_curve::CurveEnd;
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::curves_math::{basis_funs_ders, find_span, solve_linear_system_3d};
use crate::surfacing::tool_contract::ContinuityOrder;
use crate::vec3;
use serde::{Deserialize, Serialize};

const MIN_DEGREE: usize = 1;
const MAX_DEGREE: usize = 7;

/// Output of [`fit_curve_to_points`] with the fitted B-spline curve and deviation metrics.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurveFitReport {
    pub curve: NurbsCurve3D,
    /// Maximum Euclidean deviation from the input data points (database units `cm`).
    pub max_deviation: f64,
    /// Root-mean-square Euclidean deviation from the input data points (database units `cm`).
    pub rms_deviation: f64,
}

/// Reverse the parameterization of `curve` (`u' = t_min + t_max - u`, i.e. `1 - u` on `[0, 1]`),
/// preserving exact geometry to `< 1e-12`.
/// Example: `let rev = reverse_curve(&curve);`.
pub fn reverse_curve(curve: &NurbsCurve3D) -> NurbsCurve3D {
    let (t_min, t_max) = curve.domain();
    let sum = t_min + t_max;
    let mut control_points = curve.control_points.clone();
    control_points.reverse();
    let weights = curve.weights.as_ref().map(|ws| {
        let mut rev = ws.clone();
        rev.reverse();
        rev
    });
    let mut knots: Vec<f64> = curve.knots.iter().rev().map(|&k| sum - k).collect();
    if let Some(first) = knots.first_mut() {
        *first = t_min;
    }
    if let Some(last) = knots.last_mut() {
        *last = t_max;
    }
    NurbsCurve3D {
        degree: curve.degree,
        control_points,
        weights,
        knots,
        periodic: curve.periodic,
    }
}

/// Locate curvature inflection parameters (signed-curvature / torsion zero crossings refined by
/// bisection) and split `curve` cleanly via `detach_curve_at`.
/// Example: `let segs = break_curve_at_inflections(&s_curve, 64)?;`.
pub fn break_curve_at_inflections(
    curve: &NurbsCurve3D,
    samples: usize,
) -> Result<Vec<NurbsCurve3D>, String> {
    let (t0, t1) = curve.domain();
    let span = t1 - t0;
    if span <= GEOM_EPS {
        return Err("curve has degenerate parameter domain".into());
    }
    let n = samples.max(16);
    let (origin, n_hat) = best_fit_plane(&curve.control_points)?;
    let max_oop = curve
        .control_points
        .iter()
        .map(|&p| vec3::dot(vec3::sub(p, origin), n_hat).abs())
        .fold(0.0_f64, f64::max);
    let planar = max_oop <= crate::tolerances::COARSE_SOLVER_TOL;

    let indicator = |t: f64| -> f64 {
        let d = curve.derivatives(t, 3);
        let speed = vec3::norm(d[1]);
        if speed <= GEOM_EPS {
            return 0.0;
        }
        let cross = vec3::cross(d[1], d[2]);
        if planar {
            vec3::dot(cross, n_hat) / (speed * speed * speed)
        } else {
            let cross_sq = vec3::norm_sq(cross);
            if cross_sq <= crate::tolerances::SUB_MACHINE_TOL {
                0.0
            } else {
                vec3::dot(cross, d[3]) / cross_sq
            }
        }
    };

    let margin = crate::tolerances::GEOMETRIC_COINCIDENCE_TOL * span;
    let mut roots: Vec<f64> = Vec::new();
    let mut last_nonzero: Option<(f64, f64)> = None;
    for i in 0..=n {
        let curr_t = t0 + margin + (span - 2.0 * margin) * (i as f64 / n as f64);
        let curr_v = indicator(curr_t);
        if !curr_v.is_finite() || curr_v.abs() <= crate::tolerances::SINGULARITY_TOL {
            continue;
        }
        if let Some((prev_t, prev_v)) = last_nonzero
            && prev_v * curr_v < 0.0
        {
            let mut lo = prev_t;
            let mut hi = curr_t;
            let mut v_lo = prev_v;
            for _ in 0..56 {
                let mid = 0.5 * (lo + hi);
                let v_mid = indicator(mid);
                if v_lo * v_mid <= 0.0 {
                    hi = mid;
                } else {
                    lo = mid;
                    v_lo = v_mid;
                }
            }
            let root = 0.5 * (lo + hi);
            if roots
                .last()
                .is_none_or(|&r| (root - r).abs() > crate::tolerances::COARSE_SOLVER_TOL * span)
            {
                roots.push(root);
            }
        }
        last_nonzero = Some((curr_t, curr_v));
    }

    if roots.is_empty() {
        return Ok(vec![curve.clone()]);
    }
    let mut segments = Vec::with_capacity(roots.len() + 1);
    let mut remaining = curve.clone();
    for u in roots {
        let (left, right) = detach_curve_at(&remaining, u)?;
        segments.push(left);
        remaining = right;
    }
    segments.push(remaining);
    Ok(segments)
}

/// Project `curve` control points onto an explicit plane or the best-fit PCA plane.
/// Example: `let flat = planarize_curve(&curve, None, Some([0.0, 0.0, 1.0]))?;`.
pub fn planarize_curve(
    curve: &NurbsCurve3D,
    plane_origin: Option<[f64; 3]>,
    plane_normal: Option<[f64; 3]>,
) -> Result<NurbsCurve3D, String> {
    let (pca_origin, pca_normal) = best_fit_plane(&curve.control_points)?;
    let origin = match plane_origin {
        Some(o) => {
            validate_point(o, "plane_origin")?;
            o
        }
        None => pca_origin,
    };
    let n_hat = match plane_normal {
        Some(n) => {
            validate_point(n, "plane_normal")?;
            vec3::normalize(n, GEOM_EPS)
                .ok_or_else(|| "plane_normal must be non-zero".to_string())?
        }
        None => pca_normal,
    };

    let projected: Vec<[f64; 3]> = curve
        .control_points
        .iter()
        .map(|&p| {
            let d = vec3::dot(vec3::sub(p, origin), n_hat);
            vec3::sub(p, vec3::scale(n_hat, d))
        })
        .collect();
    let mut out = NurbsCurve3D::from_explicit(
        curve.degree,
        projected,
        curve.weights.clone(),
        curve.knots.clone(),
    )?;
    out.periodic = curve.periodic;
    Ok(out)
}

/// Alias Combine Curves: extrude `curve_xy` along `dir_a` and `curve_xz` along `dir_b`
/// and interpolate their exact 3D spatial intersection curve.
/// Example: `let c3d = combine_curves(&c_xy, [0.,0.,1.], &c_xz, [0.,1.,0.], 32)?;`.
pub fn combine_curves(
    curve_xy: &NurbsCurve3D,
    dir_a: [f64; 3],
    curve_xz: &NurbsCurve3D,
    dir_b: [f64; 3],
    samples: usize,
) -> Result<NurbsCurve3D, String> {
    validate_point(dir_a, "dir_a")?;
    validate_point(dir_b, "dir_b")?;
    let a = vec3::normalize(dir_a, GEOM_EPS).ok_or_else(|| "dir_a must be non-zero".to_string())?;
    let b = vec3::normalize(dir_b, GEOM_EPS).ok_or_else(|| "dir_b must be non-zero".to_string())?;
    let c_raw = vec3::cross(a, b);
    let c_hat = vec3::normalize(c_raw, crate::tolerances::GEOMETRIC_COINCIDENCE_TOL)
        .ok_or_else(|| "combine_curves projection directions must not be parallel".to_string())?;
    let ab = vec3::dot(a, b);
    let denom = 1.0 - ab * ab;

    let (ua0, ua1) = curve_xy.domain();
    let (ub0, ub1) = curve_xz.domain();
    let n = samples.max(4);
    let table_n = (n * 4).max(64);

    let mut b_table = Vec::with_capacity(table_n + 1);
    let mut b_min = f64::INFINITY;
    let mut b_max = f64::NEG_INFINITY;
    for j in 0..=table_n {
        let v = ub0 + (ub1 - ub0) * (j as f64 / table_n as f64);
        let cv = vec3::dot(curve_xz.eval(v), c_hat);
        b_min = b_min.min(cv);
        b_max = b_max.max(cv);
        b_table.push((v, cv));
    }

    let mut a_in_range: Vec<f64> = Vec::new();
    for i in 0..=table_n {
        let u = ua0 + (ua1 - ua0) * (i as f64 / table_n as f64);
        let ca = vec3::dot(curve_xy.eval(u), c_hat);
        if ca >= b_min - crate::tolerances::DIRECTION_TOL
            && ca <= b_max + crate::tolerances::DIRECTION_TOL
        {
            a_in_range.push(u);
        }
    }
    if a_in_range.len() < 2 {
        return Err("curves have no overlapping projection along shared axis".into());
    }
    let u_start = a_in_range[0];
    let u_end = *a_in_range.last().unwrap_or(&u_start);
    let mut points = Vec::with_capacity(n);
    for i in 0..n {
        let u = u_start + (u_end - u_start) * (i as f64 / (n - 1) as f64);
        let pa = curve_xy.eval(u);
        let target_c = vec3::dot(pa, c_hat).clamp(b_min, b_max);
        let v = solve_curve_coord(curve_xz, c_hat, target_c, &b_table)?;
        let pb = curve_xz.eval(v);
        let d = vec3::sub(pb, pa);
        let s = (vec3::dot(d, a) - ab * vec3::dot(d, b)) / denom;
        points.push(vec3::add(pa, vec3::scale(a, s)));
    }
    let degree = 3.min(points.len() - 1);
    NurbsCurve3D::interpolate_edit_points(degree, &points)
}

fn solve_curve_coord(
    curve: &NurbsCurve3D,
    axis: [f64; 3],
    target: f64,
    table: &[(f64, f64)],
) -> Result<f64, String> {
    let mut bracket: Option<(f64, f64, f64)> = None;
    for pair in table.windows(2) {
        let (v0, c0) = pair[0];
        let (v1, c1) = pair[1];
        let d0 = c0 - target;
        let d1 = c1 - target;
        if d0.abs() <= crate::tolerances::SUB_PARAMETRIC_TOL {
            return Ok(v0);
        }
        if d0 * d1 <= 0.0 {
            bracket = Some((v0, v1, d0));
            break;
        }
    }
    let (mut lo, mut hi, mut f_lo) = match bracket {
        Some(b) => b,
        None => {
            let best = table
                .iter()
                .min_by(|a, b| (a.1 - target).abs().total_cmp(&(b.1 - target).abs()))
                .ok_or_else(|| "empty curve table".to_string())?;
            return Ok(best.0);
        }
    };
    for _ in 0..56 {
        let mid = 0.5 * (lo + hi);
        let f_mid = vec3::dot(curve.eval(mid), axis) - target;
        if f_lo * f_mid <= 0.0 {
            hi = mid;
        } else {
            lo = mid;
            f_lo = f_mid;
        }
    }
    Ok(0.5 * (lo + hi))
}

/// Apply a similarity transform (translate + minimal rotation + uniform scale) mapping
/// `curve`'s endpoints to `(new_start, new_end)` while preserving interior shape.
/// Example: `let moved = stretch_curve(&curve, [0.,0.,0.], [10.,5.,0.])?;`.
pub fn stretch_curve(
    curve: &NurbsCurve3D,
    new_start: [f64; 3],
    new_end: [f64; 3],
) -> Result<NurbsCurve3D, String> {
    validate_point(new_start, "new_start")?;
    validate_point(new_end, "new_end")?;
    let (t0, t1) = curve.domain();
    let old_start = curve.eval(t0);
    let old_end = curve.eval(t1);
    let old_vec = vec3::sub(old_end, old_start);
    let new_vec = vec3::sub(new_end, new_start);
    let old_len = vec3::norm(old_vec);
    let new_len = vec3::norm(new_vec);
    if old_len <= GEOM_EPS {
        return Err("cannot stretch a closed or zero-chord curve".into());
    }
    if new_len <= GEOM_EPS {
        return Err("new_start and new_end must not coincide".into());
    }
    let old_dir = vec3::scale(old_vec, 1.0 / old_len);
    let new_dir = vec3::scale(new_vec, 1.0 / new_len);
    let scale = new_len / old_len;

    let cvs: Vec<[f64; 3]> = curve
        .control_points
        .iter()
        .map(|&p| {
            let rel = vec3::sub(p, old_start);
            let rot = rotate_vector_minimal(rel, old_dir, new_dir);
            vec3::add(new_start, vec3::scale(rot, scale))
        })
        .collect();
    let mut out = NurbsCurve3D::from_explicit(
        curve.degree,
        cvs,
        curve.weights.clone(),
        curve.knots.clone(),
    )?;
    out.periodic = curve.periodic;
    Ok(out)
}

/// Align the endpoint tangent (`G1Tangent`) or curvature (`G2Curvature`) of `curve` at `end`
/// to `target_tangent` without moving the endpoint position.
/// Example: `let aligned = project_tangent(&curve, CurveEnd::Start, [1.,0.,0.], ContinuityOrder::G1Tangent)?;`.
pub fn project_tangent(
    curve: &NurbsCurve3D,
    end: CurveEnd,
    target_tangent: [f64; 3],
    continuity: ContinuityOrder,
) -> Result<NurbsCurve3D, String> {
    validate_point(target_tangent, "target_tangent")?;
    let t_hat = vec3::normalize(target_tangent, GEOM_EPS)
        .ok_or_else(|| "target_tangent must be non-zero".to_string())?;
    if matches!(
        continuity,
        ContinuityOrder::G0Position | ContinuityOrder::FreeBoundary
    ) {
        return Ok(curve.clone());
    }
    let n = curve.control_points.len();
    if n < 2 {
        return Err("curve must have at least 2 control points".into());
    }
    let align_g2 = matches!(
        continuity,
        ContinuityOrder::G2Curvature
            | ContinuityOrder::ImpliedCurvature
            | ContinuityOrder::G3CurvatureRate
    );
    if align_g2 && (n < 3 || curve.degree < 2) {
        return Err("G2 project_tangent requires degree >= 2 and at least 3 control points".into());
    }

    let mut cvs = curve.control_points.clone();
    match end {
        CurveEnd::Start => {
            let p0 = cvs[0];
            let l1 = vec3::dist(cvs[1], p0).max(1e-3);
            cvs[1] = vec3::add(p0, vec3::scale(t_hat, l1));
            if align_g2 {
                let s2 = vec3::dot(vec3::sub(cvs[2], p0), t_hat).max(1.5 * l1);
                cvs[2] = vec3::add(p0, vec3::scale(t_hat, s2));
            }
        }
        CurveEnd::End => {
            let pn = cvs[n - 1];
            let l1 = vec3::dist(pn, cvs[n - 2]).max(1e-3);
            cvs[n - 2] = vec3::sub(pn, vec3::scale(t_hat, l1));
            if align_g2 {
                let s2 = vec3::dot(vec3::sub(pn, cvs[n - 3]), t_hat).max(1.5 * l1);
                cvs[n - 3] = vec3::sub(pn, vec3::scale(t_hat, s2));
            }
        }
    }
    let mut out = NurbsCurve3D::from_explicit(
        curve.degree,
        cvs,
        curve.weights.clone(),
        curve.knots.clone(),
    )?;
    out.periodic = curve.periodic;
    Ok(out)
}

/// Fit a B-spline curve of `degree` with `num_ctrl` control points to `points` via global
/// least squares with fixed endpoints, returning the fitted curve and deviation report.
/// Example: `let report = fit_curve_to_points(&pts, 3, 6)?;`.
pub fn fit_curve_to_points(
    points: &[[f64; 3]],
    degree: usize,
    num_ctrl: usize,
) -> Result<CurveFitReport, String> {
    if !(MIN_DEGREE..=MAX_DEGREE).contains(&degree) {
        return Err(format!(
            "fit degree {degree} outside supported range {MIN_DEGREE}..={MAX_DEGREE}"
        ));
    }
    if num_ctrl < degree + 1 {
        return Err(format!(
            "fit degree {degree} requires at least {} control points, got {num_ctrl}",
            degree + 1
        ));
    }
    if points.len() < num_ctrl {
        return Err(format!(
            "need at least {num_ctrl} data points to fit {num_ctrl} control points, got {}",
            points.len()
        ));
    }
    let params = centripetal_params(points)?;
    let curve = if points.len() == num_ctrl {
        NurbsCurve3D::interpolate_edit_points(degree, points)?
    } else if num_ctrl == 2 {
        NurbsCurve3D::from_cvs(1, vec![points[0], points[points.len() - 1]], None)?
    } else {
        let knots = approx_knots_piegl_969(&params, degree, num_ctrl);
        let n_inner = num_ctrl - 2;
        let m = points.len();
        let p_start = points[0];
        let p_end = points[m - 1];
        let mut ntn = vec![vec![0.0_f64; n_inner]; n_inner];
        let mut ntr = vec![[0.0_f64; 3]; n_inner];
        let mut row = vec![0.0_f64; num_ctrl];
        for (&u, &q) in params[1..m - 1].iter().zip(&points[1..m - 1]) {
            row.fill(0.0);
            let span = find_span(num_ctrl - 1, degree, u, &knots);
            let basis = basis_funs_ders(span, u, degree, 0, &knots);
            for (j, &val) in basis[0].iter().enumerate() {
                row[span - degree + j] = val;
            }
            let rk = vec3::sub(
                vec3::sub(q, vec3::scale(p_start, row[0])),
                vec3::scale(p_end, row[num_ctrl - 1]),
            );
            for i in 0..n_inner {
                let ni = row[i + 1];
                if ni == 0.0 {
                    continue;
                }
                ntr[i] = vec3::add(ntr[i], vec3::scale(rk, ni));
                for j in 0..n_inner {
                    ntn[i][j] += ni * row[j + 1];
                }
            }
        }
        let inner = solve_linear_system_3d(ntn, ntr)?;
        let mut ctrl_pts = Vec::with_capacity(num_ctrl);
        ctrl_pts.push(p_start);
        ctrl_pts.extend(inner);
        ctrl_pts.push(p_end);
        NurbsCurve3D::from_explicit(degree, ctrl_pts, None, knots)?
    };

    let mut max_dev = 0.0_f64;
    let mut sum_sq = 0.0_f64;
    for (&u, &q) in params.iter().zip(points) {
        let d = vec3::dist(q, curve.eval(u));
        max_dev = max_dev.max(d);
        sum_sq += d * d;
    }
    let rms_dev = (sum_sq / points.len() as f64).sqrt();
    Ok(CurveFitReport {
        curve,
        max_deviation: max_dev,
        rms_deviation: rms_dev,
    })
}
