// SPDX-License-Identifier: GPL-2.0-only
//! Surface-to-surface boundary continuity measurement (`G0..G3`) and exact CV-row
//! alignment (`align_surface_edge`) for Class-A NURBS patches (Milestone M49 P2, #4254).

use super::curve_edit::{collocation_matrix, greville_abscissae};
use crate::surfacing::blend_curve::{CurveEnd, measure_curve_junction_continuity};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::curves_math::{basis_funs_ders, find_span, solve_linear_system_3d};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::surfacing::tool_contract::{ClassAContinuityTolerances, ContinuityOrder};
use crate::vec3;
use serde::{Deserialize, Serialize};

const DERIV_EPS: f64 = 1e-12;

/// Aggregated worst-case continuity metrics measured along a shared surface edge.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurfaceEdgeContinuityReport {
    /// Number of parameter samples evaluated along the shared edge.
    pub samples: usize,
    /// Maximum Euclidean position gap across the edge in millimetres (`cm * 10`).
    pub max_position_gap_mm: f64,
    /// Maximum cross-boundary tangent angle deviation in degrees (`0.0..=180.0`).
    pub max_tangent_angle_deg: f64,
    /// Maximum relative curvature-vector error (`||k_m - k_s|| / max(||k_m||, ||k_s||)`).
    pub max_curvature_rel_err: f64,
    /// Maximum relative curvature-rate error for G3 verification.
    pub max_curvature_rate_rel_err: f64,
}

impl SurfaceEdgeContinuityReport {
    /// Return whether every sampled point along the edge satisfies `order` within `tolerances`.
    /// Example: `report.meets(ContinuityOrder::G2Curvature, ClassAContinuityTolerances::default())`.
    pub fn meets(&self, order: ContinuityOrder, tolerances: ClassAContinuityTolerances) -> bool {
        let Some(rank) = continuity_rank(order) else {
            return true;
        };
        if !tolerances.passes_g0(self.max_position_gap_mm) {
            return false;
        }
        if rank >= 1 && !tolerances.passes_g1(self.max_tangent_angle_deg) {
            return false;
        }
        if rank >= 2
            && (!self.max_curvature_rel_err.is_finite()
                || self.max_curvature_rel_err > tolerances.curvature_ratio)
        {
            return false;
        }
        if rank >= 3
            && (!self.max_curvature_rate_rel_err.is_finite()
                || self.max_curvature_rate_rel_err > tolerances.curvature_rate_ratio)
        {
            return false;
        }
        true
    }
}

/// Measure worst-case G0/G1/G2/G3 continuity between `(master, master_edge)` and
/// `(slave, slave_edge)` across `samples` evenly spaced parameter stations along the edge.
/// Example: `let report = measure_surface_edge_continuity(&m, SurfaceBoundaryEdge::UMax, &s, SurfaceBoundaryEdge::UMin, 17)?;`.
pub fn measure_surface_edge_continuity(
    master: &NurbsSurfacePatch,
    master_edge: SurfaceBoundaryEdge,
    slave: &NurbsSurfacePatch,
    slave_edge: SurfaceBoundaryEdge,
    samples: usize,
) -> Result<SurfaceEdgeContinuityReport, String> {
    let n = samples.max(2);
    let end_m = edge_curve_end(master_edge);
    let end_s = edge_curve_end(slave_edge);

    let mut max_position_gap_mm = 0.0_f64;
    let mut max_tangent_angle_deg = 0.0_f64;
    let mut max_curvature_rel_err = 0.0_f64;
    let mut max_curvature_rate_rel_err = 0.0_f64;

    for i in 0..n {
        let s_norm = i as f64 / (n - 1) as f64;
        let iso_m = extract_cross_isoparm(master, master_edge, s_norm)?;
        let iso_s = extract_cross_isoparm(slave, slave_edge, s_norm)?;
        let junction = measure_curve_junction_continuity(&iso_m, end_m, &iso_s, end_s);
        max_position_gap_mm = max_position_gap_mm.max(junction.position_gap_mm);
        max_tangent_angle_deg = max_tangent_angle_deg.max(junction.tangent_angle_deg);
        max_curvature_rel_err = max_curvature_rel_err.max(junction.curvature_relative_dev);
        max_curvature_rate_rel_err =
            max_curvature_rate_rel_err.max(junction.curvature_rate_relative_dev);
    }

    Ok(SurfaceEdgeContinuityReport {
        samples: n,
        max_position_gap_mm,
        max_tangent_angle_deg,
        max_curvature_rel_err,
        max_curvature_rate_rel_err,
    })
}

