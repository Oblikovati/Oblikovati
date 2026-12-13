// SPDX-License-Identifier: GPL-2.0-only
//! Exact rational/custom-knot edit-point B-spline collocation and Hermite-snapped
//! edit-point interpolation for 3D NURBS curves (#4250).

use super::curves::NurbsCurve3D;
use super::curves_math::{averaged_knots, find_span, solve_linear_system_3d};
use super::curves_options::{KnotSpacing, edit_point_parameters};
use super::curves_snap::{
    CurveSnapConstraint, continuity_rank, rational_basis_ders, snap_rank, snap_target_derivatives,
    validate_snap_degree, validate_snap_scale,
};
use crate::vec3;

const MIN_DEGREE: usize = 1;
const MAX_DEGREE: usize = 7;
const MIN_WEIGHT: f64 = 1e-12;
const GEOM_EPS: f64 = 1e-12;

struct RationalLayout {
    n_cvs: usize,
    knots: Vec<f64>,
    natural_cubic: bool,
}

struct EpSystemCtx<'a> {
    degree: usize,
    pts: &'a [[f64; 3]],
    eval_u: &'a [f64],
    layout: &'a RationalLayout,
    weights: Option<&'a [f64]>,
}

/// Interpolate edit points with exact rational/custom-knot collocation and optional G0-G3 snaps.
#[allow(clippy::too_many_arguments)]
pub(crate) fn interpolate_edit_points_rational_with_snaps(
    degree: usize,
    points: &[[f64; 3]],
    knot_spacing: KnotSpacing,
    progressive_degree: bool,
    weights: Option<&[f64]>,
    knots: Option<&[f64]>,
    start_snap: Option<&CurveSnapConstraint>,
    end_snap: Option<&CurveSnapConstraint>,
) -> Result<NurbsCurve3D, String> {
    validate_ep_basics(degree, points.len(), start_snap, end_snap)?;
    let pts = pin_ep_endpoints(points, start_snap, end_snap);
    let (r_start, r_end) = (snap_rank(start_snap), snap_rank(end_snap));
    if weights.is_none() && knots.is_none() && r_start == 0 && r_end == 0 {
        return NurbsCurve3D::interpolate_edit_points_with_options(
            degree,
            &pts,
            knot_spacing,
            progressive_degree,
        );
    }
    let eff_deg = resolve_ep_eff_degree(degree, pts.len() + r_start + r_end, progressive_degree)?;
    validate_snap_degree(eff_deg, r_start, r_end)?;
    let params = edit_point_parameters(&pts, knot_spacing)?;
    let layout =
        resolve_rational_layout(pts.len(), eff_deg, r_start, r_end, &params, weights, knots)?;
    let allow_grev = knots.is_some() && r_start == 0 && r_end == 0 && layout.n_cvs == pts.len();
    let eval_u =
        choose_collocation_params(&params, &layout.knots, eff_deg, layout.n_cvs, allow_grev)?;
    let ctx = EpSystemCtx {
        degree: eff_deg,
        pts: &pts,
        eval_u: &eval_u,
        layout: &layout,
        weights,
    };
    solve_rational_ep_system(&ctx, start_snap, end_snap)
}

fn validate_ep_basics(
    degree: usize,
    point_count: usize,
    start_snap: Option<&CurveSnapConstraint>,
    end_snap: Option<&CurveSnapConstraint>,
) -> Result<(), String> {
    if !(MIN_DEGREE..=MAX_DEGREE).contains(&degree) {
        return Err(format!(
            "edit-point curve degree {degree} outside supported range {MIN_DEGREE}..={MAX_DEGREE}"
        ));
    }
    if point_count < 2 {
        return Err(format!(
            "edit-point curve requires at least 2 points, got {point_count}"
        ));
    }
    validate_snap_scale(start_snap, "start_snap")?;
    validate_snap_scale(end_snap, "end_snap")
}

fn pin_ep_endpoints(
    points: &[[f64; 3]],
    start_snap: Option<&CurveSnapConstraint>,
    end_snap: Option<&CurveSnapConstraint>,
) -> Vec<[f64; 3]> {
    let mut pts = points.to_vec();
    if let Some(s) = start_snap {
        pts[0] = s.state.point;
    }
    if let Some(e) = end_snap {
        let last = pts.len() - 1;
        pts[last] = e.state.point;
    }
    pts
}

