// SPDX-License-Identifier: GPL-2.0-only
//! Make an offset, a fillet, or a projection again from the curves and the surface that it uses.
use super::{
    CurveEditRecipe,
    inputs::{resolve_surface_body_ref_before, resolve_work_plane_ref},
    resolve::ResolveCtx,
};
use crate::{
    surfacing::{
        KnotSpacing,
        align_rebuild::offset_curve_planar,
        curve_tools::{CurveFilletResult, conic_fillet, curve_fillet, require_fillet_plane},
        curves::NurbsCurve3D,
        primary_surfaces::NurbsSurfacePatch,
        trim_extend::{CurveOnSurface2D, project_curve_onto_surface},
    },
    vec3,
};

/// The sample counts of a projected curve, from coarse to fine.
const SAMPLES: [usize; 4] = [17, 33, 65, 129];
// The largest distance between a projected curve and its surface, in cm.
const PROJECTION_FIT_TOL: f64 = 1e-4; // tol:approx

/// The origin and the normal of the work plane of the feature, or else the given plane.
pub(super) fn live_plane<T>(
    ctx: &ResolveCtx<'_>,
    given: T,
    of_plane: impl FnOnce([f64; 3], [f64; 3]) -> T,
) -> Result<T, String> {
    match ctx.work_plane_ref() {
        Some(plane) => {
            let (origin, normal) = resolve_work_plane_ref(ctx.snapshot, plane)?;
            Ok(of_plane(origin, normal))
        }
        None => Ok(given),
    }
}

pub(super) fn refresh_offset_curve(
    curve: &mut NurbsCurve3D,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let (Some(source), Some(plane), Some(CurveEditRecipe::Offset { distance })) = (
        ctx.first_curve()?,
        ctx.work_plane_ref(),
        ctx.curve_edit_recipe,
    ) else {
        return Ok(());
    };
    let (_, normal) = resolve_work_plane_ref(ctx.snapshot, plane)?;
    *curve = offset_curve_planar(&source, normal, *distance)?;
    Ok(())
}

pub(super) fn refresh_curve_fillet(
    curve: &mut NurbsCurve3D,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let Some(recipe @ CurveEditRecipe::Fillet { .. }) = ctx.curve_edit_recipe else {
        return Ok(());
    };
    *curve = round_curves(ctx.resolve_curves()?, recipe)?.fillet_arc;
    Ok(())
}

/// Make the round of a fillet recipe between its two sources.
pub(super) fn round_curves(
    sources: Vec<NurbsCurve3D>,
    recipe: &CurveEditRecipe,
) -> Result<CurveFilletResult, String> {
    let CurveEditRecipe::Fillet {
        radius,
        trim,
        form_factor,
        plane_normal,
    } = recipe
    else {
        return Err(format!("{recipe:?}: expected a curve fillet"));
    };
    let [a, b] = fillet_sources(sources)?;
    plane_normal.map_or(Ok(()), |normal| require_fillet_plane(&a, &b, normal))?;
    match form_factor {
        Some(factor) => conic_fillet((&a, &b), *radius, *factor, *trim),
        None => curve_fillet(&a, &b, *radius, *trim),
    }
}

fn fillet_sources(sources: Vec<NurbsCurve3D>) -> Result<[NurbsCurve3D; 2], String> {
    let count = sources.len();
    let pair = sources.try_into();
    pair.map_err(|_| format!("curve fillet has {count} curves: expected 2"))
}

pub(super) fn refresh_projected_curve(
    curve: &mut NurbsCurve3D,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let (Some(source), Some(surface), Some(CurveEditRecipe::Project { direction })) = (
        ctx.first_curve()?,
        ctx.first_surf_ref(),
        ctx.curve_edit_recipe,
    ) else {
        return Ok(());
    };
    let (patch, _) = resolve_surface_body_ref_before(ctx.snapshot, surface, ctx.self_id)?;
    let direction = live_plane(ctx, *direction, |_, normal| Some(normal))?;
    let on_surface = project_curve_onto_surface(&source, &patch, direction);
    let on_surface = on_surface.map_err(|cause| cause.to_string())?;
    *curve = curve_in_space(&on_surface, &patch)?;
    Ok(())
}

/// Fit a space curve through points of the surface, with more points until it stays on the surface.
fn curve_in_space(
    on_surface: &CurveOnSurface2D,
    patch: &NurbsSurfacePatch,
) -> Result<NurbsCurve3D, String> {
    let (start, end) = on_surface.domain();
    let at = |r: f64| surface_point(on_surface, patch, start + r * (end - start));
    let mut distance = f64::INFINITY;
    for count in SAMPLES {
        let (fitted, gap) = fit_curve_samples(count, &at)?;
        if gap <= PROJECTION_FIT_TOL {
            return Ok(fitted);
        }
        distance = gap;
    }
    Err(format!(
        "projected curve is {distance:e} cm away from surface (tol {PROJECTION_FIT_TOL:e})"
    ))
}

fn surface_point(on_surface: &CurveOnSurface2D, patch: &NurbsSurfacePatch, t: f64) -> [f64; 3] {
    let [u, v] = on_surface.eval(t);
    patch.eval(u, v)
}

fn fit_curve_samples(
    count: usize,
    at: &impl Fn(f64) -> [f64; 3],
) -> Result<(NurbsCurve3D, f64), String> {
    let points: Vec<_> = evenly(count).map(at).collect();
    let fitted = NurbsCurve3D::interpolate_edit_points_with_options(
        3,
        &points,
        KnotSpacing::Uniform,
        false,
    )?;
    let (first, last) = fitted.domain();
    // Uniform parameters: the same ratio gives the same point on both curves.
    let gap = |r| vec3::dist(fitted.eval(first + r * (last - first)), at(r));
    let max_gap = evenly(4 * count).map(gap).fold(0.0, f64::max);
    Ok((fitted, max_gap))
}

fn evenly(count: usize) -> impl Iterator<Item = f64> {
    (0..count).map(move |step| step as f64 / (count - 1) as f64)
}
