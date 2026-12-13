// SPDX-License-Identifier: GPL-2.0-only
//! Rational B-spline basis derivative evaluation and G0-G3 CV-curve endpoint snapping (#4250).

use super::blend_curve::{BlendEndpointState, CurveEnd};
use super::curves::NurbsCurve3D;
use super::curves_math::{basis_funs_ders, binomial, find_span};
use super::curves_options::EditPointInterpRequest;
use super::tool_contract::ContinuityOrder;
use crate::tolerances::{
    CONFUSION_TOL, CURVE_PARAM_KNOT_TOL, MIN_NURBS_WEIGHT_TOL, SINGULARITY_TOL,
};
use crate::vec3;

/// Target differential state, continuity order, and tangent scale for snapping one curve endpoint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurveSnapConstraint {
    pub state: BlendEndpointState,
    pub continuity: ContinuityOrder,
    pub scale: f64,
}

/// Pin the start and/or end points of `pts` to the target positions of `start_snap` / `end_snap`.
pub(crate) fn pin_endpoint_points(
    pts: &mut [[f64; 3]],
    start_snap: Option<&CurveSnapConstraint>,
    end_snap: Option<&CurveSnapConstraint>,
) {
    if let Some(s) = start_snap
        && let Some(first) = pts.first_mut()
    {
        *first = s.state.point;
    }
    if let Some(e) = end_snap
        && let Some(last) = pts.last_mut()
    {
        *last = e.state.point;
    }
}

/// Extract a snapped endpoint state at a curve end or normalized parameter `u` in `0.0..=1.0`.
pub(crate) fn extract_snap_endpoint_state(
    target: &NurbsCurve3D,
    end: Option<CurveEnd>,
    unit_param: Option<f64>,
    is_start: bool,
    flip: bool,
) -> Result<BlendEndpointState, String> {
    let state = extract_raw_snap_state(target, end, unit_param, is_start)?;
    Ok(if flip { state.flipped_tangent() } else { state })
}

fn extract_raw_snap_state(
    target: &NurbsCurve3D,
    end: Option<CurveEnd>,
    unit_param: Option<f64>,
    is_start: bool,
) -> Result<BlendEndpointState, String> {
    if let Some(u) = unit_param {
        let (t0, t1) = target.domain();
        return BlendEndpointState::from_curve_at_param(target, t0 + u * (t1 - t0), false);
    }
    let e = end.ok_or_else(|| "snap requires curve end or normalized parameter".to_string())?;
    if is_start {
        BlendEndpointState::from_curve_start(target, e)
    } else {
        BlendEndpointState::from_curve_end(target, e)
    }
}

/// Build an unsnapped base CV curve from pinned `pts` and [`EditPointInterpRequest`] options.
pub(crate) fn build_cv_base_curve_opts(
    pts: Vec<[f64; 3]>,
    req: &EditPointInterpRequest<'_>,
) -> Result<NurbsCurve3D, String> {
    let weights = req.weights.map(ToOwned::to_owned);
    if let Some(k) = req.knots {
        let deg = cv_eff_degree(req.degree, pts.len(), req.progressive_degree);
        return NurbsCurve3D::from_explicit(deg, pts, weights, k.to_vec());
    }
    let (deg, sp, prog) = (req.degree, req.knot_spacing, req.progressive_degree);
    NurbsCurve3D::from_cvs_with_options(deg, pts, weights, sp, prog)
}

fn cv_eff_degree(degree: usize, n_pts: usize, progressive: bool) -> usize {
    if progressive {
        degree.min(n_pts.saturating_sub(1)).max(1)
    } else {
        degree
    }
}

/// Evaluate rational B-spline basis functions and derivatives `R_{span-p+j,p}^{(k)}(u)` up to
/// `max_order` (`0..=3`) using Leibniz's rule on `W(u) * R_i(u) = w_i * N_i(u)`.
pub(crate) fn rational_basis_ders(
    span: usize,
    u: f64,
    degree: usize,
    max_order: usize,
    knots: &[f64],
    weights: Option<&[f64]>,
) -> Result<Vec<Vec<f64>>, String> {
    let basis = basis_funs_ders(span, u, degree, max_order, knots);
    let Some(ws) = weights else {
        return Ok(basis);
    };
    let w_ders = rational_weight_ders(&basis, span, degree, ws);
    check_weight_sum(w_ders[0], u)?;
    Ok(solve_rational_basis_table(
        &basis, &w_ders, span, degree, ws,
    ))
}

fn check_weight_sum(w0: f64, u: f64) -> Result<(), String> {
    if !w0.is_finite() || w0.abs() <= MIN_NURBS_WEIGHT_TOL {
        return Err(format!("degenerate rational weight sum {w0} at u={u}"));
    }
    Ok(())
}

fn rational_weight_ders(
    basis: &[Vec<f64>],
    span: usize,
    degree: usize,
    weights: &[f64],
) -> Vec<f64> {
    basis
        .iter()
        .map(|row| {
            row.iter()
                .enumerate()
                .map(|(j, &b)| b * weights[span - degree + j])
                .sum()
        })
        .collect()
}

