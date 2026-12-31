// SPDX-License-Identifier: GPL-2.0-only
//! Boundary row read/write, derivative matrix, and edge-layout helpers for surface alignment.

use super::surface_align::extract_cross_isoparm;
use crate::surfacing::blend_curve::CurveEnd;
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::curves_math::basis_funs_ders;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::surfacing::tool_contract::ContinuityOrder;
use crate::vec3;

pub(super) const DERIV_EPS: f64 = 1e-12;

pub(super) fn continuity_rank(order: ContinuityOrder) -> Option<usize> {
    match order {
        ContinuityOrder::FreeBoundary => None,
        ContinuityOrder::G0Position => Some(0),
        ContinuityOrder::G1Tangent | ContinuityOrder::ImpliedTangent => Some(1),
        ContinuityOrder::G2Curvature | ContinuityOrder::ImpliedCurvature => Some(2),
        ContinuityOrder::G3CurvatureRate => Some(3),
    }
}

pub(super) fn edge_curve_end(edge: SurfaceBoundaryEdge) -> CurveEnd {
    match edge {
        SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::VMin => CurveEnd::Start,
        SurfaceBoundaryEdge::UMax | SurfaceBoundaryEdge::VMax => CurveEnd::End,
    }
}

pub(super) fn end_param(curve: &NurbsCurve3D, end: CurveEnd) -> f64 {
    let (t0, t1) = curve.domain();
    match end {
        CurveEnd::Start => t0,
        CurveEnd::End => t1,
    }
}

pub(super) fn edge_layout(
    patch: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
) -> (usize, &[f64], usize, usize, &[f64], usize) {
    let u = (patch.u_degree, patch.u_knots.as_slice(), patch.poles_u());
    let v = (patch.v_degree, patch.v_knots.as_slice(), patch.poles_v());
    match edge {
        SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::UMax => (u.0, u.1, u.2, v.0, v.1, v.2),
        SurfaceBoundaryEdge::VMin | SurfaceBoundaryEdge::VMax => (v.0, v.1, v.2, u.0, u.1, u.2),
    }
}

pub(super) fn boundary_derivative_matrix(
    degree: usize,
    knots: &[f64],
    poles: usize,
    edge: SurfaceBoundaryEdge,
    rank: usize,
) -> Result<Vec<Vec<f64>>, String> {
    let is_min = matches!(edge, SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::VMin);
    let t_bdy = if is_min { knots[degree] } else { knots[poles] };
    let span = if is_min { degree } else { poles - 1 };
    let ders = basis_funs_ders(span, t_bdy, degree, rank, knots);
    build_derivative_matrix(&ders, degree, is_min, rank, t_bdy)
}

fn build_derivative_matrix(
    ders: &[Vec<f64>],
    degree: usize,
    is_min: bool,
    rank: usize,
    t_bdy: f64,
) -> Result<Vec<Vec<f64>>, String> {
    let mut mat = vec![vec![0.0; rank + 1]; rank + 1];
    for r in 0..=rank {
        for (j, cell) in mat[r].iter_mut().enumerate().take(r + 1) {
            *cell = ders[r][if is_min { j } else { degree - j }];
        }
        if mat[r][r].abs() <= DERIV_EPS {
            return Err(format!(
                "degenerate boundary basis derivative of order {r} at knot {t_bdy}"
            ));
        }
    }
    Ok(mat)
}

pub(super) fn estimate_cross_scale(
    master: &NurbsSurfacePatch,
    master_edge: SurfaceBoundaryEdge,
    slave: &NurbsSurfacePatch,
    slave_edge: SurfaceBoundaryEdge,
    (s_m0, s_m1): (f64, f64),
) -> Result<f64, String> {
    let (mut sum_m, mut sum_s) = (0.0, 0.0);
    for &s_norm in &[0.0, 0.25, 0.5, 0.75, 1.0] {
        let s_m = (s_m0 + s_norm * (s_m1 - s_m0)).clamp(0.0, 1.0);
        sum_m += cross_speed(master, master_edge, s_m)?;
        sum_s += cross_speed(slave, slave_edge, s_norm)?;
    }
    Ok(if sum_m > DERIV_EPS && sum_s > DERIV_EPS {
        (sum_s / sum_m).clamp(0.1, 10.0)
    } else {
        1.0
    })
}

fn cross_speed(
    patch: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    s: f64,
) -> Result<f64, String> {
    let iso = extract_cross_isoparm(patch, edge, s)?;
    Ok(vec3::norm(iso.d1(end_param(&iso, edge_curve_end(edge)))))
}

pub(super) fn read_boundary_row(
    cv_grid: &[Vec<[f64; 3]>],
    edge: SurfaceBoundaryEdge,
    depth: usize,
) -> Vec<[f64; 3]> {
    let nu = cv_grid.len();
    let nv = cv_grid[0].len();
    match edge {
        SurfaceBoundaryEdge::UMin => cv_grid[depth].clone(),
        SurfaceBoundaryEdge::UMax => cv_grid[nu - 1 - depth].clone(),
        SurfaceBoundaryEdge::VMin => (0..nu).map(|iu| cv_grid[iu][depth]).collect(),
        SurfaceBoundaryEdge::VMax => (0..nu).map(|iu| cv_grid[iu][nv - 1 - depth]).collect(),
    }
}

/// As `read_boundary_row`, for the weights.
pub(super) fn read_weight_row(
    weights: &[Vec<f64>],
    edge: SurfaceBoundaryEdge,
    depth: usize,
) -> Vec<f64> {
    let dims = (weights.len(), weights[0].len());
    let along_v = matches!(edge, SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::UMax);
    let count = if along_v { dims.1 } else { dims.0 };
    let places = (0..count).map(|index| edge_grid_index(edge, dims, depth, index));
    places.map(|(iu, iv)| weights[iu][iv]).collect()
}

pub(super) fn write_boundary_row(
    cv_grid: &mut [Vec<[f64; 3]>],
    mut weights: Option<&mut Vec<Vec<f64>>>,
    edge: SurfaceBoundaryEdge,
    depth: usize,
    row_cvs: &[[f64; 3]],
) {
    let dims = (cv_grid.len(), cv_grid[0].len());
    for (idx, &p) in row_cvs.iter().enumerate() {
        let (iu, iv) = edge_grid_index(edge, dims, depth, idx);
        cv_grid[iu][iv] = p;
        if let Some(ref mut wg) = weights {
            wg[iu][iv] = 1.0;
        }
    }
}

fn edge_grid_index(
    edge: SurfaceBoundaryEdge,
    (nu, nv): (usize, usize),
    depth: usize,
    idx: usize,
) -> (usize, usize) {
    match edge {
        SurfaceBoundaryEdge::UMin => (depth, idx),
        SurfaceBoundaryEdge::UMax => (nu - 1 - depth, idx),
        SurfaceBoundaryEdge::VMin => (idx, depth),
        SurfaceBoundaryEdge::VMax => (idx, nv - 1 - depth),
    }
}
