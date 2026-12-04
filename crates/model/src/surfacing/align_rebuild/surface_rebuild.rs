// SPDX-License-Identifier: GPL-2.0-only
//! Tensor-product NURBS surface rebuild, exact isoparm detaching, and Laplacian hull fairing
//! (Milestone M49 P2, #4254).

use super::curve_edit::{collocation_matrix, detach_curve_at, greville_abscissae};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::curves_math::{clamped_uniform_knots, solve_linear_system_3d};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::vec3;
use serde::{Deserialize, Serialize};

const MIN_DEGREE: usize = 1;
const MAX_DEGREE: usize = 7;

/// Output of [`rebuild_surface`] containing the rebuilt patch and maximum geometric deviation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurfaceRebuildResult {
    pub patch: NurbsSurfacePatch,
    /// Maximum Euclidean deviation between the original and rebuilt surfaces (database units `cm`).
    pub max_deviation: f64,
}

/// Rebuild `patch` with `(target_u_deg, target_v_deg)` and `(target_u_spans, target_v_spans)`
/// via two-pass tensor-product global B-spline surface interpolation on clamped uniform `[0, 1]` knots.
/// Example: `let res = rebuild_surface(&patch, 3, 3, 2, 2)?;`.
pub fn rebuild_surface(
    patch: &NurbsSurfacePatch,
    target_u_deg: usize,
    target_v_deg: usize,
    target_u_spans: usize,
    target_v_spans: usize,
) -> Result<SurfaceRebuildResult, String> {
    rebuild_surface_with_options(
        patch,
        target_u_deg,
        target_v_deg,
        target_u_spans,
        target_v_spans,
        true,
        None,
    )
}

/// Rebuild `patch` honoring `non_rational` (forces unit weights when true; preserves rational
/// weight field when false on rational inputs) and `max_deviation` (adaptive span refinement up to
/// 32 spans per direction when `Some(tol)` with `tol > 0`).
pub fn rebuild_surface_with_options(
    patch: &NurbsSurfacePatch,
    target_u_deg: usize,
    target_v_deg: usize,
    target_u_spans: usize,
    target_v_spans: usize,
    non_rational: bool,
    max_deviation: Option<f64>,
) -> Result<SurfaceRebuildResult, String> {
    if let Some(tol) = max_deviation
        && (!tol.is_finite() || tol < 0.0)
    {
        return Err(format!("max_deviation ({tol}) must be finite and >= 0"));
    }
    let mut u_spans = target_u_spans;
    let mut v_spans = target_v_spans;
    let mut result = rebuild_surface_once(
        patch,
        target_u_deg,
        target_v_deg,
        u_spans,
        v_spans,
        non_rational,
    )?;
    if let Some(tol) = max_deviation
        && tol > 0.0
    {
        for _ in 0..5 {
            if result.max_deviation <= tol || (u_spans >= 32 && v_spans >= 32) {
                break;
            }
            u_spans = (u_spans * 2).min(32);
            v_spans = (v_spans * 2).min(32);
            result = rebuild_surface_once(
                patch,
                target_u_deg,
                target_v_deg,
                u_spans,
                v_spans,
                non_rational,
            )?;
        }
    }
    Ok(result)
}