fn resolve_ep_eff_degree(
    degree: usize,
    cv_budget: usize,
    progressive_degree: bool,
) -> Result<usize, String> {
    let eff = if progressive_degree {
        degree.min(cv_budget.saturating_sub(1)).max(MIN_DEGREE)
    } else {
        degree
    };
    if cv_budget < eff + 1 {
        return Err(format!(
            "edit-point curve of degree {eff} needs at least {} points/constraints, got {cv_budget}",
            eff + 1
        ));
    }
    Ok(eff)
}

fn resolve_rational_layout(
    m: usize,
    eff_deg: usize,
    r_start: usize,
    r_end: usize,
    params: &[f64],
    weights: Option<&[f64]>,
    knots: Option<&[f64]>,
) -> Result<RationalLayout, String> {
    let has_hermite = r_start > 0 || r_end > 0;
    let n_cvs = resolve_cv_count(m, eff_deg, r_start, r_end, weights, knots)?;
    if n_cvs < eff_deg + 1 {
        return Err(format!(
            "edit-point curve of degree {eff_deg} needs at least {} CVs, got {n_cvs}",
            eff_deg + 1
        ));
    }
    if let Some(w) = weights {
        validate_positive_weights(w, n_cvs)?;
    }
    let knot_vec = build_or_validate_knots(knots, n_cvs, m, eff_deg, r_start, r_end, params)?;
    Ok(RationalLayout {
        n_cvs,
        knots: knot_vec,
        natural_cubic: !has_hermite && n_cvs == m + 2 && eff_deg == 3,
    })
}

fn build_or_validate_knots(
    knots: Option<&[f64]>,
    n_cvs: usize,
    m: usize,
    eff_deg: usize,
    r_start: usize,
    r_end: usize,
    params: &[f64],
) -> Result<Vec<f64>, String> {
    if let Some(k) = knots {
        validate_clamped_knots(k, n_cvs, eff_deg)?;
        return Ok(k.to_vec());
    }
    if r_start > 0 || r_end > 0 {
        return Ok(hermite_averaged_knots(params, eff_deg, r_start, r_end));
    }
    if n_cvs == m + 2 && eff_deg == 3 {
        return Ok(natural_cubic_knots(params));
    }
    Ok(averaged_knots(params, eff_deg))
}

fn resolve_cv_count(
    m: usize,
    eff_deg: usize,
    r_start: usize,
    r_end: usize,
    weights: Option<&[f64]>,
    knots: Option<&[f64]>,
) -> Result<usize, String> {
    if r_start > 0 || r_end > 0 {
        return Ok(m + r_start + r_end);
    }
    if let Some(k) = knots {
        return cv_count_from_knots(k.len(), m, eff_deg);
    }
    if let Some(w) = weights {
        return cv_count_from_weights(w.len(), m, eff_deg);
    }
    Ok(m)
}

fn cv_count_from_knots(k_len: usize, m: usize, eff_deg: usize) -> Result<usize, String> {
    let base_len = m + eff_deg + 1;
    if k_len == base_len {
        return Ok(m);
    }
    if eff_deg == 3 && k_len == m + 2 + eff_deg + 1 {
        return Ok(m + 2);
    }
    Err(format!(
        "edit-point knot vector length {k_len} does not match expected {base_len} (points + degree + 1)"
    ))
}

fn cv_count_from_weights(w_len: usize, m: usize, eff_deg: usize) -> Result<usize, String> {
    if w_len == m {
        return Ok(m);
    }
    if eff_deg == 3 && w_len == m + 2 {
        return Ok(m + 2);
    }
    Err(format!(
        "edit-point weights length {w_len} does not match point count {m}"
    ))
}

fn validate_positive_weights(weights: &[f64], expected: usize) -> Result<(), String> {
    if weights.len() != expected {
        return Err(format!(
            "weights length {} does not match control point count {expected}",
            weights.len()
        ));
    }
    for (idx, &w) in weights.iter().enumerate() {
        if !w.is_finite() || w < MIN_WEIGHT {
            return Err(format!(
                "weight {idx} ({w}) must be finite and >= {MIN_WEIGHT}"
            ));
        }
    }
    Ok(())
}

fn validate_clamped_knots(knots: &[f64], n_cvs: usize, degree: usize) -> Result<(), String> {
    let expected = n_cvs + degree + 1;
    if knots.len() != expected {
        return Err(format!(
            "knot vector length {} does not match expected {expected} (CVs + degree + 1)",
            knots.len()
        ));
    }
    if knots.iter().any(|k| !k.is_finite()) {
        return Err("knot vector contains non-finite value".into());
    }
    for pair in knots.windows(2) {
        if pair[1] < pair[0] - GEOM_EPS {
            return Err(format!(
                "knot vector must be non-decreasing ({} followed by {})",
                pair[0], pair[1]
            ));
        }
    }
    check_end_clamping(knots, n_cvs, degree)
}

