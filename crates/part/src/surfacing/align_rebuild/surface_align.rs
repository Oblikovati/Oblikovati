// SPDX-License-Identifier: GPL-2.0-only
//! Surface-to-surface boundary continuity measurement (`G0..G3`) and exact CV-row
//! alignment (`align_surface_edge`) for Class-A NURBS patches (Milestone M49 P2, #4254).

use super::align_locks::{LockedRows, locked_rows, require_free_rows};
use super::curve_edit::{collocation_matrix, greville_abscissae};
use super::surface_align_helpers::{
    DERIV_EPS, boundary_derivative_matrix, continuity_rank, edge_curve_end, edge_layout, end_param,
    estimate_cross_scale, read_boundary_row, write_boundary_row,
};
use super::surface_align_refine::{
    closest_param_on_curve_norm, estimate_edge_param_range, extract_boundary_curve,
    refine_slave_to_match_master_edge,
};
use crate::surfacing::blend_curve::{CurveEnd, measure_curve_junction_continuity};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::curves_math::{basis_funs_ders, find_span, solve_linear_system_3d};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::surfacing::tool_contract::ContinuityOrder;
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
    /// The CV row at the edge of the moved surface stays.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lock_position: bool,
    /// The second CV row of the moved surface stays.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lock_tangent: bool,
}

