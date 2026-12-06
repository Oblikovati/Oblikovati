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
    let nu = patch.poles_u();
    let nv = patch.poles_v();
    match edge {
        SurfaceBoundaryEdge::UMin => {
            let cvs = patch.cv_grid[0].clone();
            let ws = patch.weights.as_ref().map(|wg| wg[0].clone());
            NurbsCurve3D::from_explicit(patch.v_degree, cvs, ws, patch.v_knots.clone())
        }
        SurfaceBoundaryEdge::UMax => {
            let cvs = patch.cv_grid[nu - 1].clone();
            let ws = patch.weights.as_ref().map(|wg| wg[nu - 1].clone());
            NurbsCurve3D::from_explicit(patch.v_degree, cvs, ws, patch.v_knots.clone())
        }
        SurfaceBoundaryEdge::VMin => {
            let cvs = (0..nu).map(|iu| patch.cv_grid[iu][0]).collect();
            let ws = patch
                .weights
                .as_ref()
                .map(|wg| (0..nu).map(|iu| wg[iu][0]).collect());
            NurbsCurve3D::from_explicit(patch.u_degree, cvs, ws, patch.u_knots.clone())
        }
        SurfaceBoundaryEdge::VMax => {
            let cvs = (0..nu).map(|iu| patch.cv_grid[iu][nv - 1]).collect();
            let ws = patch
                .weights
                .as_ref()
                .map(|wg| (0..nu).map(|iu| wg[iu][nv - 1]).collect());
            NurbsCurve3D::from_explicit(patch.u_degree, cvs, ws, patch.u_knots.clone())
        }
    }
}

/// Project `target` onto `curve` via coarse grid seeding + damped Newton refinement,
/// returning the closest normalized parameter in `[0.0, 1.0]`.
pub(super) fn closest_param_on_curve_norm(curve: &NurbsCurve3D, target: [f64; 3]) -> f64 {
    let (t0, t1) = curve.domain();
    let span = t1 - t0;
    if span <= DERIV_EPS {
        return 0.0;
    }
    let grid_n = (curve.control_points.len() * 8).max(65);
    let mut best_t = t0;
    let mut best_d2 = f64::INFINITY;
    for i in 0..grid_n {
        let t = t0 + span * (i as f64 / (grid_n - 1) as f64);
        let d2 = vec3::norm_sq(vec3::sub(curve.eval(t), target));
        if d2 < best_d2 {
            best_d2 = d2;
            best_t = t;
        }
    }
    let mut t = best_t;
    for _ in 0..16 {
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
            break;
        }
        let step = -g / denom;
        if step.abs() <= crate::tolerances::SINGULARITY_TOL * span {
            break;
        }
        let mut alpha = 1.0;
        let mut improved = false;
        for _ in 0..6 {
            let cand = (t + alpha * step).clamp(t0, t1);
            let d2 = vec3::norm_sq(vec3::sub(curve.eval(cand), target));
            if d2 < best_d2 {
                best_d2 = d2;
                t = cand;
                improved = true;
                break;
            }
            alpha *= 0.5;
        }
        if !improved {
            break;
        }
    }
    ((t - t0) / span).clamp(0.0, 1.0)
}

