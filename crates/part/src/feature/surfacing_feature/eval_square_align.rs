// SPDX-License-Identifier: GPL-2.0-only
//! Adjacent-surface boundary alignment orchestration, cross-scale estimation, and
//! multi-side grid merging for `Square` Coons patches (#4251).

#[path = "eval_square_fairing.rs"]
mod fairing;
#[path = "eval_square_subrange.rs"]
mod subrange;

use super::super::to_edge_side;
use super::{SquareBoundaryConstraint, along_layout, continuity_rank, sync_interior_knots};
use crate::surfacing::align_rebuild::{
    AlignModifyMode, AlignSurfaceOptions, align_surface_edge_with_options,
    surface_align::extract_cross_isoparm,
};
use crate::surfacing::curves_math::endpoints_prefer_reversed;
use crate::surfacing::fillets_blends::extract_edge_curve;
use crate::surfacing::primary_surfaces::{NurbsSurfacePatch, PrimarySurfaceError, SquareFill};
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::surfacing::{ContinuityOrder, NurbsCurve3D};
use crate::tolerances::SINGULARITY_TOL;
use crate::vec3;

const ALL_SIDES: [SurfaceBoundaryEdge; 4] = [
    SurfaceBoundaryEdge::UMin,
    SurfaceBoundaryEdge::UMax,
    SurfaceBoundaryEdge::VMin,
    SurfaceBoundaryEdge::VMax,
];

pub(super) struct EdgeSlot {
    pub(super) ranks: Vec<Option<usize>>,
    pub(super) grid: Vec<Vec<[f64; 3]>>,
}

pub(super) struct AlignedSide {
    pub(super) slot: EdgeSlot,
    pub(super) u_degree: usize,
    pub(super) v_degree: usize,
    pub(super) u_knots: Vec<f64>,
    pub(super) v_knots: Vec<f64>,
}

impl AlignedSide {
    fn poles_u(&self) -> usize {
        self.slot.grid.len()
    }
    fn poles_v(&self) -> usize {
        self.slot.grid.first().map_or(0, Vec::len)
    }
}

pub(super) type CurveQuadMut<'a> = (
    &'a mut NurbsCurve3D,
    &'a mut NurbsCurve3D,
    &'a mut NurbsCurve3D,
    &'a mut NurbsCurve3D,
);

pub(super) fn apply_constraints_unified(
    curves: CurveQuadMut<'_>,
    base: &NurbsSurfacePatch,
    constraints: &[SquareBoundaryConstraint],
    fill: &SquareFill,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let sides = align_all_sides(base, constraints)?;
    if !has_grid_mismatch(base, &sides) {
        return merge_side_slots(base, sides);
    }
    let (c0, c1, d0, d1) = curves;
    sync_side_knots((c0, c1, d0, d1), &sides)?;
    let refined = fill.patch([c0, c1, d0, d1])?;
    let re_aligned = align_all_sides(&refined, constraints)?;
    merge_side_slots(&refined, re_aligned)
}

fn has_grid_mismatch(base: &NurbsSurfacePatch, sides: &[Option<AlignedSide>; 4]) -> bool {
    sides
        .iter()
        .flatten()
        .any(|s| s.poles_u() != base.poles_u() || s.poles_v() != base.poles_v())
}

fn sync_side_knots(
    (c0, c1, d0, d1): CurveQuadMut<'_>,
    sides: &[Option<AlignedSide>; 4],
) -> Result<(), PrimarySurfaceError> {
    for side in sides.iter().flatten() {
        let u_info = (side.u_degree, side.poles_u(), false);
        let v_info = (side.v_degree, side.poles_v(), false);
        sync_interior_knots(c0, c1, &side.u_knots, u_info)?;
        sync_interior_knots(d0, d1, &side.v_knots, v_info)?;
    }
    Ok(())
}