fn solve_rational_basis_table(
    basis: &[Vec<f64>],
    w_ders: &[f64],
    span: usize,
    degree: usize,
    weights: &[f64],
) -> Vec<Vec<f64>> {
    let p1 = degree + 1;
    let mut r_ders = vec![vec![0.0; p1]; basis.len()];
    for k in 0..basis.len() {
        for j in 0..p1 {
            let w_j = weights[span - degree + j];
            r_ders[k][j] = rational_basis_entry(basis[k][j] * w_j, k, j, &r_ders, w_ders);
        }
    }
    r_ders
}

fn rational_basis_entry(
    numer_term: f64,
    k: usize,
    j: usize,
    r_ders: &[Vec<f64>],
    w_ders: &[f64],
) -> f64 {
    let mut acc = numer_term;
    for i in 1..=k {
        acc -= binomial(k, i) * w_ders[i] * r_ders[k - i][j];
    }
    acc / w_ders[0]
}

/// Apply G0-G3 endpoint snapping constraints directly to the control points of a clamped `NurbsCurve3D`.
pub(crate) fn snap_cv_curve_endpoints(
    curve: NurbsCurve3D,
    start_snap: Option<&CurveSnapConstraint>,
    end_snap: Option<&CurveSnapConstraint>,
) -> Result<NurbsCurve3D, String> {
    if start_snap.is_none() && end_snap.is_none() {
        return Ok(curve);
    }
    validate_cv_snap_capacity(&curve, start_snap, end_snap)?;
    let mut cvs = curve.control_points.clone();
    if let Some(s) = start_snap {
        apply_cv_snap_side(&mut cvs, &curve, s, true)?;
    }
    if let Some(e) = end_snap {
        apply_cv_snap_side(&mut cvs, &curve, e, false)?;
    }
    NurbsCurve3D::from_explicit(curve.degree, cvs, curve.weights, curve.knots)
}

fn validate_cv_snap_capacity(
    curve: &NurbsCurve3D,
    start_snap: Option<&CurveSnapConstraint>,
    end_snap: Option<&CurveSnapConstraint>,
) -> Result<(), String> {
    validate_snap_scale(start_snap, "start_snap")?;
    validate_snap_scale(end_snap, "end_snap")?;
    let (rs, re) = (snap_rank(start_snap), snap_rank(end_snap));
    validate_snap_degree(curve.degree, rs, re)?;
    let n = curve.control_points.len();
    validate_single_side_cvs(n, start_snap, "start_snap")?;
    validate_single_side_cvs(n, end_snap, "end_snap")?;
    if start_snap.is_some() && end_snap.is_some() && n < rs + re + 2 {
        return Err(format!(
            "start and end snaps require at least {} control points, got {n}",
            rs + re + 2
        ));
    }
    Ok(())
}

fn validate_single_side_cvs(
    n: usize,
    snap: Option<&CurveSnapConstraint>,
    label: &str,
) -> Result<(), String> {
    let Some(s) = snap else {
        return Ok(());
    };
    let rank = continuity_rank(s.continuity);
    let min_cvs = if rank == 0 { 2 } else { rank + 2 };
    if n < min_cvs {
        return Err(format!(
            "{label} G{rank} requires at least {min_cvs} control points, got {n}"
        ));
    }
    Ok(())
}

fn apply_cv_snap_side(
    cvs: &mut [[f64; 3]],
    curve: &NurbsCurve3D,
    snap: &CurveSnapConstraint,
    is_start: bool,
) -> Result<(), String> {
    let n = cvs.len();
    check_side_clamping(&curve.knots, n, curve.degree, is_start)?;
    cvs[if is_start { 0 } else { n - 1 }] = snap.state.point;
    let rank = continuity_rank(snap.continuity);
    if rank == 0 {
        return Ok(());
    }
    apply_cv_snap_derivatives(cvs, curve, snap, rank, is_start)
}

fn apply_cv_snap_derivatives(
    cvs: &mut [[f64; 3]],
    curve: &NurbsCurve3D,
    snap: &CurveSnapConstraint,
    rank: usize,
    is_start: bool,
) -> Result<(), String> {
    let (n, deg) = (cvs.len(), curve.degree);
    let u = if is_start {
        curve.knots[deg]
    } else {
        curve.knots[n]
    };
    let span = find_span(n - 1, deg, u, &curve.knots);
    let r_ders = rational_basis_ders(span, u, deg, rank, &curve.knots, curve.weights.as_deref())?;
    let speed = cv_snap_speed(cvs, deg, &r_ders[1], snap.scale, is_start);
    let targets = snap_target_derivatives(&snap.state, speed)?;
    back_substitute_cvs(cvs, &r_ders, &targets, deg, rank, is_start)
}

