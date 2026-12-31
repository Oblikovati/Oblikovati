// SPDX-License-Identifier: GPL-2.0-only
//! Tensor-product NURBS surface rebuild, exact isoparm detaching, and Laplacian hull fairing
//! (Milestone M49 P2, #4254).

use super::curve_edit::{collocation_matrix, greville_abscissae};
use crate::surfacing::curves_math::{clamped_uniform_knots, solve_linear_system_3d};
use crate::surfacing::curves_validate::{MAX_DEGREE, MIN_DEGREE};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::vec3;
use serde::{Deserialize, Serialize};

const MIN_SPANS: usize = 1;
const MAX_SPANS: usize = 64;
const MIN_FAIR_ITERATIONS: usize = 1;
const MAX_FAIR_ITERATIONS: usize = 100;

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
    if let Some(tol) = max_deviation.filter(|t| !t.is_finite() || *t < 0.0) {
        return Err(format!("max_deviation ({tol}) must be finite and >= 0"));
    }
    let degs = (target_u_deg, target_v_deg);
    let spans = (target_u_spans, target_v_spans);
    let res = rebuild_surface_once(patch, degs, spans, non_rational)?;
    match max_deviation.filter(|&t| t > 0.0) {
        Some(tol) => refine_rebuild_spans(patch, degs, spans, non_rational, res, tol),
        None => Ok(res),
    }
}

fn refine_rebuild_spans(
    patch: &NurbsSurfacePatch,
    degs: (usize, usize),
    (mut u_spans, mut v_spans): (usize, usize),
    non_rational: bool,
    mut result: SurfaceRebuildResult,
    tol: f64,
) -> Result<SurfaceRebuildResult, String> {
    for _ in 0..5 {
        if result.max_deviation <= tol || (u_spans >= 32 && v_spans >= 32) {
            break;
        }
        (u_spans, v_spans) = ((u_spans * 2).min(32), (v_spans * 2).min(32));
        result = rebuild_surface_once(patch, degs, (u_spans, v_spans), non_rational)?;
    }
    Ok(result)
}

fn rebuild_surface_once(
    patch: &NurbsSurfacePatch,
    degs: (usize, usize),
    spans: (usize, usize),
    non_rational: bool,
) -> Result<SurfaceRebuildResult, String> {
    validate_rebuild_params(degs, spans)?;
    let rebuilt = build_rebuilt_patch(patch, degs, spans, non_rational)?;
    let max_deviation = measure_rebuild_deviation(patch, &rebuilt, spans);
    Ok(SurfaceRebuildResult {
        patch: rebuilt,
        max_deviation,
    })
}

fn build_rebuilt_patch(
    patch: &NurbsSurfacePatch,
    degs: (usize, usize),
    spans: (usize, usize),
    non_rational: bool,
) -> Result<NurbsSurfacePatch, String> {
    let (nu, nv) = (degs.0 + spans.0, degs.1 + spans.1);
    let uk = clamped_uniform_knots(nu, degs.0);
    let vk = clamped_uniform_knots(nv, degs.1);
    let up = greville_abscissae(nu, degs.0, &uk);
    let vp = greville_abscissae(nv, degs.1, &vk);
    let samples = sample_greville_grid(patch, &up, &vp);
    let cv_grid = solve_tensor_grid_3d((&up, &vp), degs, (&uk, &vk), samples)?;
    let w = resample_optional_weights(patch, (nu, nv), non_rational);
    NurbsSurfacePatch::new(degs.0, degs.1, uk, vk, cv_grid, w).map_err(|e| e.to_string())
}

fn resample_optional_weights(
    patch: &NurbsSurfacePatch,
    (nu, nv): (usize, usize),
    non_rational: bool,
) -> Option<Vec<Vec<f64>>> {
    (!non_rational)
        .then(|| {
            patch
                .weights
                .as_ref()
                .map(|w| resample_weight_grid(w, nu, nv))
        })
        .flatten()
}

fn validate_rebuild_params(
    (u_deg, v_deg): (usize, usize),
    (u_spans, v_spans): (usize, usize),
) -> Result<(), String> {
    for (label, deg) in [("target_u_deg", u_deg), ("target_v_deg", v_deg)] {
        if !(MIN_DEGREE..=MAX_DEGREE).contains(&deg) {
            return Err(format!(
                "{label} {deg} outside supported range {MIN_DEGREE}..={MAX_DEGREE}"
            ));
        }
    }
    if !(MIN_SPANS..=MAX_SPANS).contains(&u_spans) || !(MIN_SPANS..=MAX_SPANS).contains(&v_spans) {
        return Err(format!(
            "span count ({u_spans}, {v_spans}) must be between {MIN_SPANS} and {MAX_SPANS}"
        ));
    }
    Ok(())
}