fn align_all_sides(
    base: &NurbsSurfacePatch,
    constraints: &[SquareBoundaryConstraint],
) -> Result<[Option<AlignedSide>; 4], PrimarySurfaceError> {
    let mut out: [Option<AlignedSide>; 4] = [None, None, None, None];
    for (idx, side) in ALL_SIDES.into_iter().enumerate() {
        let active: Vec<&SquareBoundaryConstraint> = constraints
            .iter()
            .filter(|c| c.slave_edge == side && c.continuity != ContinuityOrder::FreeBoundary)
            .collect();
        out[idx] = align_one_side(base, side, &active)?;
    }
    Ok(out)
}

fn align_one_side(
    base: &NurbsSurfacePatch,
    side: SurfaceBoundaryEdge,
    active: &[&SquareBoundaryConstraint],
) -> Result<Option<AlignedSide>, PrimarySurfaceError> {
    if active.is_empty() {
        return Ok(None);
    }
    if active.len() == 1
        && active[0].param_range.is_none()
        && active[0].master_param_range.is_none()
    {
        return align_full_edge_constraint(base, active[0]).map(Some);
    }
    subrange::align_subrange_side(base, side, active).map(Some)
}

fn align_full_edge_constraint(
    base: &NurbsSurfacePatch,
    c: &SquareBoundaryConstraint,
) -> Result<AlignedSide, PrimarySurfaceError> {
    let scale = validated_tangent_scale(c.tangent_scale)?
        * corner_scale_compensation(&c.master_surface, c.master_edge, base, c.slave_edge);
    let opts = AlignSurfaceOptions {
        modify: AlignModifyMode::Edge,
        tangent_scale: scale,
        ..Default::default()
    };
    let (m, me, se) = (&c.master_surface, c.master_edge, c.slave_edge);
    let p = align_surface_edge_with_options(m, me, base, se, c.continuity, opts)
        .map_err(PrimarySurfaceError::InvalidInput)?;
    Ok(full_aligned_side(p, se, c.continuity))
}

fn full_aligned_side(
    p: NurbsSurfacePatch,
    slave_edge: SurfaceBoundaryEdge,
    continuity: ContinuityOrder,
) -> AlignedSide {
    let along = along_layout(&p, slave_edge).1;
    let slot = EdgeSlot {
        ranks: vec![Some(continuity_rank(continuity)); along],
        grid: p.cv_grid,
    };
    AlignedSide {
        slot,
        u_degree: p.u_degree,
        v_degree: p.v_degree,
        u_knots: p.u_knots,
        v_knots: p.v_knots,
    }
}

fn merge_side_slots(
    base: &NurbsSurfacePatch,
    sides: [Option<AlignedSide>; 4],
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if has_grid_mismatch(base, &sides) {
        let msg = "square constraint grid mismatch".into();
        return Err(PrimarySurfaceError::InvalidInput(msg));
    }
    let slots = sides.map(|s| s.map(|a| a.slot));
    let grid = merge_aligned_grids(base, &slots)?;
    let (uk, vk, ws) = (
        base.u_knots.clone(),
        base.v_knots.clone(),
        base.weights.clone(),
    );
    NurbsSurfacePatch::new(base.u_degree, base.v_degree, uk, vk, grid, ws)
}

fn merge_aligned_grids(
    base: &NurbsSurfacePatch,
    slots: &[Option<EdgeSlot>; 4],
) -> Result<Vec<Vec<[f64; 3]>>, PrimarySurfaceError> {
    let (nu, nv) = (base.poles_u(), base.poles_v());
    let mut fixed = vec![vec![false; nv]; nu];
    let mut delta = vec![vec![[0.0; 3]; nv]; nu];
    collect_claimed_deltas(base, slots, &mut fixed, &mut delta);
    fairing::fair_interior_deltas(&fixed, &mut delta, max_slot_rank(slots))
        .map_err(PrimarySurfaceError::DegenerateGeometry)?;
    Ok(apply_grid_deltas(&base.cv_grid, &delta))
}

fn max_slot_rank(slots: &[Option<EdgeSlot>; 4]) -> usize {
    slots
        .iter()
        .flatten()
        .flat_map(|s| s.ranks.iter().copied().flatten())
        .max()
        .unwrap_or(0)
}

