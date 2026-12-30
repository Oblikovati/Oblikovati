// SPDX-License-Identifier: GPL-2.0-only
//! Nearest-point edge curve projection and exact surface degree/knot refinement helpers
//! for Class-A surface alignment and continuity measurement (#4254).

use super::curve_edit::{elevate_curve_degree, insert_curve_knot};
use super::surface_align_helpers::{DERIV_EPS, edge_layout};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::vec3;

/// Extract the exact boundary `NurbsCurve3D` running along `edge`.
pub(super) fn extract_boundary_curve(
    patch: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
) -> Result<NurbsCurve3D, String> {
    let (nu, nv) = (patch.poles_u(), patch.poles_v());
    match edge {
        SurfaceBoundaryEdge::UMin => extract_u_boundary(patch, 0),
        SurfaceBoundaryEdge::UMax => extract_u_boundary(patch, nu - 1),
        SurfaceBoundaryEdge::VMin => extract_v_boundary(patch, 0),
        SurfaceBoundaryEdge::VMax => extract_v_boundary(patch, nv - 1),
    }
}

pub(super) fn extract_u_boundary(
    patch: &NurbsSurfacePatch,
    iu: usize,
) -> Result<NurbsCurve3D, String> {
    let cvs = patch.cv_grid[iu].clone();
    let ws = patch.weights.as_ref().map(|wg| wg[iu].clone());
    NurbsCurve3D::from_explicit(patch.v_degree, cvs, ws, patch.v_knots.clone())
}

fn extract_v_boundary(patch: &NurbsSurfacePatch, iv: usize) -> Result<NurbsCurve3D, String> {
    let nu = patch.poles_u();
    let cvs = (0..nu).map(|iu| patch.cv_grid[iu][iv]).collect();
    let ws = patch
        .weights
        .as_ref()
        .map(|wg| (0..nu).map(|iu| wg[iu][iv]).collect());
    NurbsCurve3D::from_explicit(patch.u_degree, cvs, ws, patch.u_knots.clone())
}

/// Project `target` onto `curve` via coarse grid seeding + damped Newton refinement,
/// returning the closest normalized parameter in `[0.0, 1.0]`.
pub(super) fn closest_param_on_curve_norm(curve: &NurbsCurve3D, target: [f64; 3]) -> f64 {
    let (t0, t1) = curve.domain();
    let span = t1 - t0;
    if span <= DERIV_EPS {
        return 0.0;
    }
    let (mut t, mut best_d2) = coarse_closest_param(curve, target, (t0, t1));
    for _ in 0..16 {
        let Some(step) = newton_closest_step(curve, target, t, span) else {
            break;
        };
        let Some((cand, d2)) = backtrack_closest_param(curve, target, (t, step), (t0, t1), best_d2)
        else {
            break;
        };
        (t, best_d2) = (cand, d2);
    }
    ((t - t0) / span).clamp(0.0, 1.0)
}

fn coarse_closest_param(
    curve: &NurbsCurve3D,
    target: [f64; 3],
    (t0, t1): (f64, f64),
) -> (f64, f64) {
    let grid_n = (curve.control_points.len() * 8).max(65);
    let (mut best_t, mut best_d2) = (t0, f64::INFINITY);
    for i in 0..grid_n {
        let t = t0 + (t1 - t0) * (i as f64 / (grid_n - 1) as f64);
        let d2 = vec3::norm_sq(vec3::sub(curve.eval(t), target));
        if d2 < best_d2 {
            (best_t, best_d2) = (t, d2);
        }
    }
    (best_t, best_d2)
}

fn newton_closest_step(curve: &NurbsCurve3D, target: [f64; 3], t: f64, span: f64) -> Option<f64> {
    let ders = curve.derivatives(t, 2);
    let diff = vec3::sub(ders[0], target);
    let g = vec3::dot(diff, ders[1]);
    let c1_sq = vec3::dot(ders[1], ders[1]);
    let h = c1_sq + vec3::dot(diff, ders[2]);
    let denom = if h > crate::tolerances::ULTRA_FINE_TOL {
        h
    } else {
        c1_sq
    };
    if denom <= crate::tolerances::SQUARED_LENGTH_TOL {
        return None;
    }
    let step = -g / denom;
    (step.abs() > crate::tolerances::SINGULARITY_TOL * span).then_some(step)
}

