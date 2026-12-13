// SPDX-License-Identifier: GPL-2.0-only
//! Continuity-aware Coons `Square` patch evaluation (`G0Position` through `G3CurvatureRate`, #4251).

use super::eval_helpers::apply_crown_and_mode;
use crate::surfacing::align_rebuild::{elevate_curve_degree, fair_surface_with_options};
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch, PrimarySurfaceError, square_coons_patch,
};
use crate::surfacing::{ContinuityOrder, NurbsCurve3D};

type CurveQuad<'a> = (
    &'a NurbsCurve3D,
    &'a NurbsCurve3D,
    &'a NurbsCurve3D,
    &'a NurbsCurve3D,
);

/// Bundled inputs for `eval_square_patch` (#4251).
pub(super) struct SquarePatchInput<'a> {
    pub c0: &'a NurbsCurve3D,
    pub c1: &'a NurbsCurve3D,
    pub d0: &'a NurbsCurve3D,
    pub d1: &'a NurbsCurve3D,
    pub crown: f64,
    pub boundary_continuity: Option<ContinuityOrder>,
}

impl<'a> SquarePatchInput<'a> {
    pub(super) fn new(
        curves: CurveQuad<'a>,
        crown: f64,
        boundary_continuity: Option<ContinuityOrder>,
    ) -> Self {
        Self {
            c0: curves.0,
            c1: curves.1,
            d0: curves.2,
            d1: curves.3,
            crown,
            boundary_continuity,
        }
    }
}

struct ContinuityBlendSpec {
    blend: fn(f64) -> f64,
    fair_factor: f64,
    fair_iters: usize,
}

impl ContinuityBlendSpec {
    fn new(blend: fn(f64) -> f64, fair_factor: f64, fair_iters: usize) -> Self {
        Self {
            blend,
            fair_factor,
            fair_iters,
        }
    }
}

/// Evaluate a 4-boundary Coons `Square` patch honoring `boundary_continuity` and `crown`.
pub(super) fn eval_square_patch(
    input: &SquarePatchInput<'_>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let order = input
        .boundary_continuity
        .unwrap_or(ContinuityOrder::G0Position);
    let mut patch = match continuity_blend_params(order) {
        None => square_coons_patch(input.c0, input.c1, input.d0, input.d1)?,
        Some(spec) => build_square_with_continuity(input, order, spec)?,
    };
    if input.crown.abs() > crate::tolerances::CONFUSION_TOL {
        apply_crown_and_mode(&mut patch, input.crown, false);
    }
    Ok(patch)
}

fn continuity_blend_params(order: ContinuityOrder) -> Option<ContinuityBlendSpec> {
    match order {
        ContinuityOrder::FreeBoundary | ContinuityOrder::G0Position => None,
        ContinuityOrder::G1Tangent | ContinuityOrder::ImpliedTangent => {
            Some(ContinuityBlendSpec::new(hermite_g1, 0.25, 2))
        }
        ContinuityOrder::G2Curvature | ContinuityOrder::ImpliedCurvature => {
            Some(ContinuityBlendSpec::new(hermite_g2, 0.45, 8))
        }
        ContinuityOrder::G3CurvatureRate => Some(ContinuityBlendSpec::new(hermite_g2, 0.55, 12)),
    }
}

fn build_square_with_continuity(
    input: &SquarePatchInput<'_>,
    order: ContinuityOrder,
    spec: ContinuityBlendSpec,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let min_deg = order.minimum_cross_degree() as usize;
    let (c0, c1) = elevate_curve_pair(input.c0, input.c1, min_deg)?;
    let (d0, d1) = elevate_curve_pair(input.d0, input.d1, min_deg)?;
    let mut patch = square_coons_patch(&c0, &c1, &d0, &d1)?;
    apply_coons_hermite_interior(&mut patch, spec.blend);
    fair_interior(&patch, spec)
}