fn collect_claimed_deltas(
    base: &NurbsSurfacePatch,
    slots: &[Option<EdgeSlot>; 4],
    fixed: &mut [Vec<bool>],
    delta: &mut [Vec<[f64; 3]>],
) {
    let nu = base.poles_u();
    for iu in 0..nu {
        collect_claimed_row(base, slots, iu, &mut fixed[iu], &mut delta[iu]);
    }
}

fn collect_claimed_row(
    base: &NurbsSurfacePatch,
    slots: &[Option<EdgeSlot>; 4],
    iu: usize,
    fixed_row: &mut [bool],
    delta_row: &mut [[f64; 3]],
) {
    let (nu, nv) = (base.poles_u(), base.poles_v());
    let u_edge = iu == 0 || iu + 1 == nu;
    for iv in 0..nv {
        let u_pt = axis_claim((iu, iv), nu, true, [&slots[0], &slots[1]]);
        let v_pt = axis_claim((iv, iu), nv, false, [&slots[2], &slots[3]]);
        if let Some(cv) = claimed_cv(u_pt, v_pt) {
            fixed_row[iv] = true;
            delta_row[iv] = vec3::sub(cv, base.cv_grid[iu][iv]);
        } else if u_edge || iv == 0 || iv + 1 == nv {
            fixed_row[iv] = true;
        }
    }
}

fn claimed_cv(
    u_pt: Option<(usize, [f64; 3])>,
    v_pt: Option<(usize, [f64; 3])>,
) -> Option<[f64; 3]> {
    match (u_pt, v_pt) {
        (Some((du, a)), Some((dv, _))) if du < dv => Some(a),
        (Some((du, _)), Some((dv, b))) if dv < du => Some(b),
        (Some((_, a)), Some((_, b))) => Some(vec3::lerp(a, b, 0.5)),
        (Some((_, a)), None) | (None, Some((_, a))) => Some(a),
        (None, None) => None,
    }
}

fn apply_grid_deltas(base: &[Vec<[f64; 3]>], delta: &[Vec<[f64; 3]>]) -> Vec<Vec<[f64; 3]>> {
    base.iter()
        .zip(delta)
        .map(|(b_row, d_row)| {
            b_row
                .iter()
                .zip(d_row)
                .map(|(&b, &d)| vec3::add(b, d))
                .collect()
        })
        .collect()
}

fn axis_claim(
    (c, o): (usize, usize),
    nc: usize,
    is_u: bool,
    pair: [&Option<EdgeSlot>; 2],
) -> Option<(usize, [f64; 3])> {
    let at = |s: &EdgeSlot| if is_u { s.grid[c][o] } else { s.grid[o][c] };
    if let Some(s) = pair[0]
        && slot_rank(s, o).is_some_and(|r| c <= r)
    {
        return Some((c, at(s)));
    }
    if let Some(s) = pair[1]
        && slot_rank(s, o).is_some_and(|r| c + r + 1 >= nc)
    {
        return Some((nc - 1 - c, at(s)));
    }
    None
}

fn slot_rank(slot: &EdgeSlot, o: usize) -> Option<usize> {
    slot.ranks.get(o).copied().flatten()
}

pub(super) fn validated_tangent_scale(raw: f64) -> Result<f64, PrimarySurfaceError> {
    if !raw.is_finite() || raw < 0.0 {
        let msg = format!("square tangent_scale ({raw}) must be finite and >= 0");
        return Err(PrimarySurfaceError::InvalidInput(msg));
    }
    Ok(if raw == 0.0 { 1.0 } else { raw })
}