fn rebuild_surface_once(
    patch: &NurbsSurfacePatch,
    target_u_deg: usize,
    target_v_deg: usize,
    target_u_spans: usize,
    target_v_spans: usize,
    non_rational: bool,
) -> Result<SurfaceRebuildResult, String> {
    if !(MIN_DEGREE..=MAX_DEGREE).contains(&target_u_deg) {
        return Err(format!(
            "target_u_deg {target_u_deg} outside supported range {MIN_DEGREE}..={MAX_DEGREE}"
        ));
    }
    if !(MIN_DEGREE..=MAX_DEGREE).contains(&target_v_deg) {
        return Err(format!(
            "target_v_deg {target_v_deg} outside supported range {MIN_DEGREE}..={MAX_DEGREE}"
        ));
    }
    if target_u_spans == 0 || target_v_spans == 0 {
        return Err(format!(
            "target spans ({target_u_spans}, {target_v_spans}) must both be >= 1"
        ));
    }

    let nu = target_u_deg + target_u_spans;
    let nv = target_v_deg + target_v_spans;
    let u_knots = clamped_uniform_knots(nu, target_u_deg);
    let v_knots = clamped_uniform_knots(nv, target_v_deg);
    let u_params = greville_abscissae(nu, target_u_deg, &u_knots);
    let v_params = greville_abscissae(nv, target_v_deg, &v_knots);

    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();

    // Sample original surface at Greville grid mapped to the original domain.
    let mut samples = vec![vec![[0.0; 3]; nv]; nu];
    for (iu, &un) in u_params.iter().enumerate() {
        let u_orig = u0 + un * (u1 - u0);
        for (iv, &vn) in v_params.iter().enumerate() {
            let v_orig = v0 + vn * (v1 - v0);
            samples[iu][iv] = patch.eval(u_orig, v_orig);
        }
    }

    // Pass 1: solve along V for each U row.
    let mv = collocation_matrix(&v_params, target_v_deg, &v_knots);
    let mut inter = Vec::with_capacity(nu);
    for row in samples {
        inter.push(solve_linear_system_3d(mv.clone(), row)?);
    }

    // Pass 2: solve along U for each V column.
    let mu = collocation_matrix(&u_params, target_u_deg, &u_knots);
    let mut cv_grid = vec![vec![[0.0; 3]; nv]; nu];
    for iv in 0..nv {
        let col_rhs: Vec<[f64; 3]> = (0..nu).map(|iu| inter[iu][iv]).collect();
        let col_sol = solve_linear_system_3d(mu.clone(), col_rhs)?;
        for (iu, pt) in col_sol.into_iter().enumerate() {
            cv_grid[iu][iv] = pt;
        }
    }

    let weights = if !non_rational {
        patch.weights.as_ref().map(|orig_w| {
            let onu = orig_w.len();
            let onv = orig_w[0].len();
            (0..nu)
                .map(|iu| {
                    let fu = if nu > 1 {
                        iu as f64 / (nu - 1) as f64
                    } else {
                        0.0
                    };
                    let siu = ((fu * (onu - 1) as f64).round() as usize).min(onu - 1);
                    (0..nv)
                        .map(|iv| {
                            let fv = if nv > 1 {
                                iv as f64 / (nv - 1) as f64
                            } else {
                                0.0
                            };
                            let siv = ((fv * (onv - 1) as f64).round() as usize).min(onv - 1);
                            orig_w[siu][siv].max(1e-6)
                        })
                        .collect()
                })
                .collect()
        })
    } else {
        None
    };

    let rebuilt =
        NurbsSurfacePatch::new(target_u_deg, target_v_deg, u_knots, v_knots, cv_grid, weights)
            .map_err(|e| e.to_string())?;

    // Measure max Euclidean deviation on a dense check grid.
    let cu = (target_u_spans * 4 + 1).max(17);
    let cv = (target_v_spans * 4 + 1).max(17);
    let mut max_deviation = 0.0_f64;
    for iu in 0..cu {
        let un = iu as f64 / (cu - 1) as f64;
        let u_orig = u0 + un * (u1 - u0);
        for iv in 0..cv {
            let vn = iv as f64 / (cv - 1) as f64;
            let v_orig = v0 + vn * (v1 - v0);
            let d = vec3::dist(patch.eval(u_orig, v_orig), rebuilt.eval(un, vn));
            if d > max_deviation {
                max_deviation = d;
            }
        }
    }

    Ok(SurfaceRebuildResult {
        patch: rebuilt,
        max_deviation,
    })
}