fn check_end_clamping(knots: &[f64], n_cvs: usize, degree: usize) -> Result<(), String> {
    let (t0, t1) = (knots[degree], knots[n_cvs]);
    if t1 <= t0 + GEOM_EPS {
        return Err(format!("knot domain [{t0}, {t1}] is degenerate"));
    }
    if knots[..=degree].iter().any(|&k| (k - t0).abs() > GEOM_EPS) {
        return Err(format!("knot vector must be clamped at start {t0}"));
    }
    if knots[n_cvs..].iter().any(|&k| (k - t1).abs() > GEOM_EPS) {
        return Err(format!("knot vector must be clamped at end {t1}"));
    }
    Ok(())
}

fn natural_cubic_knots(params: &[f64]) -> Vec<f64> {
    let mut knots = Vec::with_capacity(params.len() + 6);
    knots.extend(std::iter::repeat_n(0.0, 4));
    if params.len() > 2 {
        knots.extend_from_slice(&params[1..(params.len() - 1)]);
    }
    knots.extend(std::iter::repeat_n(1.0, 4));
    knots
}

fn hermite_averaged_knots(params: &[f64], degree: usize, r_start: usize, r_end: usize) -> Vec<f64> {
    let m = params.len();
    let mut nodes = Vec::with_capacity(m + r_start + r_end);
    nodes.push(params[0]);
    let start_step = 0.5 * (params[1] - params[0]) / (r_start + 1) as f64;
    for k in 1..=r_start {
        nodes.push(params[0] + start_step * k as f64);
    }
    nodes.extend_from_slice(&params[1..(m - 1)]);
    let end_step = 0.5 * (params[m - 1] - params[m - 2]) / (r_end + 1) as f64;
    for k in (1..=r_end).rev() {
        nodes.push(params[m - 1] - end_step * k as f64);
    }
    nodes.push(params[m - 1]);
    averaged_knots(&nodes, degree)
}

fn choose_collocation_params(
    norm_params: &[f64],
    knots: &[f64],
    degree: usize,
    n_cvs: usize,
    allow_greville: bool,
) -> Result<Vec<f64>, String> {
    let (t0, t1) = (knots[degree], knots[n_cvs]);
    let mapped = map_params_to_domain(norm_params, t0, t1);
    if !allow_greville || schoenberg_whitney_ok(&mapped, knots, degree) {
        return Ok(mapped);
    }
    let grev = greville_abscissae(knots, degree, n_cvs);
    if grev.windows(2).all(|w| w[1] > w[0] + GEOM_EPS) {
        return Ok(grev);
    }
    Err("custom knot vector cannot form strictly increasing collocation parameters".into())
}

fn map_params_to_domain(norm_params: &[f64], t0: f64, t1: f64) -> Vec<f64> {
    let span = t1 - t0;
    let last = norm_params.len() - 1;
    norm_params
        .iter()
        .enumerate()
        .map(|(idx, &p)| match idx {
            0 => t0,
            i if i == last => t1,
            _ => t0 + p * span,
        })
        .collect()
}

fn schoenberg_whitney_ok(params: &[f64], knots: &[f64], degree: usize) -> bool {
    let last = params.len() - 1;
    for (i, &u) in params.iter().enumerate() {
        if i > 0 && i < last && (u <= knots[i] + GEOM_EPS || u >= knots[i + degree + 1] - GEOM_EPS)
        {
            return false;
        }
    }
    true
}

fn greville_abscissae(knots: &[f64], degree: usize, n_cvs: usize) -> Vec<f64> {
    (0..n_cvs)
        .map(|i| knots[(i + 1)..=(i + degree)].iter().sum::<f64>() / degree as f64)
        .collect()
}

fn solve_rational_ep_system(
    ctx: &EpSystemCtx<'_>,
    start_snap: Option<&CurveSnapConstraint>,
    end_snap: Option<&CurveSnapConstraint>,
) -> Result<NurbsCurve3D, String> {
    let n = ctx.layout.n_cvs;
    let mut matrix = vec![vec![0.0; n]; n];
    let mut rhs = vec![[0.0; 3]; n];
    fill_position_rows(&mut matrix, &mut rhs, ctx)?;
    fill_extra_ep_rows(&mut matrix, &mut rhs, ctx, start_snap, end_snap)?;
    let cvs = solve_linear_system_3d(matrix, rhs)?;
    NurbsCurve3D::from_explicit(
        ctx.degree,
        cvs,
        ctx.weights.map(ToOwned::to_owned),
        ctx.layout.knots.clone(),
    )
}