fn backtrack_closest_param(
    curve: &NurbsCurve3D,
    target: [f64; 3],
    (t, step): (f64, f64),
    (t0, t1): (f64, f64),
    best_d2: f64,
) -> Option<(f64, f64)> {
    let mut alpha = 1.0;
    for _ in 0..6 {
        let cand = (t + alpha * step).clamp(t0, t1);
        let d2 = vec3::norm_sq(vec3::sub(curve.eval(cand), target));
        if d2 < best_d2 {
            return Some((cand, d2));
        }
        alpha *= 0.5;
    }
    None
}

/// Estimate the normalized parameter sub-range `(s_m0, s_m1)` on `master_bdy` corresponding to
/// `slave_bdy` (`s_s = 0` -> `s_m0`, `s_s = 1` -> `s_m1`), supporting reversed and partial matches.
/// Snaps to exact master endpoints unless the interior projection is strictly much closer than the
/// endpoint, preventing tiny overhang stubs during B-Rep sewing.
pub(super) fn estimate_edge_param_range(
    master_bdy: &NurbsCurve3D,
    slave_bdy: &NurbsCurve3D,
) -> (f64, f64) {
    let ((tm0, tm1), (ts0, ts1)) = (master_bdy.domain(), slave_bdy.domain());
    let (pm0, pm1) = (master_bdy.eval(tm0), master_bdy.eval(tm1));
    let (ps0, ps1) = (slave_bdy.eval(ts0), slave_bdy.eval(ts1));
    let rev = vec3::dist(ps0, pm1) + vec3::dist(ps1, pm0) + crate::tolerances::DIRECTION_TOL
        < vec3::dist(ps0, pm0) + vec3::dist(ps1, pm1);
    let (e0, pe0, e1, pe1) = match rev {
        true => (1.0, pm1, 0.0, pm0),
        false => (0.0, pm0, 1.0, pm1),
    };
    let s0 = snap_or_project_endpoint(master_bdy, ps0, e0, pe0);
    let s1 = snap_or_project_endpoint(master_bdy, ps1, e1, pe1);
    match (s1 - s0).abs() < 1e-4 {
        true => (e0, e1),
        false => (s0, s1),
    }
}

fn snap_or_project_endpoint(
    master_bdy: &NurbsCurve3D,
    ps: [f64; 3],
    end_norm: f64,
    pe: [f64; 3],
) -> f64 {
    let (tm0, tm1) = master_bdy.domain();
    let proj = closest_param_on_curve_norm(master_bdy, ps);
    let d_end = vec3::dist(ps, pe);
    let d_proj = vec3::dist(ps, master_bdy.eval(tm0 + proj * (tm1 - tm0)));
    if d_proj < 0.5 * d_end { proj } else { end_norm }
}

/// Transform every U-column (`in_u == true`) or V-row (`in_u == false`) curve with `op`.
pub(super) fn transform_surface_curves<F>(
    patch: &NurbsSurfacePatch,
    in_u: bool,
    new_u_deg: usize,
    new_v_deg: usize,
    op: F,
) -> Result<NurbsSurfacePatch, String>
where
    F: FnMut(&NurbsCurve3D) -> Result<NurbsCurve3D, String>,
{
    if in_u {
        transform_u_curves(patch, (new_u_deg, new_v_deg), op)
    } else {
        transform_v_curves(patch, (new_u_deg, new_v_deg), op)
    }
}