/// Split `patch` cleanly into two exact sub-patches along an isoparm:
/// `u = param` when `is_u` is `true`, or `v = param` when `is_u` is `false`.
/// Preserves exact rational and non-rational geometry (`< 1e-12`).
/// Example: `let (left, right) = detach_surface(&patch, true, 0.5)?;`.
pub fn detach_surface(
    patch: &NurbsSurfacePatch,
    is_u: bool,
    param: f64,
) -> Result<(NurbsSurfacePatch, NurbsSurfacePatch), String> {
    let nu = patch.poles_u();
    let nv = patch.poles_v();
    let is_rational = patch.weights.is_some();

    if is_u {
        let mut left_cols = Vec::with_capacity(nv);
        let mut right_cols = Vec::with_capacity(nv);
        let mut left_u_knots = Vec::new();
        let mut right_u_knots = Vec::new();

        for iv in 0..nv {
            let col_cvs: Vec<[f64; 3]> = (0..nu).map(|iu| patch.cv_grid[iu][iv]).collect();
            let col_ws = patch
                .weights
                .as_ref()
                .map(|wg| (0..nu).map(|iu| wg[iu][iv]).collect());
            let curve = NurbsCurve3D::from_explicit(
                patch.u_degree,
                col_cvs,
                col_ws,
                patch.u_knots.clone(),
            )?;
            let (lc, rc) = detach_curve_at(&curve, param)?;
            if iv == 0 {
                left_u_knots = lc.knots.clone();
                right_u_knots = rc.knots.clone();
            }
            left_cols.push(lc);
            right_cols.push(rc);
        }

        let left_nu = left_cols[0].control_points.len();
        let right_nu = right_cols[0].control_points.len();
        let (left_grid, left_ws) = assemble_from_u_columns(&left_cols, left_nu, nv, is_rational);
        let (right_grid, right_ws) =
            assemble_from_u_columns(&right_cols, right_nu, nv, is_rational);

        let left = NurbsSurfacePatch::new(
            patch.u_degree,
            patch.v_degree,
            left_u_knots,
            patch.v_knots.clone(),
            left_grid,
            left_ws,
        )
        .map_err(|e| e.to_string())?;
        let right = NurbsSurfacePatch::new(
            patch.u_degree,
            patch.v_degree,
            right_u_knots,
            patch.v_knots.clone(),
            right_grid,
            right_ws,
        )
        .map_err(|e| e.to_string())?;
        Ok((left, right))
    } else {
        let mut left_grid = Vec::with_capacity(nu);
        let mut right_grid = Vec::with_capacity(nu);
        let mut left_ws = is_rational.then(|| Vec::with_capacity(nu));
        let mut right_ws = is_rational.then(|| Vec::with_capacity(nu));
        let mut left_v_knots = Vec::new();
        let mut right_v_knots = Vec::new();

        for iu in 0..nu {
            let row_cvs = patch.cv_grid[iu].clone();
            let row_ws = patch.weights.as_ref().map(|wg| wg[iu].clone());
            let curve = NurbsCurve3D::from_explicit(
                patch.v_degree,
                row_cvs,
                row_ws,
                patch.v_knots.clone(),
            )?;
            let (lc, rc) = detach_curve_at(&curve, param)?;
            if iu == 0 {
                left_v_knots = lc.knots.clone();
                right_v_knots = rc.knots.clone();
            }
            left_grid.push(lc.control_points);
            right_grid.push(rc.control_points);
            if let (Some(lw), Some(src)) = (left_ws.as_mut(), lc.weights) {
                lw.push(src);
            }
            if let (Some(rw), Some(src)) = (right_ws.as_mut(), rc.weights) {
                rw.push(src);
            }
        }

        let left = NurbsSurfacePatch::new(
            patch.u_degree,
            patch.v_degree,
            patch.u_knots.clone(),
            left_v_knots,
            left_grid,
            left_ws,
        )
        .map_err(|e| e.to_string())?;
        let right = NurbsSurfacePatch::new(
            patch.u_degree,
            patch.v_degree,
            patch.u_knots.clone(),
            right_v_knots,
            right_grid,
            right_ws,
        )
        .map_err(|e| e.to_string())?;
        Ok((left, right))
    }
}

/// Fair (smooth) `patch` using iterative discrete Laplacian relaxation on the CV net,
/// reducing oscillation / bending energy. When `lock_boundary` is `true`, all boundary
/// CVs remain strictly fixed; when `false`, boundary curves are smoothed while corners stay fixed.
/// Example: `let smooth = fair_surface(&noisy, 0.5, 10, true)?;`.
pub fn fair_surface(
    patch: &NurbsSurfacePatch,
    smoothing_factor: f64,
    iterations: usize,
    lock_boundary: bool,
) -> Result<NurbsSurfacePatch, String> {
    fair_surface_with_options(
        patch,
        smoothing_factor,
        iterations,
        lock_boundary,
        true,
        true,
        1.0,
    )
}

