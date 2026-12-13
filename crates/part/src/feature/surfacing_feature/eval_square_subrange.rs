// SPDX-License-Identifier: GPL-2.0-only
//! Sub-range (`param_range: Some([t0, t1])`) boundary continuity alignment for multi-edge
//! `Square` sides (`5..=8` sided `fillSurface` / `boundaryPatch`) (#4251).

use super::super::{along_layout, continuity_rank};
use super::{
    AlignedSide, EdgeSlot, edge_end_param, subrange_edges_reversed, validated_tangent_scale,
};
use crate::feature::surfacing_feature::SquareBoundaryConstraint;
use crate::surfacing::NurbsCurve3D;
use crate::surfacing::align_rebuild::{
    curve_edit::{collocation_matrix, greville_abscissae},
    surface_align::extract_cross_isoparm,
};
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch, PrimarySurfaceError, basis::solve_linear_system,
};
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::tolerances::{CURVE_PARAM_KNOT_TOL, SINGULARITY_TOL};
use crate::vec3;

struct SubrangeAccum {
    sums: Vec<Vec<[f64; 3]>>,
    counts: Vec<Vec<usize>>,
    ranks: Vec<Option<usize>>,
}

#[derive(Clone, Copy)]
struct SubrangeCrossFlow {
    sign: f64,
    scale: f64,
    flipped: bool,
    master_range: [f64; 2],
}

pub(super) fn align_subrange_side(
    base: &NurbsSurfacePatch,
    side: SurfaceBoundaryEdge,
    active: &[&SquareBoundaryConstraint],
) -> Result<AlignedSide, PrimarySurfaceError> {
    let max_rank = max_active_rank(active);
    let (a_deg, a_poles, a_knots) = along_layout(base, side);
    let d_mat = boundary_deriv_matrix(base, side, max_rank)?;
    let xi = greville_abscissae(a_poles, a_deg, a_knots);
    let dom = (a_knots[a_deg], a_knots[a_poles]);
    let acc = collect_subrange_acc(base, active, &xi, dom, (max_rank, &d_mat))?;
    let mat = collocation_matrix(&xi, a_deg, a_knots);
    let grid = solve_subrange_grid(base, side, &mat, &acc)?;
    let slot = EdgeSlot {
        ranks: acc.ranks,
        grid,
    };
    Ok(aligned_side_from_base(base, slot))
}

fn collect_subrange_acc(
    base: &NurbsSurfacePatch,
    active: &[&SquareBoundaryConstraint],
    xi: &[f64],
    (t_min, t_max): (f64, f64),
    (max_rank, d_mat): (usize, &[Vec<f64>]),
) -> Result<SubrangeAccum, PrimarySurfaceError> {
    let s_vals = normalized_stations(xi, t_min, t_max);
    let mut acc = new_accum(max_rank, xi.len());
    for c in active {
        accum_subrange_constraint(base, c, &s_vals, d_mat, &mut acc)?;
    }
    Ok(acc)
}

fn max_active_rank(active: &[&SquareBoundaryConstraint]) -> usize {
    active
        .iter()
        .map(|c| continuity_rank(c.continuity))
        .max()
        .unwrap_or(0)
}

fn new_accum(max_rank: usize, poles: usize) -> SubrangeAccum {
    SubrangeAccum {
        sums: vec![vec![[0.0; 3]; poles]; max_rank + 1],
        counts: vec![vec![0; poles]; max_rank + 1],
        ranks: vec![None; poles],
    }
}

fn aligned_side_from_base(base: &NurbsSurfacePatch, slot: EdgeSlot) -> AlignedSide {
    AlignedSide {
        slot,
        u_degree: base.u_degree,
        v_degree: base.v_degree,
        u_knots: base.u_knots.clone(),
        v_knots: base.v_knots.clone(),
    }
}

fn normalized_stations(xi: &[f64], t_min: f64, t_max: f64) -> Vec<f64> {
    let span = (t_max - t_min).max(SINGULARITY_TOL);
    xi.iter()
        .map(|&x| ((x - t_min) / span).clamp(0.0, 1.0))
        .collect()
}

fn accum_subrange_constraint(
    base: &NurbsSurfacePatch,
    c: &SquareBoundaryConstraint,
    s_vals: &[f64],
    d_mat: &[Vec<f64>],
    acc: &mut SubrangeAccum,
) -> Result<(), PrimarySurfaceError> {
    let range = validated_param_range(c.param_range)?;
    let flow = compute_subrange_flow(base, c, range)?;
    accum_stations(c, range, flow, s_vals, d_mat, acc)
}

fn compute_subrange_flow(
    base: &NurbsSurfacePatch,
    c: &SquareBoundaryConstraint,
    range: [f64; 2],
) -> Result<SubrangeCrossFlow, PrimarySurfaceError> {
    let master_range = validated_param_range(c.master_param_range)?;
    let (m, me, se) = (&c.master_surface, c.master_edge, c.slave_edge);
    let flipped = subrange_edges_reversed(m, me, base, se, range, master_range);
    let scale = super::subrange_cross_scale((m, me), (base, se), range, master_range, flipped)
        * validated_tangent_scale(c.tangent_scale)?;
    Ok(SubrangeCrossFlow {
        sign: cross_flow_sign(me, se),
        scale,
        flipped,
        master_range,
    })
}