fn transform_u_curves<F>(
    patch: &NurbsSurfacePatch,
    (u_deg, v_deg): (usize, usize),
    mut op: F,
) -> Result<NurbsSurfacePatch, String>
where
    F: FnMut(&NurbsCurve3D) -> Result<NurbsCurve3D, String>,
{
    let cols: Vec<_> = (0..patch.poles_v())
        .map(|iv| op(&extract_v_boundary(patch, iv)?))
        .collect::<Result<_, _>>()?;
    let (grid, weights) = assemble_u_columns(&cols, patch.weights.is_some());
    let (uk, vk) = (cols[0].knots.clone(), patch.v_knots.clone());
    NurbsSurfacePatch::new(u_deg, v_deg, uk, vk, grid, weights).map_err(|e| e.to_string())
}

type SurfacePoleGrid = (Vec<Vec<[f64; 3]>>, Option<Vec<Vec<f64>>>);

fn assemble_u_columns(cols: &[NurbsCurve3D], has_weights: bool) -> SurfacePoleGrid {
    let (new_nu, nv) = (cols[0].control_points.len(), cols.len());
    let mut grid = vec![vec![[0.0; 3]; nv]; new_nu];
    let mut weights = has_weights.then(|| vec![vec![1.0; nv]; new_nu]);
    for (iv, col) in cols.iter().enumerate() {
        for iu in 0..new_nu {
            grid[iu][iv] = col.control_points[iu];
            if let (Some(wg), Some(cw)) = (weights.as_mut(), col.weights.as_ref()) {
                wg[iu][iv] = cw[iu];
            }
        }
    }
    (grid, weights)
}

fn transform_v_curves<F>(
    patch: &NurbsSurfacePatch,
    (u_deg, v_deg): (usize, usize),
    mut op: F,
) -> Result<NurbsSurfacePatch, String>
where
    F: FnMut(&NurbsCurve3D) -> Result<NurbsCurve3D, String>,
{
    let rows: Vec<_> = (0..patch.poles_u())
        .map(|iu| op(&extract_u_boundary(patch, iu)?))
        .collect::<Result<_, _>>()?;
    let (grid, weights) = assemble_v_rows(&rows, patch.weights.is_some());
    let (uk, vk) = (patch.u_knots.clone(), rows[0].knots.clone());
    NurbsSurfacePatch::new(u_deg, v_deg, uk, vk, grid, weights).map_err(|e| e.to_string())
}

fn assemble_v_rows(rows: &[NurbsCurve3D], has_weights: bool) -> SurfacePoleGrid {
    let grid = rows.iter().map(|r| r.control_points.clone()).collect();
    let weights = has_weights.then(|| {
        rows.iter()
            .map(|r| {
                r.weights
                    .clone()
                    .unwrap_or_else(|| vec![1.0; r.control_points.len()])
            })
            .collect()
    });
    (grid, weights)
}

pub(super) fn elevate_surface_degree(
    patch: &NurbsSurfacePatch,
    in_u: bool,
    target_degree: usize,
) -> Result<NurbsSurfacePatch, String> {
    let cur_deg = if in_u { patch.u_degree } else { patch.v_degree };
    if cur_deg >= target_degree {
        return Ok(patch.clone());
    }
    let (new_u_deg, new_v_deg) = if in_u {
        (target_degree, patch.v_degree)
    } else {
        (patch.u_degree, target_degree)
    };
    transform_surface_curves(patch, in_u, new_u_deg, new_v_deg, |c| {
        elevate_curve_degree(c, target_degree)
    })
}

pub(super) fn insert_surface_knot(
    patch: &NurbsSurfacePatch,
    in_u: bool,
    u: f64,
    multiplicity: usize,
) -> Result<NurbsSurfacePatch, String> {
    if multiplicity == 0 {
        return Ok(patch.clone());
    }
    transform_surface_curves(patch, in_u, patch.u_degree, patch.v_degree, |c| {
        insert_curve_knot(c, u, multiplicity)
    })
}

