// SPDX-License-Identifier: GPL-2.0-only
//! Continuity-aware Coons `Square` patch evaluation (`G0Position`..`G3CurvatureRate`),
//! adjacent-surface alignment, and interior guide-rail fitting (#4251).

use super::eval_ops::apply_guide_rails;
use super::{SquareBoundaryConstraint, SquareBoundaryOptions};
use crate::surfacing::align_rebuild::{
    AlignModifyMode, AlignSurfaceOptions, align_surface_edge_with_options, elevate_curve_degree,
    insert_curve_knot, surface_align::extract_cross_isoparm,
};
use crate::surfacing::fillets_blends::{SurfaceEdgeSide, extract_edge_curve};
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch, PrimarySurfaceError, square_coons_patch,
};
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::surfacing::{ContinuityOrder, NurbsCurve3D};
use crate::tolerances::{COARSE_SOLVER_TOL, CONFUSION_TOL, SINGULARITY_TOL};
use crate::vec3;

/// Bundled inputs for `eval_square_with_options` (#4251).
pub(super) struct SquarePatchInput<'a> {
    pub c0: &'a NurbsCurve3D,
    pub c1: &'a NurbsCurve3D,
    pub d0: &'a NurbsCurve3D,
    pub d1: &'a NurbsCurve3D,
    pub crown: f64,
    pub boundary_continuity: Option<ContinuityOrder>,
}

struct EdgeSlot {
    rank: usize,
    grid: Vec<Vec<[f64; 3]>>,
}

/// Evaluate a constrained/guided 4-boundary Coons `Square` patch with adjacent-surface
/// `G0..G3` continuity, interior guide rails, and locked-boundary crown (#4251).
pub(super) fn eval_square_with_options(
    input: &SquarePatchInput<'_>,
    opts: &SquareBoundaryOptions,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let (u_deg, v_deg, min_u, min_v) = compute_grid_targets(input, opts);
    let (mut c0, mut c1) =
        prepare_curve_pair(input.c0, input.c1, u_deg, min_u, &opts.constraints, true)?;
    let (mut d0, mut d1) =
        prepare_curve_pair(input.d0, input.d1, v_deg, min_v, &opts.constraints, false)?;
    let mut patch = square_coons_patch(&c0, &c1, &d0, &d1)?;
    if !opts.constraints.is_empty() {
        patch = apply_constraints_unified(
            &mut c0,
            &mut c1,
            &mut d0,
            &mut d1,
            &patch,
            &opts.constraints,
        )?;
    }
    let locks = compute_edge_locks(&opts.constraints);
    if !opts.guide_rails.is_empty() {
        apply_guide_rails(&mut patch, &opts.guide_rails, locks)?;
    }
    if input.crown.abs() > CONFUSION_TOL {
        apply_locked_crown(&mut patch, input.crown, locks);
    }
    Ok(patch)
}

fn continuity_rank(order: ContinuityOrder) -> usize {
    (order.minimum_cross_degree() / 2) as usize
}