impl Default for AlignSurfaceOptions {
    fn default() -> Self {
        Self {
            modify: AlignModifyMode::Edge,
            tangent_scale: 1.0,
            curvature_scale: 1.0,
            lock_position: false,
            lock_tangent: false,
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
    ///
    /// # Example
    /// `report.meets(ContinuityOrder::G2Curvature, ClassAContinuityTolerances::default())`
    pub fn meets(
        &self,
        order: ContinuityOrder,
        tolerances: crate::surfacing::tool_contract::ClassAContinuityTolerances,
    ) -> bool {
        let Some(rank) = continuity_rank(order) else {
            return true;
        };
        let within = |value: f64, limit: f64| value.is_finite() && value <= limit;
        let checks = [
            tolerances.passes_g0(self.max_position_gap_mm),
            tolerances.passes_g1(self.max_tangent_angle_deg),
            within(self.max_curvature_rel_err, tolerances.curvature_ratio),
            within(
                self.max_curvature_rate_rel_err,
                tolerances.curvature_rate_ratio,
            ),
        ];
        checks.iter().take(rank + 1).all(|met| *met)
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
    let m_bdy = extract_boundary_curve(master, master_edge)?;
    let s_bdy = extract_boundary_curve(slave, slave_edge)?;
    let mut r = zero_continuity_report(n);
    for i in 0..n {
        let s = i as f64 / (n - 1) as f64;
        let m = (master, master_edge, &m_bdy);
        let sl = (slave, slave_edge, &s_bdy);
        merge_junction_max(&mut r, &sample_edge_junction(m, sl, s)?);
    }
    Ok(r)
}

fn sample_edge_junction(
    (master, m_edge, m_bdy): (&NurbsSurfacePatch, SurfaceBoundaryEdge, &NurbsCurve3D),
    (slave, s_edge, s_bdy): (&NurbsSurfacePatch, SurfaceBoundaryEdge, &NurbsCurve3D),
    s_s: f64,
) -> Result<crate::surfacing::blend_curve::CurveJunctionContinuity, String> {
    let (ts0, ts1) = s_bdy.domain();
    let s_m = closest_param_on_curve_norm(m_bdy, s_bdy.eval(ts0 + s_s * (ts1 - ts0)));
    let iso_m = extract_cross_isoparm(master, m_edge, s_m)?;
    let iso_s = extract_cross_isoparm(slave, s_edge, s_s)?;
    Ok(measure_curve_junction_continuity(
        &iso_m,
        edge_curve_end(m_edge),
        &iso_s,
        edge_curve_end(s_edge),
    ))
}

pub(super) fn zero_continuity_report(samples: usize) -> SurfaceEdgeContinuityReport {
    SurfaceEdgeContinuityReport {
        samples,
        max_position_gap_mm: 0.0,
        max_tangent_angle_deg: 0.0,
        max_curvature_rel_err: 0.0,
        max_curvature_rate_rel_err: 0.0,
    }
}

pub(super) fn merge_junction_max(
    r: &mut SurfaceEdgeContinuityReport,
    j: &crate::surfacing::blend_curve::CurveJunctionContinuity,
) {
    r.max_position_gap_mm = r.max_position_gap_mm.max(j.position_gap_mm);
    r.max_tangent_angle_deg = r.max_tangent_angle_deg.max(j.tangent_angle_deg);
    r.max_curvature_rel_err = r.max_curvature_rel_err.max(j.curvature_relative_dev);
    r.max_curvature_rate_rel_err = r
        .max_curvature_rate_rel_err
        .max(j.curvature_rate_relative_dev);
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
    validate_align_options(options)?;
    let Some(rank) = continuity_rank(order) else {
        return Ok(slave.clone());
    };
    require_free_rows(slave, slave_edge, rank, options)?;
    let r = aligned_master_range(master, master_edge, slave, slave_edge)?;
    let w = refine_slave_to_match_master_edge(master, master_edge, slave, slave_edge, rank, r)?;
    let (cv, wt) =
        solve_aligned_cv_grid((master, master_edge), (&w, slave_edge), (rank, r), options)?;
    NurbsSurfacePatch::new(w.u_degree, w.v_degree, w.u_knots, w.v_knots, cv, wt)
        .map_err(|e| e.to_string())
}

fn aligned_master_range(
    master: &NurbsSurfacePatch,
    m_edge: SurfaceBoundaryEdge,
    slave: &NurbsSurfacePatch,
    s_edge: SurfaceBoundaryEdge,
) -> Result<(f64, f64), String> {
    let mb = extract_boundary_curve(master, m_edge)?;
    let sb = extract_boundary_curve(slave, s_edge)?;
    Ok(estimate_edge_param_range(&mb, &sb))
}

fn validate_align_options(options: AlignSurfaceOptions) -> Result<(), String> {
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
    Ok(())
}

/// The distance of a CV row from the edge in rows, and its CVs.
type SolvedRow = (usize, Vec<[f64; 3]>);
type AlignGridResult = (Vec<Vec<[f64; 3]>>, Option<Vec<Vec<f64>>>);

fn solve_aligned_cv_grid(
    m: (&NurbsSurfacePatch, SurfaceBoundaryEdge),
    (work, s_edge): (&NurbsSurfacePatch, SurfaceBoundaryEdge),
    (rank, range): (usize, (f64, f64)),
    opt: AlignSurfaceOptions,
) -> Result<AlignGridResult, String> {
    let rows = solve_rows(m, (work, s_edge), (rank, range), opt)?;
    let (_, _, cp, ..) = edge_layout(work, s_edge);
    let sizes = (rank, cp, opt.modify);
    Ok(apply_solved_rows(work, s_edge, rows, sizes))
}

fn solve_rows(
    m: (&NurbsSurfacePatch, SurfaceBoundaryEdge),
    (work, s_edge): (&NurbsSurfacePatch, SurfaceBoundaryEdge),
    (rank, range): (usize, (f64, f64)),
    opt: AlignSurfaceOptions,
) -> Result<Vec<SolvedRow>, String> {
    let (cd, ck, cp, ad, ak, ap) = edge_layout(work, s_edge);
    let d_mat = boundary_derivative_matrix(cd, ck, cp, s_edge, rank)?;
    let lt = estimate_cross_scale(m.0, m.1, work, s_edge, range)? * opt.tangent_scale;
    let params = greville_abscissae(ap, ad, ak);
    let sc = (edge_flow_sign(m.1, s_edge), lt, opt.curvature_scale);
    let locked = locked_rows(work, s_edge, &params, opt)?;
    let basis = (&d_mat[..], &locked);
    let targets = build_align_targets(m, (ak, ad, ap), &params, basis, sc, (rank, range))?;
    free_rows(&collocation_matrix(&params, ad, ak), targets, &locked)
}

/// The CVs of each row that the alignment moves. A locked row keeps its CVs without a difference
/// from the solution.
fn free_rows(
    mat: &[Vec<f64>],
    targets: Vec<Vec<[f64; 3]>>,
    locked: &LockedRows,
) -> Result<Vec<SolvedRow>, String> {
    let is_free = |depth: &usize| locked.get(*depth).is_none_or(Option::is_none);
    let targets = targets.into_iter().enumerate();
    let free = targets.filter(|(depth, _)| is_free(depth));
    free.map(|(depth, rhs)| Ok((depth, solve_linear_system_3d(mat.to_vec(), rhs)?)))
        .collect()
}

fn edge_flow_sign(master_edge: SurfaceBoundaryEdge, slave_edge: SurfaceBoundaryEdge) -> f64 {
    let fm = if edge_curve_end(master_edge) == CurveEnd::End {
        1.0
    } else {
        -1.0
    };
    let fs = if edge_curve_end(slave_edge) == CurveEnd::Start {
        1.0
    } else {
        -1.0
    };
    fm * fs
}

fn build_align_targets(
    (master, m_edge): (&NurbsSurfacePatch, SurfaceBoundaryEdge),
    (ak, ad, ap): (&[f64], usize, usize),
    params: &[f64],
    (d_mat, locked): (&[Vec<f64>], &LockedRows),
    scales: (f64, f64, f64),
    (rank, (sm0, sm1)): (usize, (f64, f64)),
) -> Result<Vec<Vec<[f64; 3]>>, String> {
    let (a_min, a_span) = (ak[ad], (ak[ap] - ak[ad]).max(DERIV_EPS));
    let end_m = edge_curve_end(m_edge);
    let mut rows = vec![vec![[0.0; 3]; ap]; rank + 1];
    for (k, &s_val) in params.iter().enumerate() {
        let s_m = (sm0 + ((s_val - a_min) / a_span).clamp(0.0, 1.0) * (sm1 - sm0)).clamp(0.0, 1.0);
        let iso = extract_cross_isoparm(master, m_edge, s_m)?;
        let ft = scaled_target_derivs(&iso.derivatives(end_param(&iso, end_m), rank), rank, scales);
        forward_substitute_depth(&ft, (d_mat, locked), &mut rows, k);
    }
    Ok(rows)
}

fn scaled_target_derivs(
    dm: &[[f64; 3]],
    rank: usize,
    (sigma, lt, cs): (f64, f64, f64),
) -> Vec<[f64; 3]> {
    let mut f = vec![[0.0; 3]; rank + 1];
    f[0] = dm[0];
    if rank >= 1 {
        f[1] = vec3::scale(dm[1], sigma * lt);
    }
    if rank >= 2 {
        let d2 = vec3::scale(dm[2], lt * lt * cs);
        let tension = vec3::scale(dm[1], sigma * lt * (cs - 1.0) * 0.5);
        f[2] = vec3::add(d2, tension);
    }
    if rank >= 3 {
        f[3] = vec3::scale(dm[3], sigma * lt * lt * lt * cs);
    }
    f
}

fn forward_substitute_depth(
    f_target: &[[f64; 3]],
    (d_mat, locked): (&[Vec<f64>], &LockedRows),
    target_rows: &mut [Vec<[f64; 3]>],
    col: usize,
) {
    let mut q = vec![[0.0; 3]; f_target.len()];
    for r in 0..f_target.len() {
        let mut rhs = f_target[r];
        for j in 0..r {
            rhs = vec3::sub(rhs, vec3::scale(q[j], d_mat[r][j]));
        }
        let kept = locked.get(r).and_then(Option::as_ref);
        q[r] = kept.map_or_else(|| vec3::scale(rhs, 1.0 / d_mat[r][r]), |row| row[col]);
        target_rows[r][col] = q[r];
    }
}

fn apply_solved_rows(
    work: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    rows: Vec<SolvedRow>,
    (rank, cp, modify): (usize, usize, AlignModifyMode),
) -> AlignGridResult {
    let (mut cv, mut wt) = (work.cv_grid.clone(), work.weights.clone());
    for (depth, row) in rows {
        write_boundary_row(&mut cv, wt.as_mut(), edge, depth, &row);
    }
    let row0 = read_boundary_row(&cv, edge, 0);
    if modify == AlignModifyMode::Project && cp > rank + 1 {
        project_interior_rows(work, &mut cv, edge, &row0, (rank, cp));
    }
    (cv, wt)
}

fn project_interior_rows(
    work: &NurbsSurfacePatch,
    cv: &mut [Vec<[f64; 3]>],
    edge: SurfaceBoundaryEdge,
    solved0: &[[f64; 3]],
    (rank, cp): (usize, usize),
) {
    let orig0 = read_boundary_row(&work.cv_grid, edge, 0);
    let deltas: Vec<_> = solved0
        .iter()
        .zip(&orig0)
        .map(|(&n, &o)| vec3::sub(n, o))
        .collect();
    let rem = (cp - rank) as f64;
    for depth in (rank + 1)..cp {
        let f = 0.5 * (1.0 - (depth - rank) as f64 / rem);
        let shifted = shift_row(&read_boundary_row(cv, edge, depth), &deltas, f);
        write_boundary_row(cv, None, edge, depth, &shifted);
    }
}

fn shift_row(row: &[[f64; 3]], deltas: &[[f64; 3]], factor: f64) -> Vec<[f64; 3]> {
    row.iter()
        .zip(deltas)
        .map(|(&p, &d)| vec3::add(p, vec3::scale(d, factor)))
        .collect()
}

/// Extract the exact cross-boundary isoparm `NurbsCurve3D` at normalized along-edge parameter
/// `s_norm` in `[0.0, 1.0]`.
pub(crate) fn extract_cross_isoparm(
    patch: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
    s_norm: f64,
) -> Result<NurbsCurve3D, String> {
    let s = s_norm.clamp(0.0, 1.0);
    let along_u = matches!(edge, SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::UMax);
    let ((d0, d1), nf, df, kf) = fixed_axis_info(patch, along_u);
    let param = d0 + s * (d1 - d0);
    let span = find_span(nf - 1, df, param, kf);
    let basis = &basis_funs_ders(span, param, df, 0, kf)[0];
    let (cvs, ws) = eval_isoparm_poles(patch, along_u, span - df, basis)?;
    let (deg, knots) = if along_u {
        (patch.u_degree, &patch.u_knots)
    } else {
        (patch.v_degree, &patch.v_knots)
    };
    NurbsCurve3D::from_explicit(deg, cvs, ws, knots.clone())
}

fn fixed_axis_info(patch: &NurbsSurfacePatch, along_u: bool) -> ((f64, f64), usize, usize, &[f64]) {
    if along_u {
        (
            patch.v_domain(),
            patch.poles_v(),
            patch.v_degree,
            &patch.v_knots,
        )
    } else {
        (
            patch.u_domain(),
            patch.poles_u(),
            patch.u_degree,
            &patch.u_knots,
        )
    }
}

type IsoparmPoles = (Vec<[f64; 3]>, Option<Vec<f64>>);

fn eval_isoparm_poles(
    patch: &NurbsSurfacePatch,
    along_u: bool,
    base: usize,
    basis: &[f64],
) -> Result<IsoparmPoles, String> {
    let n = if along_u {
        patch.poles_u()
    } else {
        patch.poles_v()
    };
    let pairs: Vec<_> = (0..n)
        .map(|k| isoparm_pole_at(patch, along_u, k, base, basis))
        .collect::<Result<_, _>>()?;
    let (cvs, ws): (Vec<_>, Vec<_>) = pairs.into_iter().unzip();
    Ok((cvs, patch.weights.is_some().then_some(ws)))
}

fn isoparm_pole_at(
    patch: &NurbsSurfacePatch,
    along_u: bool,
    k: usize,
    base: usize,
    basis: &[f64],
) -> Result<([f64; 3], f64), String> {
    let (num, den) = accumulate_isoparm_pole(patch, (along_u, k, base), basis);
    if den.abs() <= DERIV_EPS {
        let axis = if along_u { "U" } else { "V" };
        return Err(format!("degenerate rational weight along {axis} isoparm"));
    }
    Ok(([num[0] / den, num[1] / den, num[2] / den], den))
}

fn accumulate_isoparm_pole(
    patch: &NurbsSurfacePatch,
    (along_u, k, base): (bool, usize, usize),
    basis: &[f64],
) -> ([f64; 3], f64) {
    let (mut num, mut den) = ([0.0; 3], 0.0);
    for (j, &nj) in basis.iter().enumerate() {
        let (iu, iv) = if along_u {
            (k, base + j)
        } else {
            (base + j, k)
        };
        let c = nj * patch.weights.as_ref().map_or(1.0, |wg| wg[iu][iv]);
        let p = patch.cv_grid[iu][iv];
        num = [num[0] + c * p[0], num[1] + c * p[1], num[2] + c * p[2]];
        den += c;
    }
    (num, den)
}