fn sample_greville_grid(
    patch: &NurbsSurfacePatch,
    u_params: &[f64],
    v_params: &[f64],
) -> Vec<Vec<[f64; 3]>> {
    let ((u0, u1), (v0, v1)) = (patch.u_domain(), patch.v_domain());
    u_params
        .iter()
        .map(|&un| {
            let u_orig = u0 + un * (u1 - u0);
            v_params
                .iter()
                .map(|&vn| patch.eval(u_orig, v0 + vn * (v1 - v0)))
                .collect()
        })
        .collect()
}

fn solve_tensor_grid_3d(
    (up, vp): (&[f64], &[f64]),
    (u_deg, v_deg): (usize, usize),
    (uk, vk): (&[f64], &[f64]),
    samples: Vec<Vec<[f64; 3]>>,
) -> Result<Vec<Vec<[f64; 3]>>, String> {
    let mv = collocation_matrix(vp, v_deg, vk);
    let inter: Vec<_> = samples
        .into_iter()
        .map(|r| solve_linear_system_3d(mv.clone(), r))
        .collect::<Result<_, _>>()?;
    solve_u_columns(up, u_deg, uk, &inter)
}

fn solve_u_columns(
    up: &[f64],
    u_deg: usize,
    uk: &[f64],
    inter: &[Vec<[f64; 3]>],
) -> Result<Vec<Vec<[f64; 3]>>, String> {
    let (nu, nv) = (up.len(), inter[0].len());
    let mu = collocation_matrix(up, u_deg, uk);
    let mut cv_grid = vec![vec![[0.0; 3]; nv]; nu];
    for iv in 0..nv {
        let col: Vec<_> = (0..nu).map(|iu| inter[iu][iv]).collect();
        for (iu, pt) in solve_linear_system_3d(mu.clone(), col)?
            .into_iter()
            .enumerate()
        {
            cv_grid[iu][iv] = pt;
        }
    }
    Ok(cv_grid)
}

fn resample_weight_grid(orig_w: &[Vec<f64>], nu: usize, nv: usize) -> Vec<Vec<f64>> {
    let (onu, onv) = (orig_w.len(), orig_w[0].len());
    let idx = |i: usize, n: usize, on: usize| -> usize {
        ((if n > 1 {
            i as f64 / (n - 1) as f64
        } else {
            0.0
        } * (on - 1) as f64)
            .round() as usize)
            .min(on - 1)
    };
    let tol = crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    (0..nu)
        .map(|iu| {
            (0..nv)
                .map(|iv| orig_w[idx(iu, nu, onu)][idx(iv, nv, onv)].max(tol))
                .collect()
        })
        .collect()
}

fn measure_rebuild_deviation(
    orig: &NurbsSurfacePatch,
    rebuilt: &NurbsSurfacePatch,
    (u_spans, v_spans): (usize, usize),
) -> f64 {
    let ((u0, u1), (v0, v1)) = (orig.u_domain(), orig.v_domain());
    let (cu, cv) = ((u_spans * 4 + 1).max(17), (v_spans * 4 + 1).max(17));
    let mut max_dev = 0.0_f64;
    for iu in 0..cu {
        let un = iu as f64 / (cu - 1) as f64;
        for iv in 0..cv {
            let vn = iv as f64 / (cv - 1) as f64;
            let p = orig.eval(u0 + un * (u1 - u0), v0 + vn * (v1 - v0));
            max_dev = max_dev.max(vec3::dist(p, rebuilt.eval(un, vn)));
        }
    }
    max_dev
}

struct FairConfig {
    factor: f64,
    lock_boundary: bool,
    smooth_u: bool,
    smooth_v: bool,
    edge_influence: f64,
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
    validate_fair_options(smoothing_factor, iterations, edge_influence)?;
    if !smooth_u && !smooth_v {
        return Ok(patch.clone());
    }
    let dirs = (smooth_u, smooth_v);
    let cfg = FairConfig::new(smoothing_factor, lock_boundary, dirs, edge_influence);
    fair_surface_grid(patch, iterations, &cfg)
}

