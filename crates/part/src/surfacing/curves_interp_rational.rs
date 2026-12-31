// SPDX-License-Identifier: GPL-2.0-only
//! Exact rational/custom-knot edit-point B-spline collocation and Hermite-snapped
//! edit-point interpolation for 3D NURBS curves (#4250).

use super::curves::NurbsCurve3D;
use super::curves_interp_layout::{
    RationalLayout, choose_collocation_params, resolve_ep_eff_degree, resolve_rational_layout,
};
use super::curves_math::{find_span, solve_linear_system_3d};
use super::curves_options::{EditPointInterpRequest, edit_point_parameters};
use super::curves_snap::{
    CurveSnapConstraint, continuity_rank, pin_endpoint_points, rational_basis_ders, snap_rank,
    snap_target_derivatives, validate_snap_degree, validate_snap_scale,
};
use crate::tolerances::CURVE_PARAM_KNOT_TOL;
use crate::vec3;

const MIN_DEGREE: usize = 1;
const MAX_DEGREE: usize = 7;

struct EpSystemCtx<'a> {
    degree: usize,
    pts: &'a [[f64; 3]],
    eval_u: &'a [f64],
    layout: &'a RationalLayout,
    weights: Option<&'a [f64]>,
}

/// Interpolate edit points with exact rational/custom-knot collocation and optional G0-G3 snaps.
pub(crate) fn interpolate_edit_points_rational_with_snaps(
    req: &EditPointInterpRequest<'_>,
) -> Result<NurbsCurve3D, String> {
    validate_ep_basics(req.degree, req.points.len(), req.start_snap, req.end_snap)?;
    let mut pts = req.points.to_vec();
    pin_endpoint_points(&mut pts, req.start_snap, req.end_snap);
    let ranks = (snap_rank(req.start_snap), snap_rank(req.end_snap));
    if req.weights.is_none() && req.knots.is_none() && ranks == (0, 0) {
        return NurbsCurve3D::interpolate_edit_points_with_options(
            req.degree,
            &pts,
            req.knot_spacing,
            req.progressive_degree,
        );
    }
    solve_edit_point_rational(req, &pts, ranks)
}

fn solve_edit_point_rational(
    req: &EditPointInterpRequest<'_>,
    pts: &[[f64; 3]],
    ranks: (usize, usize),
) -> Result<NurbsCurve3D, String> {
    let eff_deg = resolve_ep_eff_degree(req, ranks)?;
    validate_snap_degree(eff_deg, ranks.0, ranks.1)?;
    let (layout, eval_u) = prepare_ep_collocation(req, pts, eff_deg, ranks)?;
    let ctx = EpSystemCtx {
        degree: eff_deg,
        pts,
        eval_u: &eval_u,
        layout: &layout,
        weights: req.weights,
    };
    solve_rational_ep_system(&ctx, req.start_snap, req.end_snap)
}

fn prepare_ep_collocation(
    req: &EditPointInterpRequest<'_>,
    pts: &[[f64; 3]],
    eff_deg: usize,
    ranks: (usize, usize),
) -> Result<(RationalLayout, Vec<f64>), String> {
    let params = edit_point_parameters(pts, req.knot_spacing)?;
    let layout = resolve_rational_layout(req, eff_deg, ranks, &params)?;
    if req.knots.is_some() && ranks == (0, 0) && layout.has_knot_at_each_point(eff_deg, pts.len()) {
        let own = layout.span_ends(eff_deg)?;
        return Ok((layout, own));
    }
    let allow_grev = req.knots.is_some() && ranks == (0, 0) && layout.n_cvs == pts.len();
    let eval_u =
        choose_collocation_params(&params, &layout.knots, eff_deg, layout.n_cvs, allow_grev)?;
    Ok((layout, eval_u))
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
    next_row: usize,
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
    write_ep_snap_derivatives(matrix, rhs, next_row, ctx, s, is_start)
}

fn write_ep_snap_derivatives(
    matrix: &mut [Vec<f64>],
    rhs: &mut [[f64; 3]],
    row: usize,
    ctx: &EpSystemCtx<'_>,
    s: &CurveSnapConstraint,
    is_start: bool,
) -> Result<usize, String> {
    let (n, deg, knots) = (matrix.len(), ctx.degree, &ctx.layout.knots);
    let rank = continuity_rank(s.continuity);
    let u = if is_start { knots[deg] } else { knots[n] };
    let targets = snap_target_derivatives(&s.state, ep_endpoint_speed(ctx, is_start, s.scale))?;
    let span = find_span(n - 1, deg, u, knots);
    let r = rational_basis_ders(span, u, deg, rank, knots, ctx.weights)?;
    for (i, &target) in targets.iter().take(rank).enumerate() {
        write_basis_row(&mut matrix[row + i], span - deg, &r[i + 1]);
        rhs[row + i] = target;
    }
    Ok(row + rank)
}

fn ep_endpoint_speed(ctx: &EpSystemCtx<'_>, is_start: bool, scale: f64) -> f64 {
    let (pts, eval_u) = (ctx.pts, ctx.eval_u);
    let m = pts.len();
    let (seg_len, dt) = if is_start {
        (vec3::dist(pts[0], pts[1]), eval_u[1] - eval_u[0])
    } else {
        (
            vec3::dist(pts[m - 2], pts[m - 1]),
            eval_u[m - 1] - eval_u[m - 2],
        )
    };
    (seg_len / dt.max(CURVE_PARAM_KNOT_TOL)) * scale
}

fn write_basis_row(row: &mut [f64], offset: usize, vals: &[f64]) {
    for (j, &val) in vals.iter().enumerate() {
        row[offset + j] = val;
    }
}