fn corner_scale_compensation(
    master: &NurbsSurfacePatch,
    m_edge: SurfaceBoundaryEdge,
    slave: &NurbsSurfacePatch,
    s_edge: SurfaceBoundaryEdge,
) -> f64 {
    let u = [0.0, 1.0];
    let flip = subrange_edges_reversed(master, m_edge, slave, s_edge, u, u);
    let Some((sm, ss, cm, cs)) = sample_cross_sums((master, m_edge), (slave, s_edge), u, u, flip)
    else {
        return 1.0;
    };
    if sm.min(ss).min(cm).min(cs) <= SINGULARITY_TOL {
        return 1.0;
    }
    ((cs / cm).clamp(0.1, 10.0) / (ss / sm).clamp(0.1, 10.0)).clamp(0.25, 4.0)
}

pub(super) fn subrange_cross_scale(
    master: (&NurbsSurfacePatch, SurfaceBoundaryEdge),
    slave: (&NurbsSurfacePatch, SurfaceBoundaryEdge),
    slave_range: [f64; 2],
    master_range: [f64; 2],
    flipped: bool,
) -> f64 {
    let Some((sum_m, sum_s, _, _)) =
        sample_cross_sums(master, slave, slave_range, master_range, flipped)
    else {
        return 1.0;
    };
    if sum_m <= SINGULARITY_TOL || sum_s <= SINGULARITY_TOL {
        return 1.0;
    }
    (sum_s / sum_m).clamp(0.1, 10.0)
}

fn sample_cross_sums(
    (master, m_edge): (&NurbsSurfacePatch, SurfaceBoundaryEdge),
    (slave, s_edge): (&NurbsSurfacePatch, SurfaceBoundaryEdge),
    [t0, t1]: [f64; 2],
    [u0, u1]: [f64; 2],
    flipped: bool,
) -> Option<(f64, f64, f64, f64)> {
    let (mut sum_m, mut sum_s, mut c_m, mut c_s) = (0.0, 0.0, 0.0, 0.0);
    for &f in &[0.0, 0.25, 0.5, 0.75, 1.0] {
        let fm = if flipped { 1.0 - f } else { f };
        let s_m = u0 + fm * (u1 - u0);
        let s_s = t0 + f * (t1 - t0);
        let (dm, ds) = isoparm_cross_speeds(master, m_edge, slave, s_edge, s_m, s_s)?;
        (sum_m, sum_s) = (sum_m + dm, sum_s + ds);
        if f == 0.0 || f == 1.0 {
            (c_m, c_s) = (c_m + dm, c_s + ds);
        }
    }
    Some((sum_m, sum_s, c_m, c_s))
}

fn isoparm_cross_speeds(
    master: &NurbsSurfacePatch,
    m_edge: SurfaceBoundaryEdge,
    slave: &NurbsSurfacePatch,
    s_edge: SurfaceBoundaryEdge,
    s_m: f64,
    s_s: f64,
) -> Option<(f64, f64)> {
    let im = extract_cross_isoparm(master, m_edge, s_m).ok()?;
    let is = extract_cross_isoparm(slave, s_edge, s_s).ok()?;
    let dm = vec3::norm(im.d1(edge_end_param(&im, m_edge)));
    let ds = vec3::norm(is.d1(edge_end_param(&is, s_edge)));
    Some((dm, ds))
}

pub(super) fn subrange_edges_reversed(
    master: &NurbsSurfacePatch,
    m_edge: SurfaceBoundaryEdge,
    slave: &NurbsSurfacePatch,
    s_edge: SurfaceBoundaryEdge,
    [t0, t1]: [f64; 2],
    [u0, u1]: [f64; 2],
) -> bool {
    let (Ok(mb), Ok(sb)) = (
        extract_edge_curve(master, to_edge_side(m_edge)),
        extract_edge_curve(slave, to_edge_side(s_edge)),
    ) else {
        return false;
    };
    endpoints_prefer_reversed((sb.eval(t0), sb.eval(t1)), (mb.eval(u0), mb.eval(u1)))
}

pub(super) fn edge_end_param(curve: &NurbsCurve3D, edge: SurfaceBoundaryEdge) -> f64 {
    let (t0, t1) = curve.domain();
    match edge {
        SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::VMin => t0,
        SurfaceBoundaryEdge::UMax | SurfaceBoundaryEdge::VMax => t1,
    }
}