/// Fair (smooth) `patch` with per-direction `smooth_u` / `smooth_v` toggles and
/// `edge_influence` in `[0.0, 1.0]` (S28, #4254).
pub fn fair_surface_with_options(
    patch: &NurbsSurfacePatch,
    smoothing_factor: f64,
    iterations: usize,
    lock_boundary: bool,
    smooth_u: bool,
    smooth_v: bool,
    edge_influence: f64,
) -> Result<NurbsSurfacePatch, String> {
    if !smoothing_factor.is_finite() || !(0.0..=1.0).contains(&smoothing_factor) {
        return Err(format!(
            "smoothing_factor ({smoothing_factor}) must be finite and in [0.0, 1.0]"
        ));
    }
    if !edge_influence.is_finite() || !(0.0..=1.0).contains(&edge_influence) {
        return Err(format!(
            "edge_influence ({edge_influence}) must be finite and in [0.0, 1.0]"
        ));
    }
    if smoothing_factor == 0.0 || iterations == 0 || (!smooth_u && !smooth_v) {
        return Ok(patch.clone());
    }

    let nu = patch.poles_u();
    let nv = patch.poles_v();
    let mut cur = patch.cv_grid.clone();

    for _ in 0..iterations {
        let prev = cur.clone();
        for iu in 0..nu {
            let on_u_bdy = iu == 0 || iu == nu - 1;
            for iv in 0..nv {
                let on_v_bdy = iv == 0 || iv == nv - 1;
                if on_u_bdy && on_v_bdy {
                    continue;
                }
                if (on_u_bdy || on_v_bdy) && lock_boundary {
                    continue;
                }
                let (avg, eff_factor) = if on_u_bdy {
                    if !smooth_v {
                        continue;
                    }
                    (
                        vec3::scale(vec3::add(prev[iu][iv - 1], prev[iu][iv + 1]), 0.5),
                        smoothing_factor * edge_influence,
                    )
                } else if on_v_bdy {
                    if !smooth_u {
                        continue;
                    }
                    (
                        vec3::scale(vec3::add(prev[iu - 1][iv], prev[iu + 1][iv]), 0.5),
                        smoothing_factor * edge_influence,
                    )
                } else {
                    let avg = match (smooth_u, smooth_v) {
                        (true, true) => {
                            let su = vec3::add(prev[iu - 1][iv], prev[iu + 1][iv]);
                            let sv = vec3::add(prev[iu][iv - 1], prev[iu][iv + 1]);
                            vec3::scale(vec3::add(su, sv), 0.25)
                        }
                        (true, false) => {
                            vec3::scale(vec3::add(prev[iu - 1][iv], prev[iu + 1][iv]), 0.5)
                        }
                        (false, true) => {
                            vec3::scale(vec3::add(prev[iu][iv - 1], prev[iu][iv + 1]), 0.5)
                        }
                        (false, false) => continue,
                    };
                    let adj_bdy = iu == 1 || iu + 2 == nu || iv == 1 || iv + 2 == nv;
                    let factor = if adj_bdy {
                        smoothing_factor * edge_influence
                    } else {
                        smoothing_factor
                    };
                    (avg, factor)
                };
                cur[iu][iv] = vec3::lerp(prev[iu][iv], avg, eff_factor);
            }
        }
    }

    NurbsSurfacePatch::new(
        patch.u_degree,
        patch.v_degree,
        patch.u_knots.clone(),
        patch.v_knots.clone(),
        cur,
        patch.weights.clone(),
    )
    .map_err(|e| e.to_string())
}

/// Compute discrete second-difference bending energy of the surface CV net.
/// Lower values indicate a fairer, less oscillatory control hull.
/// Example: `assert!(surface_bending_energy(&faired) < surface_bending_energy(&noisy));`.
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

type GridAndWeights = (Vec<Vec<[f64; 3]>>, Option<Vec<Vec<f64>>>);

fn assemble_from_u_columns(
    cols: &[NurbsCurve3D],
    nu: usize,
    nv: usize,
    is_rational: bool,
) -> GridAndWeights {
    let mut grid = vec![vec![[0.0; 3]; nv]; nu];
    let mut ws = is_rational.then(|| vec![vec![1.0; nv]; nu]);
    for (iv, col) in cols.iter().enumerate() {
        for (iu, &p) in col.control_points.iter().enumerate() {
            grid[iu][iv] = p;
        }
        if let (Some(w_grid), Some(col_ws)) = (ws.as_mut(), col.weights.as_ref()) {
            for (iu, &w) in col_ws.iter().enumerate() {
                w_grid[iu][iv] = w;
            }
        }
    }
    (grid, ws)
}
