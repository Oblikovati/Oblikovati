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
    edge_dir_start: ([f64; 3], f64),
    edge_dir_end: ([f64; 3], f64),
    append_weights: AppendWeightsFn,
    append_knots: fn(&[f64], usize, f64) -> Vec<f64>,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let nu = patch.poles_u();
    let nv = patch.poles_v();
    let p = patch.u_degree;
    let dir0 = vec3::normalize(edge_dir_start.0, TANGENT_EPS).ok_or_else(|| {
        TrimExtendError::GeometryError("degenerate start lateral edge tangent in alongEdge".into())
    })?;
    let dir1 = vec3::normalize(edge_dir_end.0, TANGENT_EPS).ok_or_else(|| {
        TrimExtendError::GeometryError("degenerate end lateral edge tangent in alongEdge".into())
    })?;
    let avg_speed = (0.5 * (edge_dir_start.1 + edge_dir_end.1)).max(TANGENT_EPS);
    let du_ext = distance / avg_speed;

    let mut cv_grid = patch.cv_grid.clone();
    for k in 1..=p {
        let frac = (k as f64) / (p as f64);
        let mut row = Vec::with_capacity(nv);
        for iv in 0..nv {
            let t = if nv > 1 {
                (iv as f64) / ((nv - 1) as f64)
            } else {
                0.0
            };
            let interp = vec3::lerp(dir0, dir1, t);
            let dir = vec3::normalize(interp, TANGENT_EPS).unwrap_or(dir0);
            let base = patch.cv_grid[nu - 1][iv];
            row.push(vec3::add(base, vec3::scale(dir, distance * frac)));
        }
        cv_grid.push(row);
    }

    let weights = append_weights(patch.weights.as_ref(), nu - 1, p);
    let u_knots = append_knots(&patch.u_knots, p, du_ext);
    Ok(NurbsSurfacePatch::new(
        p,
        patch.v_degree,
        u_knots,
        patch.v_knots.clone(),
        cv_grid,
        weights,
    )?)
}

pub(crate) fn transpose_patch(
    patch: &NurbsSurfacePatch,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let (nu, nv) = (patch.poles_u(), patch.poles_v());
    let cv_grid: Vec<Vec<[f64; 3]>> = (0..nv)
        .map(|iv| (0..nu).map(|iu| patch.cv_grid[iu][iv]).collect())
        .collect();
    let weights = patch.weights.as_ref().map(|w| {
        (0..nv)
            .map(|iv| (0..nu).map(|iu| w[iu][iv]).collect())
            .collect()
    });
    Ok(NurbsSurfacePatch::new(
        patch.v_degree,
        patch.u_degree,
        patch.v_knots.clone(),
        patch.u_knots.clone(),
        cv_grid,
        weights,
    )?)
}

pub(crate) fn reverse_u_preserving_domain(
    patch: &NurbsSurfacePatch,
    reflect_sum: f64,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let cv_grid: Vec<Vec<[f64; 3]>> = patch.cv_grid.iter().rev().cloned().collect();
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
    Ok(NurbsSurfacePatch::new(
        patch.u_degree,
        patch.v_degree,
        u_knots,
        patch.v_knots.clone(),
        cv_grid,
        weights,
    )?)
}
