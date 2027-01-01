// SPDX-License-Identifier: GPL-2.0-only
//! Continuity-aware Coons `Square` patch evaluation (`G0Position`..`G3CurvatureRate`),
//! adjacent-surface alignment, and interior guide-rail fitting (#4251).

#[path = "eval_square_align.rs"]
mod align;
#[path = "eval_square_turn.rs"]
mod turn;

use super::eval_ops::apply_guide_rails;
use super::{SquareBoundaryConstraint, SquareBoundaryOptions};
use crate::surfacing::align_rebuild::{
    curve_edit::greville_abscissae, elevate_curve_degree, insert_curve_knot,
};
use crate::surfacing::primary_surfaces::{NurbsSurfacePatch, PrimarySurfaceError, SquareFill};
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::surfacing::{ContinuityOrder, NurbsCurve3D};
use crate::tolerances::{COARSE_SOLVER_TOL, CONFUSION_TOL, CURVE_PARAM_KNOT_TOL, SINGULARITY_TOL};
use crate::vec3;

/// Bundled inputs for `eval_square_with_options` (#4251).
pub(super) struct SquarePatchInput<'a> {
    pub c0: &'a NurbsCurve3D,
    pub c1: &'a NurbsCurve3D,
    pub d0: &'a NurbsCurve3D,
    pub d1: &'a NurbsCurve3D,
    pub crown: f64,
    pub boundary_continuity: Option<ContinuityOrder>,
    pub fill: &'a SquareFill,
}

/// Evaluate a constrained/guided 4-boundary Coons `Square` patch with adjacent-surface
/// `G0..G3` continuity, interior guide rails, and locked-boundary crown (#4251).
pub(super) fn eval_square_with_options(
    input: &SquarePatchInput<'_>,
    opts: &SquareBoundaryOptions,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let fill = input.fill;
    if fill.is_plain() {
        return eval_prepared(input, opts);
    }
    fill.require_limits()?;
    let [c0, c1, d0, d1] = &fill.boundaries([input.c0, input.c1, input.d0, input.d1])?;
    let constraints = turned_constraints(&opts.constraints, fill)?;
    let opts = SquareBoundaryOptions {
        constraints,
        ..opts.clone()
    };
    let input = input.with_curves([c0, c1, d0, d1]);
    eval_prepared(&input, &opts)
}