fn fill_extra_ep_rows(
    matrix: &mut [Vec<f64>],
    rhs: &mut [[f64; 3]],
    ctx: &EpSystemCtx<'_>,
    start_snap: Option<&CurveSnapConstraint>,
    end_snap: Option<&CurveSnapConstraint>,
) -> Result<(), String> {
    let next_row = ctx.pts.len();
    if ctx.layout.natural_cubic {
        return fill_natural_cubic_rows(matrix, next_row, ctx);
    }
    let next_row = fill_ep_snap_rows(matrix, rhs, next_row, ctx, start_snap, true)?;
    let _ = fill_ep_snap_rows(matrix, rhs, next_row, ctx, end_snap, false)?;
    Ok(())
}

fn fill_position_rows(
    matrix: &mut [Vec<f64>],
    rhs: &mut [[f64; 3]],
    ctx: &EpSystemCtx<'_>,
) -> Result<(), String> {
    let n_last = matrix.len() - 1;
    let knots = &ctx.layout.knots;
    for (row, (&u, &pt)) in ctx.eval_u.iter().zip(ctx.pts.iter()).enumerate() {
        let span = find_span(n_last, ctx.degree, u, knots);
        let r_ders = rational_basis_ders(span, u, ctx.degree, 0, knots, ctx.weights)?;
        write_basis_row(&mut matrix[row], span - ctx.degree, &r_ders[0]);
        rhs[row] = pt;
    }
    Ok(())
}

fn fill_natural_cubic_rows(
    matrix: &mut [Vec<f64>],
    row_start: usize,
    ctx: &EpSystemCtx<'_>,
) -> Result<(), String> {
    let n_cvs = matrix.len();
    let knots = &ctx.layout.knots;
    let deg = ctx.degree;
    let (t0, t1) = (knots[deg], knots[n_cvs]);
    let span0 = find_span(n_cvs - 1, deg, t0, knots);
    let d0 = rational_basis_ders(span0, t0, deg, 2, knots, ctx.weights)?;
    write_basis_row(&mut matrix[row_start], span0 - deg, &d0[2]);
    let span1 = find_span(n_cvs - 1, deg, t1, knots);
    let d1 = rational_basis_ders(span1, t1, deg, 2, knots, ctx.weights)?;
    write_basis_row(&mut matrix[row_start + 1], span1 - deg, &d1[2]);
    Ok(())
}

fn fill_ep_snap_rows(
    matrix: &mut [Vec<f64>],
    rhs: &mut [[f64; 3]],
    mut next_row: usize,
    ctx: &EpSystemCtx<'_>,
    snap: Option<&CurveSnapConstraint>,
    is_start: bool,
) -> Result<usize, String> {
    let Some(s) = snap else {
        return Ok(next_row);
    };
    let rank = continuity_rank(s.continuity);
    if rank == 0 {
        return Ok(next_row);
    }
    let (n_cvs, deg, knots) = (matrix.len(), ctx.degree, &ctx.layout.knots);
    let u = if is_start { knots[deg] } else { knots[n_cvs] };
    let speed = ep_endpoint_speed(ctx.pts, ctx.eval_u, is_start, s.scale);
    let targets = snap_target_derivatives(&s.state, speed)?;
    let span = find_span(n_cvs - 1, deg, u, knots);
    let r_ders = rational_basis_ders(span, u, deg, rank, knots, ctx.weights)?;
    for k in 1..=rank {
        write_basis_row(&mut matrix[next_row], span - deg, &r_ders[k]);
        rhs[next_row] = targets[k - 1];
        next_row += 1;
    }
    Ok(next_row)
}

fn ep_endpoint_speed(pts: &[[f64; 3]], eval_u: &[f64], is_start: bool, scale: f64) -> f64 {
    let m = pts.len();
    let (seg_len, dt) = if is_start {
        (vec3::dist(pts[0], pts[1]), eval_u[1] - eval_u[0])
    } else {
        (
            vec3::dist(pts[m - 2], pts[m - 1]),
            eval_u[m - 1] - eval_u[m - 2],
        )
    };
    (seg_len / dt.max(GEOM_EPS)) * scale
}

fn write_basis_row(row: &mut [f64], offset: usize, vals: &[f64]) {
    for (j, &val) in vals.iter().enumerate() {
        row[offset + j] = val;
    }
}