fn accum_stations(
    c: &SquareBoundaryConstraint,
    range: [f64; 2],
    flow: SubrangeCrossFlow,
    s_vals: &[f64],
    d_mat: &[Vec<f64>],
    acc: &mut SubrangeAccum,
) -> Result<(), PrimarySurfaceError> {
    let rank = continuity_rank(c.continuity);
    for (k, &s_k) in s_vals.iter().enumerate() {
        if s_k < range[0] - CURVE_PARAM_KNOT_TOL || s_k > range[1] + CURVE_PARAM_KNOT_TOL {
            continue;
        }
        let s_m = map_station_param(s_k, range, flow.master_range, flow.flipped);
        let q = solve_station_targets(c, s_m, rank, (flow.sign, flow.scale), d_mat)?;
        acc.ranks[k] = Some(acc.ranks[k].map_or(rank, |prev| prev.max(rank)));
        record_station(acc, k, &q);
    }
    Ok(())
}

fn map_station_param(s_k: f64, [t0, t1]: [f64; 2], [u0, u1]: [f64; 2], flipped: bool) -> f64 {
    let u = ((s_k - t0) / (t1 - t0)).clamp(0.0, 1.0);
    let fm = if flipped { 1.0 - u } else { u };
    u0 + fm * (u1 - u0)
}

fn record_station(acc: &mut SubrangeAccum, k: usize, q: &[[f64; 3]]) {
    for (r, &pt) in q.iter().enumerate() {
        acc.sums[r][k] = vec3::add(acc.sums[r][k], pt);
        acc.counts[r][k] += 1;
    }
}

fn validated_param_range(raw: Option<[f64; 2]>) -> Result<[f64; 2], PrimarySurfaceError> {
    let [t0, t1] = raw.unwrap_or([0.0, 1.0]);
    if !t0.is_finite() || !t1.is_finite() || t1 <= t0 + SINGULARITY_TOL {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "invalid constraint param_range [{t0}, {t1}]"
        )));
    }
    Ok([t0.clamp(0.0, 1.0), t1.clamp(0.0, 1.0)])
}

fn solve_station_targets(
    c: &SquareBoundaryConstraint,
    s_m: f64,
    rank: usize,
    (sigma, lambda): (f64, f64),
    d_mat: &[Vec<f64>],
) -> Result<Vec<[f64; 3]>, PrimarySurfaceError> {
    let iso = extract_cross_isoparm(&c.master_surface, c.master_edge, s_m)
        .map_err(PrimarySurfaceError::InvalidInput)?;
    let dm = iso.derivatives(edge_end_param(&iso, c.master_edge), rank);
    let f = scaled_cross_derivs(&dm, rank, sigma, lambda);
    Ok(forward_sub_targets(&f, d_mat))
}

fn forward_sub_targets(f: &[[f64; 3]], d_mat: &[Vec<f64>]) -> Vec<[f64; 3]> {
    let mut q = vec![[0.0; 3]; f.len()];
    for r in 0..f.len() {
        let mut rhs = f[r];
        for j in 0..r {
            rhs = vec3::sub(rhs, vec3::scale(q[j], d_mat[r][j]));
        }
        q[r] = vec3::scale(rhs, 1.0 / d_mat[r][r]);
    }
    q
}

fn scaled_cross_derivs(dm: &[[f64; 3]], rank: usize, sigma: f64, lambda: f64) -> Vec<[f64; 3]> {
    let mut f = vec![[0.0; 3]; rank + 1];
    f[0] = dm[0];
    if rank >= 1 {
        f[1] = vec3::scale(dm[1], sigma * lambda);
    }
    if rank >= 2 {
        f[2] = vec3::scale(dm[2], lambda * lambda);
    }
    if rank >= 3 {
        f[3] = vec3::scale(dm[3], sigma * lambda * lambda * lambda);
    }
    f
}

fn solve_subrange_grid(
    base: &NurbsSurfacePatch,
    side: SurfaceBoundaryEdge,
    mat: &[Vec<f64>],
    acc: &SubrangeAccum,
) -> Result<Vec<Vec<[f64; 3]>>, PrimarySurfaceError> {
    let mut grid = base.cv_grid.clone();
    for depth in 0..acc.sums.len() {
        let base_row = read_boundary_row(&base.cv_grid, side, depth);
        let rhs = build_row_rhs(mat, &base_row, &acc.sums[depth], &acc.counts[depth]);
        let solved = solve_linear_system::<3>(mat.to_vec(), rhs)?;
        write_boundary_row(&mut grid, side, depth, &solved);
    }
    Ok(grid)
}

