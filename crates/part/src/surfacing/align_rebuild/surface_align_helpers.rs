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
    match edge {
        SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::UMax => (
            patch.u_degree,
            &patch.u_knots,
            patch.poles_u(),
            patch.v_degree,
            &patch.v_knots,
            patch.poles_v(),
        ),
        SurfaceBoundaryEdge::VMin | SurfaceBoundaryEdge::VMax => (
            patch.v_degree,
            &patch.v_knots,
            patch.poles_v(),
            patch.u_degree,
            &patch.u_knots,
            patch.poles_u(),
        ),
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
    let mut mat = vec![vec![0.0; rank + 1]; rank + 1];
    for r in 0..=rank {
        for (j, cell) in mat[r].iter_mut().enumerate().take(r + 1) {
            let local_idx = if is_min { j } else { degree - j };
            *cell = ders[r][local_idx];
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
    master_range: (f64, f64),
) -> Result<f64, String> {
    let end_m = edge_curve_end(master_edge);
    let end_s = edge_curve_end(slave_edge);
    let (s_m0, s_m1) = master_range;
    let mut sum_m = 0.0;
    let mut sum_s = 0.0;
    for &s_norm in &[0.0, 0.25, 0.5, 0.75, 1.0] {
        let s_m = (s_m0 + s_norm * (s_m1 - s_m0)).clamp(0.0, 1.0);
        let iso_m = extract_cross_isoparm(master, master_edge, s_m)?;
        let iso_s = extract_cross_isoparm(slave, slave_edge, s_norm)?;
        sum_m += vec3::norm(iso_m.d1(end_param(&iso_m, end_m)));
        sum_s += vec3::norm(iso_s.d1(end_param(&iso_s, end_s)));
    }
    if sum_m > DERIV_EPS && sum_s > DERIV_EPS {
        Ok((sum_s / sum_m).clamp(0.1, 10.0))
    } else {
        Ok(1.0)
    }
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

pub(super) fn write_boundary_row(
    cv_grid: &mut [Vec<[f64; 3]>],
    mut weights: Option<&mut Vec<Vec<f64>>>,
    edge: SurfaceBoundaryEdge,
    depth: usize,
    row_cvs: &[[f64; 3]],
) {
    let nu = cv_grid.len();
    let nv = cv_grid[0].len();
    match edge {
        SurfaceBoundaryEdge::UMin => {
            for (iv, &p) in row_cvs.iter().enumerate() {
                cv_grid[depth][iv] = p;
                if let Some(ref mut wg) = weights {
                    wg[depth][iv] = 1.0;
                }
            }
        }
        SurfaceBoundaryEdge::UMax => {
            let iu = nu - 1 - depth;
            for (iv, &p) in row_cvs.iter().enumerate() {
                cv_grid[iu][iv] = p;
                if let Some(ref mut wg) = weights {
                    wg[iu][iv] = 1.0;
                }
            }
        }
        SurfaceBoundaryEdge::VMin => {
            for (iu, &p) in row_cvs.iter().enumerate() {
                cv_grid[iu][depth] = p;
                if let Some(ref mut wg) = weights {
                    wg[iu][depth] = 1.0;
                }
            }
        }
        SurfaceBoundaryEdge::VMax => {
            let iv = nv - 1 - depth;
            for (iu, &p) in row_cvs.iter().enumerate() {
                cv_grid[iu][iv] = p;
                if let Some(ref mut wg) = weights {
                    wg[iu][iv] = 1.0;
                }
            }
        }
    }
}

/// Compute discrete second-difference bending energy of the surface CV net.
/// Lower values indicate a fairer, less oscillatory control hull.
pub fn surface_bending_energy(patch: &NurbsSurfacePatch) -> f64 {
    let nu = patch.poles_u();
    let nv = patch.poles_v();
    let mut energy = 0.0;
    for iu in 1..nu.saturating_sub(1) {
        for iv in 0..nv {
            let d2 = vec3::sub(
                vec3::add(patch.cv_grid[iu - 1][iv], patch.cv_grid[iu + 1][iv]),
                vec3::scale(patch.cv_grid[iu][iv], 2.0),
            );
            energy += vec3::norm_sq(d2);
        }
    }
    for iu in 0..nu {
        for iv in 1..nv.saturating_sub(1) {
            let d2 = vec3::sub(
                vec3::add(patch.cv_grid[iu][iv - 1], patch.cv_grid[iu][iv + 1]),
                vec3::scale(patch.cv_grid[iu][iv], 2.0),
            );
            energy += vec3::norm_sq(d2);
        }
    }
    energy
}