/// Prepare `slave` for exact alignment to `master` at `rank` over `master_range`:
/// 1. Elevate cross-edge degree (and insert midpoint knot if needed) so `cross_deg >= rank` and
///    `cross_poles >= rank + 1`.
/// 2. Elevate along-edge degree to at least `master`'s along-edge degree.
/// 3. Insert mapped interior knots from `master`'s along-edge knot vector into `slave` so `slave`'s
///    along-edge B-spline space contains `master`'s boundary curve & cross-derivatives.
pub(super) fn refine_slave_to_match_master_edge(
    master: &NurbsSurfacePatch,
    master_edge: SurfaceBoundaryEdge,
    slave: &NurbsSurfacePatch,
    slave_edge: SurfaceBoundaryEdge,
    rank: usize,
    master_range: (f64, f64),
) -> Result<NurbsSurfacePatch, String> {
    let cross_is_u = matches!(
        slave_edge,
        SurfaceBoundaryEdge::UMin | SurfaceBoundaryEdge::UMax
    );
    let mut work = ensure_cross_edge_capacity(slave, cross_is_u, rank)?;
    let (_, _, _, m_deg, m_knots, m_poles) = edge_layout(master, master_edge);
    work = elevate_surface_degree(&work, !cross_is_u, m_deg)?;
    let interior = collect_mapped_master_knots(m_knots, m_deg, m_poles, master_range);
    insert_missing_along_knots(work, slave_edge, !cross_is_u, &interior)
}

fn ensure_cross_edge_capacity(
    slave: &NurbsSurfacePatch,
    cross_is_u: bool,
    rank: usize,
) -> Result<NurbsSurfacePatch, String> {
    let work = elevate_surface_degree(slave, cross_is_u, rank)?;
    let (poles, (c0, c1)) = match cross_is_u {
        true => (work.poles_u(), work.u_domain()),
        false => (work.poles_v(), work.v_domain()),
    };
    if poles > rank {
        return Ok(work);
    }
    insert_surface_knot(&work, cross_is_u, 0.5 * (c0 + c1), (rank + 1) - poles)
}

fn collect_mapped_master_knots(
    m_knots: &[f64],
    m_deg: usize,
    m_poles: usize,
    (s_m0, s_m1): (f64, f64),
) -> Vec<(f64, usize)> {
    let (m_min, m_span) = (m_knots[m_deg], m_knots[m_poles] - m_knots[m_deg]);
    if m_span <= DERIV_EPS || (s_m1 - s_m0).abs() <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Vec::new();
    }
    let mut out: Vec<(f64, usize)> = Vec::new();
    for &kv in &m_knots[(m_deg + 1)..m_poles] {
        push_interior_knot(&mut out, ((kv - m_min) / m_span - s_m0) / (s_m1 - s_m0));
    }
    out
}

fn push_interior_knot(out: &mut Vec<(f64, usize)>, s_s: f64) {
    let tol = crate::tolerances::COARSE_SOLVER_TOL;
    if s_s <= tol || s_s >= 1.0 - tol {
        return;
    }
    let eps = crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    if let Some(last) = out.iter_mut().find(|(k, _)| (*k - s_s).abs() < eps) {
        last.1 += 1;
    } else {
        out.push((s_s, 1));
    }
}

fn insert_missing_along_knots(
    mut work: NurbsSurfacePatch,
    slave_edge: SurfaceBoundaryEdge,
    along_is_u: bool,
    master_interior: &[(f64, usize)],
) -> Result<NurbsSurfacePatch, String> {
    for &(s_s, req_mult) in master_interior {
        let (u_target, need) = missing_knot_multiplicity(&work, slave_edge, s_s, req_mult);
        if need > 0 {
            work = insert_surface_knot(&work, along_is_u, u_target, need)?;
        }
    }
    Ok(work)
}

fn missing_knot_multiplicity(
    work: &NurbsSurfacePatch,
    slave_edge: SurfaceBoundaryEdge,
    s_s: f64,
    req_mult: usize,
) -> (f64, usize) {
    let (_, _, _, deg, knots, poles) = edge_layout(work, slave_edge);
    let span = knots[poles] - knots[deg];
    let (u_target, tol) = (
        knots[deg] + s_s * span,
        crate::tolerances::COARSE_SOLVER_TOL * span,
    );
    let have = knots[(deg + 1)..poles]
        .iter()
        .filter(|&&k| (k - u_target).abs() <= tol)
        .count();
    (u_target, req_mult.min(deg).saturating_sub(have))
}