/// Align `slave` along `slave_edge` to match `master` along `master_edge` at continuity `order`.
/// Adjusts slave boundary CV rows: row `0` for G0, rows `0..=1` for G1, rows `0..=2` for G2,
/// and rows `0..=3` for G3, solving exact cross-boundary derivatives at the Greville abscissae.
/// Example: `let aligned = align_surface_edge(&m, SurfaceBoundaryEdge::UMax, &s, SurfaceBoundaryEdge::UMin, ContinuityOrder::G2Curvature)?;`.
pub fn align_surface_edge(
    master: &NurbsSurfacePatch,
    master_edge: SurfaceBoundaryEdge,
    slave: &NurbsSurfacePatch,
    slave_edge: SurfaceBoundaryEdge,
    order: ContinuityOrder,
) -> Result<NurbsSurfacePatch, String> {
    let Some(rank) = continuity_rank(order) else {
        return Ok(slave.clone());
    };

    let (cross_deg, cross_knots, cross_poles, along_deg, along_knots, along_poles) =
        edge_layout(slave, slave_edge);
    if cross_poles < rank + 1 {
        return Err(format!(
            "aligning {order:?} requires at least {} cross-boundary CVs on slave, got {cross_poles}",
            rank + 1
        ));
    }
    if cross_deg < rank {
        return Err(format!(
            "aligning {order:?} requires cross-boundary degree >= {rank} on slave, got {cross_deg}"
        ));
    }

    let d_mat = boundary_derivative_matrix(cross_deg, cross_knots, cross_poles, slave_edge, rank)?;
    let end_m = edge_curve_end(master_edge);
    let end_s = edge_curve_end(slave_edge);
    let flow_m = if end_m == CurveEnd::End { 1.0 } else { -1.0 };
    let flow_s = if end_s == CurveEnd::Start { 1.0 } else { -1.0 };
    let sigma = flow_m * flow_s;
    let lambda = estimate_cross_scale(master, master_edge, slave, slave_edge)?;

    let along_params = greville_abscissae(along_poles, along_deg, along_knots);
    let along_min = along_knots[along_deg];
    let along_max = along_knots[along_poles];
    let along_span = (along_max - along_min).max(DERIV_EPS);

    let mut target_rows = vec![vec![[0.0; 3]; along_poles]; rank + 1];
    for (k, &s_val) in along_params.iter().enumerate() {
        let s_norm = ((s_val - along_min) / along_span).clamp(0.0, 1.0);
        let iso_m = extract_cross_isoparm(master, master_edge, s_norm)?;
        let t_m = end_param(&iso_m, end_m);
        let dm = iso_m.derivatives(t_m, rank);

        let mut f_target = vec![[0.0; 3]; rank + 1];
        f_target[0] = dm[0];
        if rank >= 1 {
            f_target[1] = vec3::scale(dm[1], sigma * lambda);
        }
        if rank >= 2 {
            f_target[2] = vec3::scale(dm[2], lambda * lambda);
        }
        if rank >= 3 {
            f_target[3] = vec3::scale(dm[3], sigma * lambda * lambda * lambda);
        }

        // Forward-substitute lower-triangular boundary basis derivative matrix for CV depths 0..=rank.
        let mut q = vec![[0.0; 3]; rank + 1];
        for r in 0..=rank {
            let mut rhs = f_target[r];
            for j in 0..r {
                rhs = vec3::sub(rhs, vec3::scale(q[j], d_mat[r][j]));
            }
            q[r] = vec3::scale(rhs, 1.0 / d_mat[r][r]);
            target_rows[r][k] = q[r];
        }
    }

    let mut cv_grid = slave.cv_grid.clone();
    let mut weights = slave.weights.clone();
    let mat = collocation_matrix(&along_params, along_deg, along_knots);

    for (depth, rhs) in target_rows.into_iter().enumerate() {
        let solved = solve_linear_system_3d(mat.clone(), rhs)?;
        write_boundary_row(&mut cv_grid, weights.as_mut(), slave_edge, depth, &solved);
    }

    NurbsSurfacePatch::new(
        slave.u_degree,
        slave.v_degree,
        slave.u_knots.clone(),
        slave.v_knots.clone(),
        cv_grid,
        weights,
    )
    .map_err(|e| e.to_string())
}