impl<'a> SquarePatchInput<'a> {
    fn with_curves(&self, [c0, c1, d0, d1]: [&'a NurbsCurve3D; 4]) -> Self {
        Self {
            c0,
            c1,
            d0,
            d1,
            ..*self
        }
    }
}

fn turned_constraints(
    sides: &[SquareBoundaryConstraint],
    fill: &SquareFill,
) -> Result<Vec<SquareBoundaryConstraint>, PrimarySurfaceError> {
    let angle = |side: SurfaceBoundaryEdge| match side {
        SurfaceBoundaryEdge::VMin => fill.tangent_angles[0],
        SurfaceBoundaryEdge::VMax => fill.tangent_angles[1],
        SurfaceBoundaryEdge::UMin => fill.tangent_angles[2],
        SurfaceBoundaryEdge::UMax => fill.tangent_angles[3],
    };
    let turned = sides
        .iter()
        .map(|side| turn::turned(side, angle(side.slave_edge)));
    let turned = turned.collect::<Result<_, _>>();
    turned.map_err(PrimarySurfaceError::InvalidInput)
}

fn eval_prepared(
    input: &SquarePatchInput<'_>,
    opts: &SquareBoundaryOptions,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let (u_deg, v_deg, min_u, min_v) = compute_grid_targets(input, opts);
    let (mut c0, mut c1) =
        prepare_curve_pair(input.c0, input.c1, (u_deg, min_u), &opts.constraints, true)?;
    let (mut d0, mut d1) =
        prepare_curve_pair(input.d0, input.d1, (v_deg, min_v), &opts.constraints, false)?;
    let mut patch = input.fill.patch([&c0, &c1, &d0, &d1])?;
    if !opts.constraints.is_empty() {
        let curves = (&mut c0, &mut c1, &mut d0, &mut d1);
        patch = align::apply_constraints_unified(curves, &patch, &opts.constraints, input.fill)?;
    }
    apply_rails_and_crown(&mut patch, input.crown, opts)?;
    Ok(patch)
}

fn apply_rails_and_crown(
    patch: &mut NurbsSurfacePatch,
    crown: f64,
    opts: &SquareBoundaryOptions,
) -> Result<(), PrimarySurfaceError> {
    let locks = compute_edge_locks(&opts.constraints);
    if !opts.guide_rails.is_empty() {
        apply_guide_rails(patch, &opts.guide_rails, locks)?;
    }
    if crown.abs() > CONFUSION_TOL {
        apply_locked_crown(patch, crown, locks);
    }
    Ok(())
}

pub(super) fn continuity_rank(order: ContinuityOrder) -> usize {
    (order.minimum_cross_degree() / 2) as usize
}

fn compute_grid_targets(
    input: &SquarePatchInput<'_>,
    opts: &SquareBoundaryOptions,
) -> (usize, usize, usize, usize) {
    let max_rank = max_constraint_rank(&opts.constraints);
    let interior = !opts.guide_rails.is_empty() || input.crown.abs() > CONFUSION_TOL;
    let rank_deg = (2 * max_rank + 1).max(if interior { 3 } else { 1 });
    let u_deg = axis_target_deg(input.c0, input.c1, rank_deg, &opts.constraints, true);
    let v_deg = axis_target_deg(input.d0, input.d1, rank_deg, &opts.constraints, false);
    let min_p = min_axis_poles(max_rank, interior, &opts.constraints);
    let [blend_u, blend_v] = input.fill.blend().degrees();
    // Without new spans, the degree gives the control points that the continuity needs.
    let least = if input.fill.keeps_spans { min_p - 1 } else { 1 };
    let (u_deg, v_deg) = (u_deg.max(blend_u).max(least), v_deg.max(blend_v).max(least));
    (u_deg, v_deg, (u_deg + 1).max(min_p), (v_deg + 1).max(min_p))
}

fn max_constraint_rank(constraints: &[SquareBoundaryConstraint]) -> usize {
    constraints
        .iter()
        .map(|c| continuity_rank(c.continuity))
        .max()
        .unwrap_or(0)
}

fn min_axis_poles(
    max_rank: usize,
    interior: bool,
    constraints: &[SquareBoundaryConstraint],
) -> usize {
    let has_u = constraints.iter().any(|c| !is_u_running(c.slave_edge));
    let has_v = constraints.iter().any(|c| is_u_running(c.slave_edge));
    let cross_extra = if has_u && has_v && max_rank >= 1 {
        2 * max_rank + 1
    } else {
        0
    };
    let extra = if interior {
        cross_extra.max(3)
    } else {
        cross_extra
    };
    2 * (max_rank + 1) + extra
}

fn axis_target_deg(
    a: &NurbsCurve3D,
    b: &NurbsCurve3D,
    rank_deg: usize,
    constraints: &[SquareBoundaryConstraint],
    u_axis: bool,
) -> usize {
    let m_deg = constraints
        .iter()
        .filter(|c| is_u_running(c.slave_edge) == u_axis)
        .map(|c| along_layout(&c.master_surface, c.master_edge).0)
        .max()
        .unwrap_or(1);
    a.degree.max(b.degree).max(rank_deg).max(m_deg)
}

fn is_u_running(edge: SurfaceBoundaryEdge) -> bool {
    matches!(edge, SurfaceBoundaryEdge::VMin | SurfaceBoundaryEdge::VMax)
}

pub(super) fn along_layout(
    patch: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
) -> (usize, usize, &[f64]) {
    if is_u_running(edge) {
        (patch.u_degree, patch.poles_u(), &patch.u_knots)
    } else {
        (patch.v_degree, patch.poles_v(), &patch.v_knots)
    }
}

fn prepare_curve_pair(
    a: &NurbsCurve3D,
    b: &NurbsCurve3D,
    (target_deg, min_poles): (usize, usize),
    constraints: &[SquareBoundaryConstraint],
    u_axis: bool,
) -> Result<(NurbsCurve3D, NurbsCurve3D), PrimarySurfaceError> {
    let mut ca = elevate_curve_min_degree(&a.normalized_domain(), target_deg)?;
    let mut cb = elevate_curve_min_degree(&b.normalized_domain(), target_deg)?;
    sync_axis_constraints(&mut ca, &mut cb, constraints, u_axis)?;
    while ca.control_points.len().min(cb.control_points.len()) < min_poles {
        let mid = widest_span_mid(&ca.knots, ca.degree, ca.control_points.len(), [0.0, 1.0]);
        let mirror = (mid - 0.5).abs() > CURVE_PARAM_KNOT_TOL;
        insert_knot_with_mirror(&mut ca, &mut cb, mid, 1, mirror)?;
    }
    Ok((ca, cb))
}

fn sync_axis_constraints(
    ca: &mut NurbsCurve3D,
    cb: &mut NurbsCurve3D,
    constraints: &[SquareBoundaryConstraint],
    u_axis: bool,
) -> Result<(), PrimarySurfaceError> {
    for c in constraints
        .iter()
        .filter(|c| is_u_running(c.slave_edge) == u_axis)
    {
        sync_one_constraint_knots(ca, cb, c)?;
    }
    Ok(())
}

fn sync_one_constraint_knots(
    ca: &mut NurbsCurve3D,
    cb: &mut NurbsCurve3D,
    c: &SquareBoundaryConstraint,
) -> Result<(), PrimarySurfaceError> {
    if let Some(range) = c.param_range {
        return refine_subrange_knots(ca, cb, c, range);
    }
    if let Some(m_range) = c.master_param_range {
        return sync_master_subrange_knots(ca, cb, c, m_range);
    }
    let (deg, poles, knots) = along_layout(&c.master_surface, c.master_edge);
    sync_interior_knots(ca, cb, knots, (deg, poles, true))
}

fn sync_master_subrange_knots(
    ca: &mut NurbsCurve3D,
    cb: &mut NurbsCurve3D,
    c: &SquareBoundaryConstraint,
    range: [f64; 2],
) -> Result<(), PrimarySurfaceError> {
    let layout = along_layout(&c.master_surface, c.master_edge);
    insert_master_subrange_knots(ca, cb, layout, range)?;
    let need_interior = 2 * (continuity_rank(c.continuity) + 1);
    ensure_subrange_greville_density(ca, cb, [0.0, 1.0], need_interior)
}

fn insert_master_subrange_knots(
    ca: &mut NurbsCurve3D,
    cb: &mut NurbsCurve3D,
    (deg, poles, knots): (usize, usize, &[f64]),
    [u0, u1]: [f64; 2],
) -> Result<(), PrimarySurfaceError> {
    let span = knots[poles] - knots[deg];
    if span <= SINGULARITY_TOL || u1 <= u0 + SINGULARITY_TOL {
        return Ok(());
    }
    let slice = &knots[(deg + 1)..poles];
    for &kv in slice {
        let u = (kv - knots[deg]) / span;
        if u > u0 + CURVE_PARAM_KNOT_TOL && u < u1 - CURVE_PARAM_KNOT_TOL {
            let need = knot_mult_in(slice, kv, CURVE_PARAM_KNOT_TOL * span);
            insert_knot_with_mirror(ca, cb, (u - u0) / (u1 - u0), need, true)?;
        }
    }
    Ok(())
}

fn refine_subrange_knots(
    ca: &mut NurbsCurve3D,
    cb: &mut NurbsCurve3D,
    c: &SquareBoundaryConstraint,
    [t0, t1]: [f64; 2],
) -> Result<(), PrimarySurfaceError> {
    let deg = ca.degree.max(cb.degree);
    insert_pair_knot_mult(ca, cb, t0, deg)?;
    insert_pair_knot_mult(ca, cb, t1, deg)?;
    let (m_deg, m_poles, m_knots) = along_layout(&c.master_surface, c.master_edge);
    sync_interior_knots_in_range(ca, cb, m_knots, (m_deg, m_poles), [t0, t1])?;
    let need_interior = 2 * (continuity_rank(c.continuity) + 1);
    ensure_subrange_greville_density(ca, cb, [t0, t1], need_interior)
}

fn ensure_subrange_greville_density(
    ca: &mut NurbsCurve3D,
    cb: &mut NurbsCurve3D,
    [t0, t1]: [f64; 2],
    need_interior: usize,
) -> Result<(), PrimarySurfaceError> {
    for _ in 0..16 {
        let xi = greville_abscissae(ca.control_points.len(), ca.degree, &ca.knots);
        if count_interior_stations(&xi, [t0, t1]) >= need_interior {
            break;
        }
        let mid = widest_span_mid(&ca.knots, ca.degree, ca.control_points.len(), [t0, t1]);
        insert_symmetric_subrange_knot(ca, cb, mid, [t0, t1])?;
    }
    Ok(())
}

fn count_interior_stations(xi: &[f64], [t0, t1]: [f64; 2]) -> usize {
    xi.iter()
        .filter(|&&u| u > t0 + CURVE_PARAM_KNOT_TOL && u < t1 - CURVE_PARAM_KNOT_TOL)
        .count()
}

fn insert_symmetric_subrange_knot(
    ca: &mut NurbsCurve3D,
    cb: &mut NurbsCurve3D,
    mid: f64,
    [t0, t1]: [f64; 2],
) -> Result<(), PrimarySurfaceError> {
    insert_pair_knot_mult(ca, cb, mid, 1)?;
    let mirror = t0 + t1 - mid;
    if (mirror - mid).abs() > CURVE_PARAM_KNOT_TOL {
        insert_pair_knot_mult(ca, cb, mirror, 1)?;
    }
    Ok(())
}

fn widest_span_mid(knots: &[f64], deg: usize, poles: usize, [t0, t1]: [f64; 2]) -> f64 {
    (deg..poles)
        .filter(|&i| knots[i] >= t0 - COARSE_SOLVER_TOL && knots[i + 1] <= t1 + COARSE_SOLVER_TOL)
        .map(|i| (knots[i + 1] - knots[i], 0.5 * (knots[i] + knots[i + 1])))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(0.5 * (t0 + t1), |(_, m)| m)
}

pub(super) fn sync_interior_knots(
    ca: &mut NurbsCurve3D,
    cb: &mut NurbsCurve3D,
    knots: &[f64],
    (deg, poles, mirror): (usize, usize, bool),
) -> Result<(), PrimarySurfaceError> {
    let span = knots[poles] - knots[deg];
    if span <= SINGULARITY_TOL {
        return Ok(());
    }
    let slice = &knots[(deg + 1)..poles];
    for &kv in slice {
        let u = (kv - knots[deg]) / span;
        let need = knot_mult_in(slice, kv, COARSE_SOLVER_TOL * span);
        insert_knot_with_mirror(ca, cb, u, need, mirror)?;
    }
    Ok(())
}

fn insert_knot_with_mirror(
    ca: &mut NurbsCurve3D,
    cb: &mut NurbsCurve3D,
    u: f64,
    need: usize,
    mirror: bool,
) -> Result<(), PrimarySurfaceError> {
    insert_pair_knot_mult(ca, cb, u, need)?;
    if mirror {
        insert_pair_knot_mult(ca, cb, 1.0 - u, need)?;
    }
    Ok(())
}

fn sync_interior_knots_in_range(
    ca: &mut NurbsCurve3D,
    cb: &mut NurbsCurve3D,
    knots: &[f64],
    (deg, poles): (usize, usize),
    [t0, t1]: [f64; 2],
) -> Result<(), PrimarySurfaceError> {
    let span = knots[poles] - knots[deg];
    if span <= SINGULARITY_TOL {
        return Ok(());
    }
    let slice = &knots[(deg + 1)..poles];
    for &kv in slice {
        let u = (kv - knots[deg]) / span;
        let need = knot_mult_in(slice, kv, COARSE_SOLVER_TOL * span);
        insert_pair_knot_mult(ca, cb, t0 + u * (t1 - t0), need)?;
        insert_pair_knot_mult(ca, cb, t0 + (1.0 - u) * (t1 - t0), need)?;
    }
    Ok(())
}

fn knot_mult_in(slice: &[f64], kv: f64, tol: f64) -> usize {
    slice.iter().filter(|&&x| (x - kv).abs() <= tol).count()
}

fn insert_pair_knot_mult(
    ca: &mut NurbsCurve3D,
    cb: &mut NurbsCurve3D,
    u: f64,
    need: usize,
) -> Result<(), PrimarySurfaceError> {
    if u <= COARSE_SOLVER_TOL || u >= 1.0 - COARSE_SOLVER_TOL {
        return Ok(());
    }
    insert_curve_knot_to_mult(ca, u, need)?;
    insert_curve_knot_to_mult(cb, u, need)
}

fn insert_curve_knot_to_mult(
    curve: &mut NurbsCurve3D,
    u: f64,
    need: usize,
) -> Result<(), PrimarySurfaceError> {
    let interior = &curve.knots[(curve.degree + 1)..curve.control_points.len()];
    let have = knot_mult_in(interior, u, COARSE_SOLVER_TOL);
    let add = need.min(curve.degree).saturating_sub(have);
    if add > 0 {
        *curve = insert_curve_knot(curve, u, add).map_err(PrimarySurfaceError::InvalidInput)?;
    }
    Ok(())
}

fn edge_slot_index(edge: SurfaceBoundaryEdge) -> usize {
    match edge {
        SurfaceBoundaryEdge::UMin => 0,
        SurfaceBoundaryEdge::UMax => 1,
        SurfaceBoundaryEdge::VMin => 2,
        SurfaceBoundaryEdge::VMax => 3,
    }
}

fn compute_edge_locks(constraints: &[SquareBoundaryConstraint]) -> [usize; 4] {
    let mut locks = [1usize; 4];
    for c in constraints {
        let idx = edge_slot_index(c.slave_edge);
        locks[idx] = locks[idx].max(continuity_rank(c.continuity) + 1);
    }
    locks
}

fn apply_locked_crown(patch: &mut NurbsSurfacePatch, crown: f64, locks: [usize; 4]) {
    let (u_lo, u_hi) = (locks[0], patch.poles_u().saturating_sub(locks[1]));
    let (v_lo, v_hi) = (locks[2], patch.poles_v().saturating_sub(locks[3]));
    if u_lo >= u_hi || v_lo >= v_hi {
        return;
    }
    let normal = patch.normal(0.5, 0.5).unwrap_or([0.0, 0.0, 1.0]);
    let (u_span, v_span) = ((u_hi - u_lo + 1) as f64, (v_hi - v_lo + 1) as f64);
    for (iu, row) in patch.cv_grid[u_lo..u_hi].iter_mut().enumerate() {
        let su = (std::f64::consts::PI * ((iu + 1) as f64 / u_span)).sin();
        for (iv, pole) in row[v_lo..v_hi].iter_mut().enumerate() {
            let sv = (std::f64::consts::PI * ((iv + 1) as f64 / v_span)).sin();
            let shift = vec3::scale(normal, crown * su * sv);
            *pole = vec3::add(*pole, shift);
        }
    }
}

pub(super) fn elevate_curve_min_degree(
    curve: &NurbsCurve3D,
    target_degree: usize,
) -> Result<NurbsCurve3D, PrimarySurfaceError> {
    if curve.degree >= target_degree {
        return Ok(curve.clone());
    }
    elevate_curve_degree(curve, target_degree).map_err(PrimarySurfaceError::InvalidInput)
}