fn fair_surface_grid(
    patch: &NurbsSurfacePatch,
    iterations: usize,
    cfg: &FairConfig,
) -> Result<NurbsSurfacePatch, String> {
    let mut cur = patch.cv_grid.clone();
    for _ in 0..iterations {
        cur = fair_iteration(&cur, cfg);
    }
    let (uk, vk, w) = (
        patch.u_knots.clone(),
        patch.v_knots.clone(),
        patch.weights.clone(),
    );
    NurbsSurfacePatch::new(patch.u_degree, patch.v_degree, uk, vk, cur, w)
        .map_err(|e| e.to_string())
}

impl FairConfig {
    fn new(
        factor: f64,
        lock_boundary: bool,
        (smooth_u, smooth_v): (bool, bool),
        edge_influence: f64,
    ) -> Self {
        Self {
            factor,
            lock_boundary,
            smooth_u,
            smooth_v,
            edge_influence,
        }
    }
}

fn validate_fair_options(factor: f64, iters: usize, edge_inf: f64) -> Result<(), String> {
    if !factor.is_finite() || factor <= 0.0 || factor > 1.0 {
        return Err(format!(
            "smoothing_factor ({factor}) must be finite and in (0.0, 1.0]"
        ));
    }
    if !(MIN_FAIR_ITERATIONS..=MAX_FAIR_ITERATIONS).contains(&iters) {
        return Err(format!(
            "iterations ({iters}) must be between {MIN_FAIR_ITERATIONS} and {MAX_FAIR_ITERATIONS}"
        ));
    }
    if !edge_inf.is_finite() || !(0.0..=1.0).contains(&edge_inf) {
        return Err(format!(
            "edge_influence ({edge_inf}) must be finite and in [0.0, 1.0]"
        ));
    }
    Ok(())
}

fn fair_iteration(prev: &[Vec<[f64; 3]>], cfg: &FairConfig) -> Vec<Vec<[f64; 3]>> {
    let (nu, nv) = (prev.len(), prev[0].len());
    let mut next = prev.to_vec();
    for iu in 0..nu {
        for iv in 0..nv {
            if let Some((avg, eff)) = fair_cv_target(prev, (iu, iv), (nu, nv), cfg) {
                next[iu][iv] = vec3::lerp(prev[iu][iv], avg, eff);
            }
        }
    }
    next
}

fn fair_cv_target(
    prev: &[Vec<[f64; 3]>],
    (iu, iv): (usize, usize),
    (nu, nv): (usize, usize),
    cfg: &FairConfig,
) -> Option<([f64; 3], f64)> {
    let (on_u, on_v) = (iu == 0 || iu == nu - 1, iv == 0 || iv == nv - 1);
    if (on_u && on_v) || ((on_u || on_v) && cfg.lock_boundary) {
        return None;
    }
    let ef = cfg.factor * cfg.edge_influence;
    let avg = match (on_u, on_v) {
        (true, _) if cfg.smooth_v => vec3::lerp(prev[iu][iv - 1], prev[iu][iv + 1], 0.5),
        (_, true) if cfg.smooth_u => vec3::lerp(prev[iu - 1][iv], prev[iu + 1][iv], 0.5),
        (false, false) => return fair_interior_target(prev, (iu, iv), (nu, nv), cfg),
        _ => return None,
    };
    Some((avg, ef))
}

fn fair_interior_target(
    prev: &[Vec<[f64; 3]>],
    (iu, iv): (usize, usize),
    (nu, nv): (usize, usize),
    cfg: &FairConfig,
) -> Option<([f64; 3], f64)> {
    let u_mid = vec3::lerp(prev[iu - 1][iv], prev[iu + 1][iv], 0.5);
    let v_mid = vec3::lerp(prev[iu][iv - 1], prev[iu][iv + 1], 0.5);
    let avg = match (cfg.smooth_u, cfg.smooth_v) {
        (true, true) => vec3::lerp(u_mid, v_mid, 0.5),
        (true, false) => u_mid,
        (false, true) => v_mid,
        (false, false) => return None,
    };
    let adj = iu == 1 || iu + 2 == nu || iv == 1 || iv + 2 == nv;
    Some((avg, cfg.factor * if adj { cfg.edge_influence } else { 1.0 }))
}
