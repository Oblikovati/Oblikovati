// SPDX-License-Identifier: GPL-2.0-only
//! Surface-to-surface boundary continuity measurement (`G0..G3`) and exact CV-row
//! alignment (`align_surface_edge`) for Class-A NURBS patches (Milestone M49 P2, #4254).

use super::curve_edit::{collocation_matrix, greville_abscissae};
use super::surface_align_helpers::{
    DERIV_EPS, boundary_derivative_matrix, continuity_rank, edge_curve_end, edge_layout, end_param,
    estimate_cross_scale, read_boundary_row, write_boundary_row,
};
use super::surface_align_refine::{
    closest_param_on_curve_norm, estimate_edge_param_range, extract_boundary_curve,
    max_patch_displacement, refine_slave_to_match_master_edge,
};
use crate::surfacing::blend_curve::{CurveEnd, measure_curve_junction_continuity};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::curves_math::{basis_funs_ders, find_span, solve_linear_system_3d};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::surfacing::tool_contract::{ClassAContinuityTolerances, ContinuityOrder};
use crate::vec3;
use serde::{Deserialize, Serialize};

fn default_align_scale() -> f64 {
    1.0
}

/// Strategy controlling how `align_surface_edge_with_options` modifies slave CVs (Section 5o).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AlignModifyMode {
    /// Project boundary displacement smoothly into interior CV rows with falloff.
    #[default]
    Project,
    /// Modify only the boundary CV rows required for the requested continuity order.
    Edge,
}

/// Alias-parity alignment options for `align_surface_edge_with_options` (Section 5o).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlignSurfaceOptions {
    #[serde(default)]
    pub modify: AlignModifyMode,
    #[serde(default = "default_align_scale")]
    pub tangent_scale: f64,
    #[serde(default = "default_align_scale")]
    pub curvature_scale: f64,
}

impl Default for AlignSurfaceOptions {
    fn default() -> Self {
        Self {
            modify: AlignModifyMode::Edge,
            tangent_scale: 1.0,
            curvature_scale: 1.0,
        }
    }
}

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
    let master_bdy = extract_boundary_curve(master, master_edge)?;
    let slave_bdy = extract_boundary_curve(slave, slave_edge)?;
    let (ts0, ts1) = slave_bdy.domain();

    let mut max_position_gap_mm = 0.0_f64;
    let mut max_tangent_angle_deg = 0.0_f64;
    let mut max_curvature_rel_err = 0.0_f64;
    let mut max_curvature_rate_rel_err = 0.0_f64;

    for i in 0..n {
        let s_s = i as f64 / (n - 1) as f64;
        let p_s = slave_bdy.eval(ts0 + s_s * (ts1 - ts0));
        let s_m = closest_param_on_curve_norm(&master_bdy, p_s);
        let iso_m = extract_cross_isoparm(master, master_edge, s_m)?;
        let iso_s = extract_cross_isoparm(slave, slave_edge, s_s)?;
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

/// Before/after continuity and CV displacement summary for `alignSurface` (Gap 20, #4254).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlignSurfaceReport {
    /// Maximum Euclidean position gap along the shared edge before alignment (patch units).
    pub gap_before: f64,
    /// Maximum Euclidean position gap along the shared edge after alignment (patch units).
    pub gap_after: f64,
    /// Maximum cross-boundary tangent angle deviation before alignment (degrees).
    pub angle_before_deg: f64,
    /// Maximum cross-boundary tangent angle deviation after alignment (degrees).
    pub angle_after_deg: f64,
    /// Maximum Euclidean displacement applied to any slave control vertex (patch units).
    pub max_cv_delta: f64,
}

/// Compute before/after edge continuity and max CV displacement for an alignment operation.
pub fn compute_align_surface_report(
    master: &NurbsSurfacePatch,
    master_edge: SurfaceBoundaryEdge,
    slave_before: &NurbsSurfacePatch,
    slave_after: &NurbsSurfacePatch,
    slave_edge: SurfaceBoundaryEdge,
    samples: usize,
) -> Result<AlignSurfaceReport, String> {
    let before =
        measure_surface_edge_continuity(master, master_edge, slave_before, slave_edge, samples)?;
    let after =
        measure_surface_edge_continuity(master, master_edge, slave_after, slave_edge, samples)?;
    let max_cv_delta = max_patch_displacement(slave_before, slave_after);
    Ok(AlignSurfaceReport {
        gap_before: before.max_position_gap_mm * 0.1,
        gap_after: after.max_position_gap_mm * 0.1,
        angle_before_deg: before.max_tangent_angle_deg,
        angle_after_deg: after.max_tangent_angle_deg,
        max_cv_delta,
    })
}

/// Align `slave` along `slave_edge` to match `master` along `master_edge` and return both the
/// aligned patch and its before/after [`AlignSurfaceReport`].
pub fn align_surface_edge_with_report(
    master: &NurbsSurfacePatch,
    master_edge: SurfaceBoundaryEdge,
    slave: &NurbsSurfacePatch,
    slave_edge: SurfaceBoundaryEdge,
    order: ContinuityOrder,
    options: AlignSurfaceOptions,
) -> Result<(NurbsSurfacePatch, AlignSurfaceReport), String> {
    let aligned =
        align_surface_edge_with_options(master, master_edge, slave, slave_edge, order, options)?;
    let report =
        compute_align_surface_report(master, master_edge, slave, &aligned, slave_edge, 17)?;
    Ok((aligned, report))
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
    align_surface_edge_with_options(
        master,
        master_edge,
        slave,
        slave_edge,
        order,
        AlignSurfaceOptions::default(),
    )
}