/// Extract the exact cross-boundary isoparm `NurbsCurve3D` at normalized along-edge parameter
/// `s_norm` in `[0.0, 1.0]`.
pub(crate) fn extract_cross_isoparm(
    patch: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    s_norm: f64,
) -> Result<NurbsCurve3D, String> {
    let s_clamped = s_norm.clamp(0.0, 1.0);
    let is_rational = patch.weights.is_some();
    match edge {
        SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::UMax => {
            let (v_min, v_max) = patch.v_domain();
            let v = v_min + s_clamped * (v_max - v_min);
            let vspan = find_span(patch.poles_v() - 1, patch.v_degree, v, &patch.v_knots);
            let bv = &basis_funs_ders(vspan, v, patch.v_degree, 0, &patch.v_knots)[0];
            let nu = patch.poles_u();
            let mut cvs = Vec::with_capacity(nu);
            let mut ws = is_rational.then(|| Vec::with_capacity(nu));
            for iu in 0..nu {
                let mut num = [0.0; 3];
                let mut den = 0.0;
                for (b, &nb) in bv.iter().enumerate() {
                    let iv = vspan - patch.v_degree + b;
                    let w = patch.weights.as_ref().map_or(1.0, |wg| wg[iu][iv]);
                    let coeff = nb * w;
                    let p = patch.cv_grid[iu][iv];
                    num[0] += coeff * p[0];
                    num[1] += coeff * p[1];
                    num[2] += coeff * p[2];
                    den += coeff;
                }
                if den.abs() <= DERIV_EPS {
                    return Err("degenerate rational weight along U isoparm".into());
                }
                cvs.push([num[0] / den, num[1] / den, num[2] / den]);
                if let Some(ref mut w_vec) = ws {
                    w_vec.push(den);
                }
            }
            NurbsCurve3D::from_explicit(patch.u_degree, cvs, ws, patch.u_knots.clone())
        }
        SurfaceBoundaryEdge::VMin | SurfaceBoundaryEdge::VMax => {
            let (u_min, u_max) = patch.u_domain();
            let u = u_min + s_clamped * (u_max - u_min);
            let uspan = find_span(patch.poles_u() - 1, patch.u_degree, u, &patch.u_knots);
            let bu = &basis_funs_ders(uspan, u, patch.u_degree, 0, &patch.u_knots)[0];
            let nv = patch.poles_v();
            let mut cvs = Vec::with_capacity(nv);
            let mut ws = is_rational.then(|| Vec::with_capacity(nv));
            for iv in 0..nv {
                let mut num = [0.0; 3];
                let mut den = 0.0;
                for (a, &na) in bu.iter().enumerate() {
                    let iu = uspan - patch.u_degree + a;
                    let w = patch.weights.as_ref().map_or(1.0, |wg| wg[iu][iv]);
                    let coeff = na * w;
                    let p = patch.cv_grid[iu][iv];
                    num[0] += coeff * p[0];
                    num[1] += coeff * p[1];
                    num[2] += coeff * p[2];
                    den += coeff;
                }
                if den.abs() <= DERIV_EPS {
                    return Err("degenerate rational weight along V isoparm".into());
                }
                cvs.push([num[0] / den, num[1] / den, num[2] / den]);
                if let Some(ref mut w_vec) = ws {
                    w_vec.push(den);
                }
            }
            NurbsCurve3D::from_explicit(patch.v_degree, cvs, ws, patch.v_knots.clone())
        }
    }
}

fn continuity_rank(order: ContinuityOrder) -> Option<usize> {
    match order {
        ContinuityOrder::FreeBoundary => None,
        ContinuityOrder::G0Position => Some(0),
        ContinuityOrder::G1Tangent | ContinuityOrder::ImpliedTangent => Some(1),
        ContinuityOrder::G2Curvature | ContinuityOrder::ImpliedCurvature => Some(2),
        ContinuityOrder::G3CurvatureRate => Some(3),
    }
}

fn edge_curve_end(edge: SurfaceBoundaryEdge) -> CurveEnd {
    match edge {
        SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::VMin => CurveEnd::Start,
        SurfaceBoundaryEdge::UMax | SurfaceBoundaryEdge::VMax => CurveEnd::End,
    }
}

fn end_param(curve: &NurbsCurve3D, end: CurveEnd) -> f64 {
    let (t0, t1) = curve.domain();
    match end {
        CurveEnd::Start => t0,
        CurveEnd::End => t1,
    }
}

fn edge_layout(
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

fn boundary_derivative_matrix(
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

fn estimate_cross_scale(
    master: &NurbsSurfacePatch,
    master_edge: SurfaceBoundaryEdge,
    slave: &NurbsSurfacePatch,
    slave_edge: SurfaceBoundaryEdge,
) -> Result<f64, String> {
    let end_m = edge_curve_end(master_edge);
    let end_s = edge_curve_end(slave_edge);
    let mut sum_m = 0.0;
    let mut sum_s = 0.0;
    for &s_norm in &[0.0, 0.25, 0.5, 0.75, 1.0] {
        let iso_m = extract_cross_isoparm(master, master_edge, s_norm)?;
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

fn write_boundary_row(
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
