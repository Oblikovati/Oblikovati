// SPDX-License-Identifier: GPL-2.0-only
//! Patch transposition, U-reversal, and `AlongEdge` surface extension helpers (S21, #4253).

use super::TrimExtendError;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::vec3;

const TANGENT_EPS: f64 = 1e-12;

type WeightGrid = Vec<Vec<f64>>;
type AppendWeightsFn = fn(Option<&WeightGrid>, usize, usize) -> Option<WeightGrid>;

/// Extend along the interpolated direction of the two lateral boundary edges (`iv = 0` and `iv = nv - 1`).
pub(crate) fn extend_u_max_along_edge(
    patch: &NurbsSurfacePatch,
    distance: f64,
    edge_start: ([f64; 3], f64),
    edge_end: ([f64; 3], f64),
    append_weights: AppendWeightsFn,
    append_knots: fn(&[f64], usize, f64) -> Vec<f64>,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let d0 = norm_edge_dir(edge_start.0, "start")?;
    let d1 = norm_edge_dir(edge_end.0, "end")?;
    let du = distance / (0.5 * (edge_start.1 + edge_end.1)).max(TANGENT_EPS);
    let cv = append_along_edge_rows(patch, distance, d0, d1);
    let w = append_weights(patch.weights.as_ref(), patch.poles_u() - 1, patch.u_degree);
    let uk = append_knots(&patch.u_knots, patch.u_degree, du);
    let (ud, vd, vk) = (patch.u_degree, patch.v_degree, patch.v_knots.clone());
    Ok(NurbsSurfacePatch::new(ud, vd, uk, vk, cv, w)?)
}

fn norm_edge_dir(v: [f64; 3], label: &str) -> Result<[f64; 3], TrimExtendError> {
    vec3::normalize(v, TANGENT_EPS).ok_or_else(|| {
        TrimExtendError::GeometryError(format!(
            "degenerate {label} lateral edge tangent in alongEdge"
        ))
    })
}

fn append_along_edge_rows(
    patch: &NurbsSurfacePatch,
    distance: f64,
    dir0: [f64; 3],
    dir1: [f64; 3],
) -> Vec<Vec<[f64; 3]>> {
    let (nu, p) = (patch.poles_u(), patch.u_degree);
    let dirs = interp_edge_dirs(patch.poles_v(), dir0, dir1);
    let mut cv_grid = patch.cv_grid.clone();
    for k in 1..=p {
        let dk = distance * (k as f64 / p as f64);
        let row = patch.cv_grid[nu - 1]
            .iter()
            .zip(&dirs)
            .map(|(&b, &d)| vec3::add(b, vec3::scale(d, dk)))
            .collect();
        cv_grid.push(row);
    }
    cv_grid
}

fn interp_edge_dirs(nv: usize, dir0: [f64; 3], dir1: [f64; 3]) -> Vec<[f64; 3]> {
    (0..nv)
        .map(|iv| {
            let t = if nv > 1 {
                iv as f64 / (nv - 1) as f64
            } else {
                0.0
            };
            vec3::normalize(vec3::lerp(dir0, dir1, t), TANGENT_EPS).unwrap_or(dir0)
        })
        .collect()
}

/// Extend along a curved circular arc continuing from the boundary tangent (Section 5o).
/// When the boundary has non-zero curvature, sweeps along its osculating circle; on a flat
/// boundary, sweeps a circular arc of radius `max(distance * 1.5, 2.0)` toward the surface normal.
pub(crate) fn extend_u_max_circular(
    patch: &NurbsSurfacePatch,
    distance: f64,
    derivs: &[([f64; 3], [f64; 3])],
    append_weights: AppendWeightsFn,
    append_knots: fn(&[f64], usize, f64) -> Vec<f64>,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let (nu, nv, p) = (patch.poles_u(), patch.poles_v(), patch.u_degree);
    let sum_speed: f64 = derivs.iter().map(|(d1, _)| vec3::norm(*d1)).sum();
    let mut cv_grid = patch.cv_grid.clone();
    cv_grid.extend(build_circular_extra_rows(patch, distance, derivs)?);
    let weights = append_weights(patch.weights.as_ref(), nu - 1, p);
    let dt = distance / (sum_speed / nv as f64).max(TANGENT_EPS);
    rebuild_patch_u(patch, append_knots(&patch.u_knots, p, dt), cv_grid, weights)
}

fn build_circular_extra_rows(
    patch: &NurbsSurfacePatch,
    distance: f64,
    derivs: &[([f64; 3], [f64; 3])],
) -> Result<Vec<Vec<[f64; 3]>>, TrimExtendError> {
    let (nu, nv, p) = (patch.poles_u(), patch.poles_v(), patch.u_degree);
    let mut extra_rows = vec![vec![[0.0; 3]; nv]; p];
    for (iv, &deriv) in derivs.iter().enumerate() {
        let frame = circular_column_frame(patch, iv, deriv, distance)?;
        fill_circular_column(
            &mut extra_rows,
            iv,
            patch.cv_grid[nu - 1][iv],
            frame,
            distance,
        );
    }
    Ok(extra_rows)
}