/// Align `slave` along `slave_edge` to match `master` along `master_edge` at continuity `order`,
/// applying Alias `modify` (`Project` vs `Edge`), `tangent_scale`, and `curvature_scale` options.
pub fn align_surface_edge_with_options(
    master: &NurbsSurfacePatch,
    master_edge: SurfaceBoundaryEdge,
    slave: &NurbsSurfacePatch,
    slave_edge: SurfaceBoundaryEdge,
    order: ContinuityOrder,
    options: AlignSurfaceOptions,
) -> Result<NurbsSurfacePatch, String> {
    if !options.tangent_scale.is_finite() || options.tangent_scale <= 0.0 {
        return Err(format!(
            "align tangent_scale ({}) must be finite and > 0",
            options.tangent_scale
        ));
    }
    if !options.curvature_scale.is_finite() || options.curvature_scale <= 0.0 {
        return Err(format!(
            "align curvature_scale ({}) must be finite and > 0",
            options.curvature_scale
        ));
    }
    let Some(rank) = continuity_rank(order) else {
        return Ok(slave.clone());
    };

    let master_bdy = extract_boundary_curve(master, master_edge)?;
    let slave_bdy = extract_boundary_curve(slave, slave_edge)?;
    let master_range = estimate_edge_param_range(&master_bdy, &slave_bdy);
    let work_slave = refine_slave_to_match_master_edge(
        master,
        master_edge,
        slave,
        slave_edge,
        rank,
        master_range,
    )?;

    let (cross_deg, cross_knots, cross_poles, along_deg, along_knots, along_poles) =
        edge_layout(&work_slave, slave_edge);

    let d_mat = boundary_derivative_matrix(cross_deg, cross_knots, cross_poles, slave_edge, rank)?;
    let end_m = edge_curve_end(master_edge);
    let end_s = edge_curve_end(slave_edge);
    let flow_m = if end_m == CurveEnd::End { 1.0 } else { -1.0 };
    let flow_s = if end_s == CurveEnd::Start { 1.0 } else { -1.0 };
    let sigma = flow_m * flow_s;
    let lambda = estimate_cross_scale(master, master_edge, &work_slave, slave_edge, master_range)?;
    let lambda_t = lambda * options.tangent_scale;

    let along_params = greville_abscissae(along_poles, along_deg, along_knots);
    let along_min = along_knots[along_deg];
    let along_max = along_knots[along_poles];
    let along_span = (along_max - along_min).max(DERIV_EPS);
    let (s_m0, s_m1) = master_range;

    let mut target_rows = vec![vec![[0.0; 3]; along_poles]; rank + 1];
    for (k, &s_val) in along_params.iter().enumerate() {
        let s_norm = ((s_val - along_min) / along_span).clamp(0.0, 1.0);
        let s_m = (s_m0 + s_norm * (s_m1 - s_m0)).clamp(0.0, 1.0);
        let iso_m = extract_cross_isoparm(master, master_edge, s_m)?;
        let t_m = end_param(&iso_m, end_m);
        let dm = iso_m.derivatives(t_m, rank);

        let mut f_target = vec![[0.0; 3]; rank + 1];
        f_target[0] = dm[0];
        if rank >= 1 {
            f_target[1] = vec3::scale(dm[1], sigma * lambda_t);
        }
        if rank >= 2 {
            let scaled_d2 = vec3::scale(dm[2], lambda_t * lambda_t * options.curvature_scale);
            let tangent_tension = vec3::scale(
                dm[1],
                sigma * lambda_t * (options.curvature_scale - 1.0) * 0.5,
            );
            f_target[2] = vec3::add(scaled_d2, tangent_tension);
        }
        if rank >= 3 {
            f_target[3] = vec3::scale(
                dm[3],
                sigma * lambda_t * lambda_t * lambda_t * options.curvature_scale,
            );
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

    let mut cv_grid = work_slave.cv_grid.clone();
    let mut weights = work_slave.weights.clone();
    let mat = collocation_matrix(&along_params, along_deg, along_knots);
    let mut solved_rows = Vec::with_capacity(rank + 1);

    for (depth, rhs) in target_rows.into_iter().enumerate() {
        let solved = solve_linear_system_3d(mat.clone(), rhs)?;
        write_boundary_row(&mut cv_grid, weights.as_mut(), slave_edge, depth, &solved);
        solved_rows.push(solved);
    }

    if options.modify == AlignModifyMode::Project && cross_poles > rank + 1 {
        let orig_row0 = read_boundary_row(&work_slave.cv_grid, slave_edge, 0);
        let deltas: Vec<[f64; 3]> = solved_rows[0]
            .iter()
            .zip(orig_row0.iter())
            .map(|(&new_p, &old_p)| vec3::sub(new_p, old_p))
            .collect();
        let rem = (cross_poles - rank) as f64;
        for depth in (rank + 1)..cross_poles {
            let falloff = 0.5 * (1.0 - (depth - rank) as f64 / rem);
            let shifted: Vec<[f64; 3]> = read_boundary_row(&cv_grid, slave_edge, depth)
                .into_iter()
                .zip(deltas.iter())
                .map(|(p, &d)| vec3::add(p, vec3::scale(d, falloff)))
                .collect();
            write_boundary_row(&mut cv_grid, None, slave_edge, depth, &shifted);
        }
    }

    NurbsSurfacePatch::new(
        work_slave.u_degree,
        work_slave.v_degree,
        work_slave.u_knots.clone(),
        work_slave.v_knots.clone(),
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