fn build_row_rhs(
    mat: &[Vec<f64>],
    base_row: &[[f64; 3]],
    sums: &[[f64; 3]],
    counts: &[usize],
) -> Vec<[f64; 3]> {
    (0..base_row.len())
        .map(|k| {
            if counts[k] > 0 {
                vec3::scale(sums[k], 1.0 / counts[k] as f64)
            } else {
                eval_collocation_point(&mat[k], base_row)
            }
        })
        .collect()
}

fn eval_collocation_point(weights: &[f64], cvs: &[[f64; 3]]) -> [f64; 3] {
    weights
        .iter()
        .zip(cvs)
        .fold([0.0; 3], |acc, (&w, &p)| vec3::add(acc, vec3::scale(p, w)))
}

fn boundary_deriv_matrix(
    patch: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    rank: usize,
) -> Result<Vec<Vec<f64>>, PrimarySurfaceError> {
    let (deg, poles, knots) = cross_layout(patch, edge);
    let is_min = matches!(edge, SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::VMin);
    let t_bdy = if is_min { knots[deg] } else { knots[poles] };
    let mut mat = vec![vec![0.0_f64; rank + 1]; rank + 1];
    for j in 0..=rank {
        let idx = if is_min { j } else { poles - 1 - j };
        fill_basis_deriv_col(&mut mat, j, idx, (deg, poles, knots), t_bdy)?;
    }
    validate_deriv_diag(&mat)?;
    Ok(mat)
}

fn fill_basis_deriv_col(
    mat: &mut [Vec<f64>],
    col: usize,
    pole_idx: usize,
    (deg, poles, knots): (usize, usize, &[f64]),
    t_bdy: f64,
) -> Result<(), PrimarySurfaceError> {
    let mut cvs = vec![[0.0; 3]; poles];
    cvs[pole_idx] = [1.0, 0.0, 0.0];
    let basis = NurbsCurve3D::from_explicit(deg, cvs, None, knots.to_vec())
        .map_err(PrimarySurfaceError::InvalidInput)?;
    let ders = basis.derivatives(t_bdy, mat.len() - 1);
    for (r, d) in ders.iter().enumerate().skip(col) {
        mat[r][col] = d[0];
    }
    Ok(())
}

fn validate_deriv_diag(mat: &[Vec<f64>]) -> Result<(), PrimarySurfaceError> {
    for (r, row) in mat.iter().enumerate() {
        if row[r].abs() <= SINGULARITY_TOL {
            return Err(PrimarySurfaceError::InvalidInput(format!(
                "degenerate boundary derivative of order {r}"
            )));
        }
    }
    Ok(())
}

fn cross_layout(patch: &NurbsSurfacePatch, edge: SurfaceBoundaryEdge) -> (usize, usize, &[f64]) {
    match edge {
        SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::UMax => {
            (patch.u_degree, patch.poles_u(), &patch.u_knots)
        }
        SurfaceBoundaryEdge::VMin | SurfaceBoundaryEdge::VMax => {
            (patch.v_degree, patch.poles_v(), &patch.v_knots)
        }
    }
}

fn cross_flow_sign(m_edge: SurfaceBoundaryEdge, s_edge: SurfaceBoundaryEdge) -> f64 {
    let fm = if matches!(
        m_edge,
        SurfaceBoundaryEdge::UMax | SurfaceBoundaryEdge::VMax
    ) {
        1.0
    } else {
        -1.0
    };
    let fs = if matches!(
        s_edge,
        SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::VMin
    ) {
        1.0
    } else {
        -1.0
    };
    fm * fs
}

fn read_boundary_row(
    grid: &[Vec<[f64; 3]>],
    edge: SurfaceBoundaryEdge,
    depth: usize,
) -> Vec<[f64; 3]> {
    let (nu, nv) = (grid.len(), grid[0].len());
    match edge {
        SurfaceBoundaryEdge::UMin => grid[depth].clone(),
        SurfaceBoundaryEdge::UMax => grid[nu - 1 - depth].clone(),
        SurfaceBoundaryEdge::VMin => (0..nu).map(|iu| grid[iu][depth]).collect(),
        SurfaceBoundaryEdge::VMax => (0..nu).map(|iu| grid[iu][nv - 1 - depth]).collect(),
    }
}

fn write_boundary_row(
    grid: &mut [Vec<[f64; 3]>],
    edge: SurfaceBoundaryEdge,
    depth: usize,
    row: &[[f64; 3]],
) {
    let (nu, nv) = (grid.len(), grid[0].len());
    match edge {
        SurfaceBoundaryEdge::UMin => grid[depth].copy_from_slice(row),
        SurfaceBoundaryEdge::UMax => grid[nu - 1 - depth].copy_from_slice(row),
        SurfaceBoundaryEdge::VMin => write_v_row(grid, depth, row),
        SurfaceBoundaryEdge::VMax => write_v_row(grid, nv - 1 - depth, row),
    }
}

fn write_v_row(grid: &mut [Vec<[f64; 3]>], iv: usize, row: &[[f64; 3]]) {
    for (iu, &p) in row.iter().enumerate() {
        grid[iu][iv] = p;
    }
}
