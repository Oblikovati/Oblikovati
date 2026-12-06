// SPDX-License-Identifier: GPL-2.0-only
//! Structured feedback reports for `fairSurface` and `rebuildSurface` (Gap 28, #4254).

use super::surface_rebuild::{fair_surface_with_options, rebuild_surface_with_options};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::vec3;
use serde::{Deserialize, Serialize};

/// Structured feedback report returned for `fairSurface` operations (Gap 28, #4254).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FairSurfaceReport {
    /// Maximum Euclidean displacement of any control point between input and faired patches (`cm`).
    pub max_cv_delta: f64,
    /// Maximum Euclidean surface point deviation between input and faired patches (`cm`).
    pub max_deviation: f64,
    /// Number of Laplacian relaxation iterations executed.
    pub iterations: usize,
    /// Smoothing factor applied per iteration in `(0, 1]`.
    pub smoothing_factor: f64,
}

/// Structured feedback report returned for `rebuildSurface` operations (Gap 28, #4254).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RebuildSurfaceReport {
    /// Maximum Euclidean deviation between original and rebuilt surfaces (`cm`).
    pub max_deviation: f64,
    /// Resulting U span count of the rebuilt patch.
    pub u_spans: usize,
    /// Resulting V span count of the rebuilt patch.
    pub v_spans: usize,
    /// Resulting U degree of the rebuilt patch.
    pub u_degree: usize,
    /// Resulting V degree of the rebuilt patch.
    pub v_degree: usize,
}

/// Compute a [`FairSurfaceReport`] comparing `original` and `faired` patches.
pub fn compute_fair_surface_report(
    original: &NurbsSurfacePatch,
    faired: &NurbsSurfacePatch,
    iterations: usize,
    smoothing_factor: f64,
) -> FairSurfaceReport {
    let nu = original.poles_u().min(faired.poles_u());
    let nv = original.poles_v().min(faired.poles_v());
    let mut max_cv_delta = 0.0_f64;
    for iu in 0..nu {
        for iv in 0..nv {
            let d = vec3::dist(original.cv_grid[iu][iv], faired.cv_grid[iu][iv]);
            if d > max_cv_delta {
                max_cv_delta = d;
            }
        }
    }

    let (u0_a, u1_a) = original.u_domain();
    let (v0_a, v1_a) = original.v_domain();
    let (u0_b, u1_b) = faired.u_domain();
    let (v0_b, v1_b) = faired.v_domain();
    let samples = 17usize;
    let mut max_deviation = 0.0_f64;
    for iu in 0..samples {
        let su = iu as f64 / (samples - 1) as f64;
        let ua = u0_a + su * (u1_a - u0_a);
        let ub = u0_b + su * (u1_b - u0_b);
        for iv in 0..samples {
            let sv = iv as f64 / (samples - 1) as f64;
            let va = v0_a + sv * (v1_a - v0_a);
            let vb = v0_b + sv * (v1_b - v0_b);
            let d = vec3::dist(original.eval(ua, va), faired.eval(ub, vb));
            if d > max_deviation {
                max_deviation = d;
            }
        }
    }

    FairSurfaceReport {
        max_cv_delta,
        max_deviation,
        iterations,
        smoothing_factor,
    }
}

/// Fair `patch` with options and return both the faired patch and its [`FairSurfaceReport`].
pub fn fair_surface_with_report(
    patch: &NurbsSurfacePatch,
    smoothing_factor: f64,
    iterations: usize,
    lock_boundary: bool,
    smooth_u: bool,
    smooth_v: bool,
    edge_influence: f64,
) -> Result<(NurbsSurfacePatch, FairSurfaceReport), String> {
    let faired = fair_surface_with_options(
        patch,
        smoothing_factor,
        iterations,
        lock_boundary,
        smooth_u,
        smooth_v,
        edge_influence,
    )?;
    let report = compute_fair_surface_report(patch, &faired, iterations, smoothing_factor);
    Ok((faired, report))
}

/// Rebuild `patch` with options and return both the rebuilt patch and its [`RebuildSurfaceReport`].
pub fn rebuild_surface_with_report(
    patch: &NurbsSurfacePatch,
    target_u_deg: usize,
    target_v_deg: usize,
    target_u_spans: usize,
    target_v_spans: usize,
    non_rational: bool,
    max_deviation: Option<f64>,
) -> Result<(NurbsSurfacePatch, RebuildSurfaceReport), String> {
    let res = rebuild_surface_with_options(
        patch,
        target_u_deg,
        target_v_deg,
        target_u_spans,
        target_v_spans,
        non_rational,
        max_deviation,
    )?;
    let u_spans = res.patch.poles_u().saturating_sub(res.patch.u_degree);
    let v_spans = res.patch.poles_v().saturating_sub(res.patch.v_degree);
    let report = RebuildSurfaceReport {
        max_deviation: res.max_deviation,
        u_spans,
        v_spans,
        u_degree: res.patch.u_degree,
        v_degree: res.patch.v_degree,
    };
    Ok((res.patch, report))
}