fn compute_grid_targets(
    input: &SquarePatchInput<'_>,
    opts: &SquareBoundaryOptions,
) -> (usize, usize, usize, usize) {
    let max_rank = opts
        .constraints
        .iter()
        .map(|c| continuity_rank(c.continuity))
        .max()
        .unwrap_or(0);
    let has_u = opts.constraints.iter().any(|c| !is_u_running(c.slave_edge));
    let has_v = opts.constraints.iter().any(|c| is_u_running(c.slave_edge));
    let interior = !opts.guide_rails.is_empty() || input.crown.abs() > CONFUSION_TOL;
    let rank_deg = (2 * max_rank + 1).max(if interior { 3 } else { 1 });
    let u_deg = axis_target_deg(input.c0, input.c1, rank_deg, &opts.constraints, true);
    let v_deg = axis_target_deg(input.d0, input.d1, rank_deg, &opts.constraints, false);
    let extra = if interior {
        3
    } else if has_u && has_v && max_rank >= 1 {
        2
    } else {
        0
    };
    let min_poles = 2 * (max_rank + 1) + extra;
    (
        u_deg,
        v_deg,
        (u_deg + 1).max(min_poles),
        (v_deg + 1).max(min_poles),
    )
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

fn along_layout(patch: &NurbsSurfacePatch, edge: SurfaceBoundaryEdge) -> (usize, usize, &[f64]) {
    if is_u_running(edge) {
        (patch.u_degree, patch.poles_u(), &patch.u_knots)
    } else {
        (patch.v_degree, patch.poles_v(), &patch.v_knots)
    }
}

fn prepare_curve_pair(
    a: &NurbsCurve3D,
    b: &NurbsCurve3D,
    target_deg: usize,
    min_poles: usize,
    constraints: &[SquareBoundaryConstraint],
    u_axis: bool,
) -> Result<(NurbsCurve3D, NurbsCurve3D), PrimarySurfaceError> {
    let mut ca = elevate_curve_min_degree(&a.normalized_domain(), target_deg)?;
    let mut cb = elevate_curve_min_degree(&b.normalized_domain(), target_deg)?;
    for c in constraints
        .iter()
        .filter(|c| is_u_running(c.slave_edge) == u_axis)
    {
        let (deg, poles, knots) = along_layout(&c.master_surface, c.master_edge);
        sync_interior_knots(&mut ca, &mut cb, knots, deg, poles, true)?;
    }
    while ca.control_points.len().min(cb.control_points.len()) < min_poles {
        let mid = widest_span_mid(&ca.knots, ca.degree, ca.control_points.len());
        ca = insert_curve_knot(&ca, mid, 1).map_err(PrimarySurfaceError::InvalidInput)?;
        cb = insert_curve_knot(&cb, mid, 1).map_err(PrimarySurfaceError::InvalidInput)?;
    }
    Ok((ca, cb))
}

fn widest_span_mid(knots: &[f64], deg: usize, poles: usize) -> f64 {
    (deg..poles)
        .map(|i| (knots[i + 1] - knots[i], 0.5 * (knots[i] + knots[i + 1])))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(0.5, |(_, m)| m)
}

fn apply_constraints_unified(
    c0: &mut NurbsCurve3D,
    c1: &mut NurbsCurve3D,
    d0: &mut NurbsCurve3D,
    d1: &mut NurbsCurve3D,
    base: &NurbsSurfacePatch,
    constraints: &[SquareBoundaryConstraint],
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let aligned = align_all_constraints(base, constraints)?;
    let mismatch = aligned
        .iter()
        .any(|(_, p)| p.poles_u() != base.poles_u() || p.poles_v() != base.poles_v());
    if !mismatch {
        return merge_aligned_list(base, aligned);
    }
    for (_, p) in &aligned {
        sync_interior_knots(c0, c1, &p.u_knots, p.u_degree, p.poles_u(), false)?;
        sync_interior_knots(d0, d1, &p.v_knots, p.v_degree, p.poles_v(), false)?;
    }
    let refined = square_coons_patch(c0, c1, d0, d1)?;
    let re_aligned = align_all_constraints(&refined, constraints)?;
    merge_aligned_list(&refined, re_aligned)
}

fn sync_interior_knots(
    ca: &mut NurbsCurve3D,
    cb: &mut NurbsCurve3D,
    knots: &[f64],
    deg: usize,
    poles: usize,
    include_mirror: bool,
) -> Result<(), PrimarySurfaceError> {
    let span = knots[poles] - knots[deg];
    if span <= SINGULARITY_TOL {
        return Ok(());
    }
    let slice = &knots[(deg + 1)..poles];
    for &kv in slice {
        let u = (kv - knots[deg]) / span;
        let need = slice
            .iter()
            .filter(|&&x| (x - kv).abs() <= COARSE_SOLVER_TOL * span)
            .count();
        insert_pair_knot_mult(ca, cb, u, need)?;
        if include_mirror {
            insert_pair_knot_mult(ca, cb, 1.0 - u, need)?;
        }
    }
    Ok(())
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
    let have = interior
        .iter()
        .filter(|&&k| (k - u).abs() <= COARSE_SOLVER_TOL)
        .count();
    let add = need.min(curve.degree).saturating_sub(have);
    if add > 0 {
        *curve = insert_curve_knot(curve, u, add).map_err(PrimarySurfaceError::InvalidInput)?;
    }
    Ok(())
}

fn align_all_constraints(
    base: &NurbsSurfacePatch,
    constraints: &[SquareBoundaryConstraint],
) -> Result<Vec<(SquareBoundaryConstraint, NurbsSurfacePatch)>, PrimarySurfaceError> {
    let mut out = Vec::with_capacity(constraints.len());
    for c in constraints {
        if let Some(patch) = align_single_constraint(base, c)? {
            out.push((c.clone(), patch));
        }
    }
    Ok(out)
}

fn merge_aligned_list(
    base: &NurbsSurfacePatch,
    aligned: Vec<(SquareBoundaryConstraint, NurbsSurfacePatch)>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let mut slots: [Option<EdgeSlot>; 4] = [None, None, None, None];
    for (c, p) in aligned {
        if p.poles_u() != base.poles_u() || p.poles_v() != base.poles_v() {
            return Err(PrimarySurfaceError::InvalidInput(
                "square constraint grid mismatch".into(),
            ));
        }
        slots[edge_slot_index(c.slave_edge)] = Some(EdgeSlot {
            rank: continuity_rank(c.continuity),
            grid: p.cv_grid,
        });
    }
    let grid = merge_aligned_grids(base, &slots);
    NurbsSurfacePatch::new(
        base.u_degree,
        base.v_degree,
        base.u_knots.clone(),
        base.v_knots.clone(),
        grid,
        base.weights.clone(),
    )
}

fn align_single_constraint(
    base: &NurbsSurfacePatch,
    c: &SquareBoundaryConstraint,
) -> Result<Option<NurbsSurfacePatch>, PrimarySurfaceError> {
    if c.continuity == ContinuityOrder::FreeBoundary {
        return Ok(None);
    }
    let user_scale = validated_tangent_scale(c.tangent_scale)?;
    let comp = corner_scale_compensation(&c.master_surface, c.master_edge, base, c.slave_edge);
    let opts = AlignSurfaceOptions {
        modify: AlignModifyMode::Edge,
        tangent_scale: user_scale * comp,
        curvature_scale: 1.0,
    };
    align_surface_edge_with_options(
        &c.master_surface,
        c.master_edge,
        base,
        c.slave_edge,
        c.continuity,
        opts,
    )
    .map(Some)
    .map_err(PrimarySurfaceError::InvalidInput)
}

fn validated_tangent_scale(raw: f64) -> Result<f64, PrimarySurfaceError> {
    if !raw.is_finite() || raw < 0.0 {
        let msg = format!("square tangent_scale ({raw}) must be finite and >= 0");
        return Err(PrimarySurfaceError::InvalidInput(msg));
    }
    Ok(if raw == 0.0 { 1.0 } else { raw })
}

fn edge_slot_index(edge: SurfaceBoundaryEdge) -> usize {
    match edge {
        SurfaceBoundaryEdge::UMin => 0,
        SurfaceBoundaryEdge::UMax => 1,
        SurfaceBoundaryEdge::VMin => 2,
        SurfaceBoundaryEdge::VMax => 3,
    }
}

fn corner_scale_compensation(
    master: &NurbsSurfacePatch,
    m_edge: SurfaceBoundaryEdge,
    slave: &NurbsSurfacePatch,
    s_edge: SurfaceBoundaryEdge,
) -> f64 {
    let flipped = edges_reversed(master, m_edge, slave, s_edge);
    let (mut sum_m, mut sum_s, mut c_m, mut c_s) = (0.0, 0.0, 0.0, 0.0);
    for &s in &[0.0, 0.25, 0.5, 0.75, 1.0] {
        let Some((dm, ds)) = isoparm_cross_speeds(master, m_edge, slave, s_edge, s, flipped) else {
            return 1.0;
        };
        (sum_m, sum_s) = (sum_m + dm, sum_s + ds);
        if s == 0.0 || s == 1.0 {
            (c_m, c_s) = (c_m + dm, c_s + ds);
        }
    }
    if sum_m.min(sum_s).min(c_m).min(c_s) <= SINGULARITY_TOL {
        return 1.0;
    }
    let (est, corner) = (
        (sum_s / sum_m).clamp(0.1, 10.0),
        (c_s / c_m).clamp(0.1, 10.0),
    );
    (corner / est).clamp(0.25, 4.0)
}

fn isoparm_cross_speeds(
    master: &NurbsSurfacePatch,
    m_edge: SurfaceBoundaryEdge,
    slave: &NurbsSurfacePatch,
    s_edge: SurfaceBoundaryEdge,
    s: f64,
    flipped: bool,
) -> Option<(f64, f64)> {
    let sm = if flipped { 1.0 - s } else { s };
    let im = extract_cross_isoparm(master, m_edge, sm).ok()?;
    let is = extract_cross_isoparm(slave, s_edge, s).ok()?;
    let dm = vec3::norm(im.d1(edge_end_param(&im, m_edge)));
    let ds = vec3::norm(is.d1(edge_end_param(&is, s_edge)));
    Some((dm, ds))
}

fn edges_reversed(
    master: &NurbsSurfacePatch,
    m_edge: SurfaceBoundaryEdge,
    slave: &NurbsSurfacePatch,
    s_edge: SurfaceBoundaryEdge,
) -> bool {
    let (Ok(mb), Ok(sb)) = (
        extract_edge_curve(master, to_edge_side(m_edge)),
        extract_edge_curve(slave, to_edge_side(s_edge)),
    ) else {
        return false;
    };
    let fwd = vec3::dist(sb.eval(0.0), mb.eval(0.0)) + vec3::dist(sb.eval(1.0), mb.eval(1.0));
    let rev = vec3::dist(sb.eval(0.0), mb.eval(1.0)) + vec3::dist(sb.eval(1.0), mb.eval(0.0));
    rev + crate::tolerances::DIRECTION_TOL < fwd
}

fn edge_end_param(curve: &NurbsCurve3D, edge: SurfaceBoundaryEdge) -> f64 {
    let (t0, t1) = curve.domain();
    match edge {
        SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::VMin => t0,
        SurfaceBoundaryEdge::UMax | SurfaceBoundaryEdge::VMax => t1,
    }
}

fn to_edge_side(edge: SurfaceBoundaryEdge) -> SurfaceEdgeSide {
    match edge {
        SurfaceBoundaryEdge::UMin => SurfaceEdgeSide::UMin,
        SurfaceBoundaryEdge::UMax => SurfaceEdgeSide::UMax,
        SurfaceBoundaryEdge::VMin => SurfaceEdgeSide::VMin,
        SurfaceBoundaryEdge::VMax => SurfaceEdgeSide::VMax,
    }
}

fn merge_aligned_grids(
    base: &NurbsSurfacePatch,
    slots: &[Option<EdgeSlot>; 4],
) -> Vec<Vec<[f64; 3]>> {
    let (nu, nv) = (base.poles_u(), base.poles_v());
    let mut grid = base.cv_grid.clone();
    for (iu, row) in grid.iter_mut().enumerate() {
        for (iv, cv) in row.iter_mut().enumerate() {
            let u_pt = axis_claim((iu, iv), nu, true, [&slots[0], &slots[1]]);
            let v_pt = axis_claim((iv, iu), nv, false, [&slots[2], &slots[3]]);
            *cv = match (u_pt, v_pt) {
                (Some((du, a)), Some((dv, _))) if du < dv => a,
                (Some((du, _)), Some((dv, b))) if dv < du => b,
                (Some((_, a)), Some((_, b))) => vec3::lerp(a, b, 0.5),
                (Some((_, a)), None) | (None, Some((_, a))) => a,
                (None, None) => *cv,
            };
        }
    }
    grid
}

fn axis_claim(
    (c, o): (usize, usize),
    nc: usize,
    is_u: bool,
    pair: [&Option<EdgeSlot>; 2],
) -> Option<(usize, [f64; 3])> {
    let at = |s: &EdgeSlot| if is_u { s.grid[c][o] } else { s.grid[o][c] };
    if let Some(s) = pair[0]
        && c <= s.rank
    {
        return Some((c, at(s)));
    }
    if let Some(s) = pair[1]
        && c + s.rank + 1 >= nc
    {
        return Some((nc - 1 - c, at(s)));
    }
    None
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
    for iu in u_lo..u_hi {
        let su = (std::f64::consts::PI * ((iu - u_lo + 1) as f64 / u_span)).sin();
        for iv in v_lo..v_hi {
            let sv = (std::f64::consts::PI * ((iv - v_lo + 1) as f64 / v_span)).sin();
            let shift = vec3::scale(normal, crown * su * sv);
            patch.cv_grid[iu][iv] = vec3::add(patch.cv_grid[iu][iv], shift);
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