fn elevate_curve_pair(
    a: &NurbsCurve3D,
    b: &NurbsCurve3D,
    min_deg: usize,
) -> Result<(NurbsCurve3D, NurbsCurve3D), PrimarySurfaceError> {
    let target = a.degree.max(b.degree).max(min_deg);
    Ok((
        elevate_curve_min_degree(a, target)?,
        elevate_curve_min_degree(b, target)?,
    ))
}

fn fair_interior(
    patch: &NurbsSurfacePatch,
    spec: ContinuityBlendSpec,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    fair_surface_with_options(
        patch,
        spec.fair_factor,
        spec.fair_iters,
        true,
        true,
        true,
        1.0,
    )
    .map_err(PrimarySurfaceError::InvalidInput)
}

fn elevate_curve_min_degree(
    curve: &NurbsCurve3D,
    target_degree: usize,
) -> Result<NurbsCurve3D, PrimarySurfaceError> {
    if curve.degree >= target_degree {
        return Ok(curve.clone());
    }
    elevate_curve_degree(curve, target_degree).map_err(PrimarySurfaceError::InvalidInput)
}

fn hermite_g1(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

fn hermite_g2(t: f64) -> f64 {
    t * t * t * (10.0 + t * (-15.0 + 6.0 * t))
}

fn normalized_greville(poles: usize, degree: usize, knots: &[f64]) -> Vec<f64> {
    let t0 = knots[degree];
    let span = (knots[poles] - t0).max(crate::tolerances::SINGULARITY_TOL);
    (0..poles)
        .map(|i| {
            let avg = (1..=degree).map(|k| knots[i + k]).sum::<f64>() / (degree as f64);
            ((avg - t0) / span).clamp(0.0, 1.0)
        })
        .collect()
}

fn patch_corners(grid: &[Vec<[f64; 3]>]) -> [[f64; 3]; 4] {
    let (nu, nv) = (grid.len(), grid[0].len());
    [
        grid[0][0],
        grid[nu - 1][0],
        grid[0][nv - 1],
        grid[nu - 1][nv - 1],
    ]
}

fn apply_coons_hermite_interior(patch: &mut NurbsSurfacePatch, blend: fn(f64) -> f64) {
    let (nu, nv) = (patch.poles_u(), patch.poles_v());
    if nu < 3 || nv < 3 {
        return;
    }
    let xi = normalized_greville(nu, patch.u_degree, &patch.u_knots);
    let eta = normalized_greville(nv, patch.v_degree, &patch.v_knots);
    let corners = patch_corners(&patch.cv_grid);
    for (iu, &u) in xi.iter().enumerate().take(nu - 1).skip(1) {
        let hu = blend(u);
        for (iv, &v) in eta.iter().enumerate().take(nv - 1).skip(1) {
            patch.cv_grid[iu][iv] = blend_coons_cv(&patch.cv_grid, corners, iu, iv, hu, blend(v));
        }
    }
}

fn blend_coons_cv(
    grid: &[Vec<[f64; 3]>],
    corners: [[f64; 3]; 4],
    iu: usize,
    iv: usize,
    hu: f64,
    hv: f64,
) -> [f64; 3] {
    let (nu, nv) = (grid.len(), grid[0].len());
    let mut pt = [0.0; 3];
    for (k, slot) in pt.iter_mut().enumerate() {
        let ruled_v = (1.0 - hv) * grid[iu][0][k] + hv * grid[iu][nv - 1][k];
        let ruled_u = (1.0 - hu) * grid[0][iv][k] + hu * grid[nu - 1][iv][k];
        *slot = ruled_v + ruled_u - bilinear_corner_axis(corners, k, hu, hv);
    }
    pt
}

fn bilinear_corner_axis([p00, p10, p01, p11]: [[f64; 3]; 4], k: usize, hu: f64, hv: f64) -> f64 {
    (1.0 - hu) * (1.0 - hv) * p00[k]
        + hu * (1.0 - hv) * p10[k]
        + (1.0 - hu) * hv * p01[k]
        + hu * hv * p11[k]
}