/// Estimate the normalized parameter sub-range `(s_m0, s_m1)` on `master_bdy` corresponding to
/// `slave_bdy` (`s_s = 0` -> `s_m0`, `s_s = 1` -> `s_m1`), supporting reversed and partial matches.
/// Snaps to exact master endpoints unless the interior projection is strictly much closer than the
/// endpoint, preventing tiny overhang stubs during B-Rep sewing.
pub(super) fn estimate_edge_param_range(
    master_bdy: &NurbsCurve3D,
    slave_bdy: &NurbsCurve3D,
) -> (f64, f64) {
    let (tm0, tm1) = master_bdy.domain();
    let (ts0, ts1) = slave_bdy.domain();
    let pm0 = master_bdy.eval(tm0);
    let pm1 = master_bdy.eval(tm1);
    let ps0 = slave_bdy.eval(ts0);
    let ps1 = slave_bdy.eval(ts1);

    let fwd_cost = vec3::dist(ps0, pm0) + vec3::dist(ps1, pm1);
    let rev_cost = vec3::dist(ps0, pm1) + vec3::dist(ps1, pm0);
    let (e0, pe0, e1, pe1) = if rev_cost + crate::tolerances::DIRECTION_TOL < fwd_cost {
        (1.0, pm1, 0.0, pm0)
    } else {
        (0.0, pm0, 1.0, pm1)
    };

    let snap_or_project = |ps: [f64; 3], end_norm: f64, pe: [f64; 3]| -> f64 {
        let proj = closest_param_on_curve_norm(master_bdy, ps);
        let d_end = vec3::dist(ps, pe);
        let d_proj = vec3::dist(ps, master_bdy.eval(tm0 + proj * (tm1 - tm0)));
        if d_proj < 0.5 * d_end { proj } else { end_norm }
    };

    let s_m0 = snap_or_project(ps0, e0, pe0);
    let s_m1 = snap_or_project(ps1, e1, pe1);
    if (s_m1 - s_m0).abs() < 1e-4 {
        (e0, e1)
    } else {
        (s_m0, s_m1)
    }
}

/// Transform every U-column (`in_u == true`) or V-row (`in_u == false`) curve with `op`.
fn transform_surface_curves<F>(
    patch: &NurbsSurfacePatch,
    in_u: bool,
    new_u_deg: usize,
    new_v_deg: usize,
    mut op: F,
) -> Result<NurbsSurfacePatch, String>
where
    F: FnMut(&NurbsCurve3D) -> Result<NurbsCurve3D, String>,
{
    let nu = patch.poles_u();
    let nv = patch.poles_v();
    if in_u {
        let mut cols = Vec::with_capacity(nv);
        for iv in 0..nv {
            let cvs = (0..nu).map(|iu| patch.cv_grid[iu][iv]).collect();
            let ws = patch
                .weights
                .as_ref()
                .map(|wg| (0..nu).map(|iu| wg[iu][iv]).collect());
            let c = NurbsCurve3D::from_explicit(patch.u_degree, cvs, ws, patch.u_knots.clone())?;
            cols.push(op(&c)?);
        }
        let new_nu = cols[0].control_points.len();
        let new_u_knots = cols[0].knots.clone();
        let mut grid = vec![vec![[0.0; 3]; nv]; new_nu];
        let mut weights = patch.weights.as_ref().map(|_| vec![vec![1.0; nv]; new_nu]);
        for (iv, col) in cols.iter().enumerate() {
            for iu in 0..new_nu {
                grid[iu][iv] = col.control_points[iu];
                if let (Some(wg), Some(cw)) = (weights.as_mut(), col.weights.as_ref()) {
                    wg[iu][iv] = cw[iu];
                }
            }
        }
        NurbsSurfacePatch::new(
            new_u_deg,
            new_v_deg,
            new_u_knots,
            patch.v_knots.clone(),
            grid,
            weights,
        )
        .map_err(|e| e.to_string())
    } else {
        let mut rows = Vec::with_capacity(nu);
        for iu in 0..nu {
            let cvs = patch.cv_grid[iu].clone();
            let ws = patch.weights.as_ref().map(|wg| wg[iu].clone());
            let c = NurbsCurve3D::from_explicit(patch.v_degree, cvs, ws, patch.v_knots.clone())?;
            rows.push(op(&c)?);
        }
        let new_v_knots = rows[0].knots.clone();
        let grid = rows.iter().map(|r| r.control_points.clone()).collect();
        let weights = patch.weights.as_ref().map(|_| {
            rows.iter()
                .map(|r| {
                    r.weights
                        .clone()
                        .unwrap_or_else(|| vec![1.0; r.control_points.len()])
                })
                .collect()
        });
        NurbsSurfacePatch::new(
            new_u_deg,
            new_v_deg,
            patch.u_knots.clone(),
            new_v_knots,
            grid,
            weights,
        )
        .map_err(|e| e.to_string())
    }
}