fn fill_circular_column(
    extra_rows: &mut [Vec<[f64; 3]>],
    iv: usize,
    anchor: [f64; 3],
    (t_hat, radius, n_hat): ([f64; 3], f64, [f64; 3]),
    distance: f64,
) {
    let p = extra_rows.len() as f64;
    let theta = (distance / radius).clamp(1e-4, std::f64::consts::PI * 0.9);
    let center = vec3::add(anchor, vec3::scale(n_hat, radius));
    let r0 = vec3::scale(n_hat, -radius);
    for (k_idx, row) in extra_rows.iter_mut().enumerate() {
        let (s, c) = (theta * ((k_idx + 1) as f64 / p)).sin_cos();
        row[iv] = vec3::add(
            center,
            vec3::add(vec3::scale(r0, c), vec3::scale(t_hat, radius * s)),
        );
    }
}

fn circular_column_frame(
    patch: &NurbsSurfacePatch,
    iv: usize,
    (d1, d2): ([f64; 3], [f64; 3]),
    distance: f64,
) -> Result<([f64; 3], f64, [f64; 3]), TrimExtendError> {
    let speed = vec3::norm(d1).max(TANGENT_EPS);
    let t_hat = circular_boundary_tangent(d1, iv)?;
    let d2_perp = vec3::sub(d2, vec3::scale(t_hat, vec3::dot(d2, t_hat)));
    let kappa = vec3::norm(d2_perp) / (speed * speed);
    if kappa > crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        let n = vec3::normalize(d2_perp, TANGENT_EPS).unwrap_or([0.0, 0.0, 1.0]);
        return Ok((t_hat, 1.0 / kappa, n));
    }
    Ok((
        t_hat,
        (distance * 1.5).max(2.0),
        fallback_circular_normal(patch, iv, t_hat),
    ))
}

fn circular_boundary_tangent(d1: [f64; 3], iv: usize) -> Result<[f64; 3], TrimExtendError> {
    vec3::normalize(d1, TANGENT_EPS).ok_or_else(|| {
        TrimExtendError::GeometryError(format!(
            "degenerate boundary tangent at column {iv} during circular extend"
        ))
    })
}

fn fallback_circular_normal(patch: &NurbsSurfacePatch, iv: usize, t_hat: [f64; 3]) -> [f64; 3] {
    let nv = patch.poles_v();
    let (_, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let v = if nv > 1 {
        v0 + (iv as f64 / (nv - 1) as f64) * (v1 - v0)
    } else {
        0.5 * (v0 + v1)
    };
    let n = patch.normal(u1, v).unwrap_or([0.0, 0.0, 1.0]);
    let n_ortho = vec3::sub(n, vec3::scale(t_hat, vec3::dot(n, t_hat)));
    vec3::normalize(n_ortho, TANGENT_EPS).unwrap_or([0.0, 0.0, 1.0])
}

pub(crate) fn transpose_patch(
    patch: &NurbsSurfacePatch,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let (nu, nv) = (patch.poles_u(), patch.poles_v());
    let cv_grid = transpose_grid(&patch.cv_grid, nu, nv);
    let weights = patch.weights.as_ref().map(|w| transpose_grid(w, nu, nv));
    Ok(NurbsSurfacePatch::new(
        patch.v_degree,
        patch.u_degree,
        patch.v_knots.clone(),
        patch.u_knots.clone(),
        cv_grid,
        weights,
    )?)
}

fn transpose_grid<T: Copy>(grid: &[Vec<T>], nu: usize, nv: usize) -> Vec<Vec<T>> {
    (0..nv)
        .map(|iv| (0..nu).map(|iu| grid[iu][iv]).collect())
        .collect()
}

pub(crate) fn reverse_u_preserving_domain(
    patch: &NurbsSurfacePatch,
    reflect_sum: f64,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let cv_grid: Vec<_> = patch.cv_grid.iter().rev().cloned().collect();
    let weights = patch
        .weights
        .as_ref()
        .map(|w| w.iter().rev().cloned().collect());
    let u_knots: Vec<f64> = patch
        .u_knots
        .iter()
        .rev()
        .map(|&k| reflect_sum - k)
        .collect();
    rebuild_patch_u(patch, u_knots, cv_grid, weights)
}

fn rebuild_patch_u(
    patch: &NurbsSurfacePatch,
    u_knots: Vec<f64>,
    cv_grid: Vec<Vec<[f64; 3]>>,
    weights: Option<Vec<Vec<f64>>>,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    Ok(NurbsSurfacePatch::new(
        patch.u_degree,
        patch.v_degree,
        u_knots,
        patch.v_knots.clone(),
        cv_grid,
        weights,
    )?)
}