fn check_side_clamping(knots: &[f64], n: usize, deg: usize, is_start: bool) -> Result<(), String> {
    let (slice, target, side) = if is_start {
        (&knots[..=deg], knots[deg], "start")
    } else {
        (&knots[n..], knots[n], "end")
    };
    let clamped = slice
        .iter()
        .all(|&k| (k - target).abs() <= CURVE_PARAM_KNOT_TOL);
    if !clamped {
        return Err(format!(
            "CV curve snap requires clamped knot vector at {side}"
        ));
    }
    Ok(())
}

fn cv_snap_speed(cvs: &[[f64; 3]], deg: usize, r1: &[f64], scale: f64, is_start: bool) -> f64 {
    let n = cvs.len();
    let (i0, i1, j1) = if is_start {
        (0, 1, 1)
    } else {
        (n - 1, n - 2, deg - 1)
    };
    let adj = vec3::dist(cvs[i0], cvs[i1]);
    let leg = if adj > CONFUSION_TOL {
        adj
    } else {
        (vec3::dist(cvs[0], cvs[n - 1]) / deg as f64).max(1.0)
    };
    leg * scale * r1[j1].abs()
}

fn back_substitute_cvs(
    cvs: &mut [[f64; 3]],
    r_ders: &[Vec<f64>],
    targets: &[[f64; 3]; 3],
    degree: usize,
    rank: usize,
    is_start: bool,
) -> Result<(), String> {
    for k in 1..=rank {
        back_substitute_cv_order(cvs, &r_ders[k], targets[k - 1], degree, k, is_start)?;
    }
    Ok(())
}

fn back_substitute_cv_order(
    cvs: &mut [[f64; 3]],
    rk_row: &[f64],
    mut rem: [f64; 3],
    deg: usize,
    k: usize,
    is_start: bool,
) -> Result<(), String> {
    let n = cvs.len();
    for s in 0..k {
        let (cv_idx, j) = side_index(n, deg, s, is_start);
        rem = vec3::sub(rem, vec3::scale(cvs[cv_idx], rk_row[j]));
    }
    let (target_cv, diag_j) = side_index(n, deg, k, is_start);
    cvs[target_cv] = divide_by_pivot(rem, rk_row[diag_j], k)?;
    Ok(())
}

fn divide_by_pivot(rem: [f64; 3], diag: f64, order: usize) -> Result<[f64; 3], String> {
    if !diag.is_finite() || diag.abs() <= SINGULARITY_TOL {
        return Err(format!(
            "degenerate basis derivative at order {order} (pivot {diag})"
        ));
    }
    Ok(vec3::scale(rem, 1.0 / diag))
}

fn side_index(n: usize, degree: usize, step: usize, is_start: bool) -> (usize, usize) {
    if is_start {
        (step, step)
    } else {
        (n - 1 - step, degree - step)
    }
}

pub(crate) fn snap_target_derivatives(
    state: &BlendEndpointState,
    speed: f64,
) -> Result<[[f64; 3]; 3], String> {
    let t_hat = vec3::normalize(state.tangent, SINGULARITY_TOL)
        .ok_or_else(|| "snap target tangent vector must be non-zero".to_string())?;
    let k_perp = reject_along(state.curvature, t_hat);
    let g3_perp = reject_along(state.d3.unwrap_or([0.0; 3]), t_hat);
    Ok([
        vec3::scale(t_hat, speed),
        vec3::scale(k_perp, speed * speed),
        vec3::scale(g3_perp, speed * speed * speed),
    ])
}

pub(crate) fn validate_snap_scale(
    snap: Option<&CurveSnapConstraint>,
    label: &str,
) -> Result<(), String> {
    let Some(s) = snap else {
        return Ok(());
    };
    if !s.scale.is_finite() || s.scale <= SINGULARITY_TOL {
        return Err(format!(
            "{label}.scale ({}) must be finite and > 0",
            s.scale
        ));
    }
    Ok(())
}

pub(crate) fn validate_snap_degree(
    eff_deg: usize,
    r_start: usize,
    r_end: usize,
) -> Result<(), String> {
    let max_r = r_start.max(r_end);
    if eff_deg < max_r {
        return Err(format!(
            "G{max_r} endpoint snap requires curve degree >= {max_r}, got {eff_deg}"
        ));
    }
    Ok(())
}

pub(crate) fn snap_rank(snap: Option<&CurveSnapConstraint>) -> usize {
    snap.map_or(0, |s| continuity_rank(s.continuity))
}

pub(crate) fn continuity_rank(order: ContinuityOrder) -> usize {
    match order {
        ContinuityOrder::FreeBoundary | ContinuityOrder::G0Position => 0,
        ContinuityOrder::G1Tangent | ContinuityOrder::ImpliedTangent => 1,
        ContinuityOrder::G2Curvature | ContinuityOrder::ImpliedCurvature => 2,
        ContinuityOrder::G3CurvatureRate => 3,
    }
}

fn reject_along(v: [f64; 3], unit_axis: [f64; 3]) -> [f64; 3] {
    vec3::sub(v, vec3::scale(unit_axis, vec3::dot(v, unit_axis)))
}