fn elevate_surface_degree(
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

fn insert_surface_knot(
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
    let along_is_u = !cross_is_u;
    let mut work = slave.clone();

    let cross_deg = if cross_is_u {
        work.u_degree
    } else {
        work.v_degree
    };
    if cross_deg < rank {
        work = elevate_surface_degree(&work, cross_is_u, rank)?;
    }
    let cross_poles = if cross_is_u {
        work.poles_u()
    } else {
        work.poles_v()
    };
    if cross_poles < rank + 1 {
        let (c0, c1) = if cross_is_u {
            work.u_domain()
        } else {
            work.v_domain()
        };
        let need = (rank + 1) - cross_poles;
        work = insert_surface_knot(&work, cross_is_u, 0.5 * (c0 + c1), need)?;
    }

    let (_, _, _, m_along_deg, m_along_knots, m_along_poles) = edge_layout(master, master_edge);
    let s_along_deg = if along_is_u {
        work.u_degree
    } else {
        work.v_degree
    };
    if s_along_deg < m_along_deg {
        work = elevate_surface_degree(&work, along_is_u, m_along_deg)?;
    }

    let (s_m0, s_m1) = master_range;
    let m_min = m_along_knots[m_along_deg];
    let m_max = m_along_knots[m_along_poles];
    let m_span = m_max - m_min;
    if m_span <= DERIV_EPS || (s_m1 - s_m0).abs() <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Ok(work);
    }

    let mut master_interior: Vec<(f64, usize)> = Vec::new();
    for &kv in &m_along_knots[(m_along_deg + 1)..m_along_poles] {
        let norm = (kv - m_min) / m_span;
        let s_s = (norm - s_m0) / (s_m1 - s_m0);
        if s_s <= crate::tolerances::COARSE_SOLVER_TOL
            || s_s >= 1.0 - crate::tolerances::COARSE_SOLVER_TOL
        {
            continue;
        }
        if let Some(last) = master_interior
            .iter_mut()
            .find(|(k, _)| (*k - s_s).abs() < crate::tolerances::GEOMETRIC_COINCIDENCE_TOL)
        {
            last.1 += 1;
        } else {
            master_interior.push((s_s, 1));
        }
    }

    for (s_s, req_mult) in master_interior {
        let (_, _, _, cur_deg, cur_knots, cur_poles) = edge_layout(&work, slave_edge);
        let s_min = cur_knots[cur_deg];
        let s_max = cur_knots[cur_poles];
        let s_span = s_max - s_min;
        let u_target = s_min + s_s * s_span;
        let tol = crate::tolerances::COARSE_SOLVER_TOL * s_span;
        let existing = cur_knots[(cur_deg + 1)..cur_poles]
            .iter()
            .filter(|&&k| (k - u_target).abs() <= tol)
            .count();
        let target_mult = req_mult.min(cur_deg);
        if target_mult > existing {
            work = insert_surface_knot(&work, along_is_u, u_target, target_mult - existing)?;
        }
    }

    Ok(work)
}

/// Compute maximum displacement between `before` and `after` patches (CV-wise if grids match,
/// otherwise sampled across the parametric domain).
pub(super) fn max_patch_displacement(before: &NurbsSurfacePatch, after: &NurbsSurfacePatch) -> f64 {
    if before.poles_u() == after.poles_u() && before.poles_v() == after.poles_v() {
        let mut max_d = 0.0_f64;
        for (row_old, row_new) in before.cv_grid.iter().zip(after.cv_grid.iter()) {
            for (&p_old, &p_new) in row_old.iter().zip(row_new.iter()) {
                max_d = max_d.max(vec3::dist(p_old, p_new));
            }
        }
        return max_d;
    }
    let (u0_b, u1_b) = before.u_domain();
    let (v0_b, v1_b) = before.v_domain();
    let (u0_a, u1_a) = after.u_domain();
    let (v0_a, v1_a) = after.v_domain();
    let n = 17_usize;
    let mut max_d = 0.0_f64;
    for iu in 0..n {
        let su = iu as f64 / (n - 1) as f64;
        let ub = u0_b + su * (u1_b - u0_b);
        let ua = u0_a + su * (u1_a - u0_a);
        for iv in 0..n {
            let sv = iv as f64 / (n - 1) as f64;
            let vb = v0_b + sv * (v1_b - v0_b);
            let va = v0_a + sv * (v1_a - v0_a);
            max_d = max_d.max(vec3::dist(before.eval(ub, vb), after.eval(ua, va)));
        }
    }
    max_d
}
