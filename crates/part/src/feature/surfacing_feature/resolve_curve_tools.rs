// SPDX-License-Identifier: GPL-2.0-only
//! Make an offset, a trim, a fillet, or a projection again from the curves and the surface that it uses.
use super::{
    CurveEditRecipe,
    inputs::{resolve_surface_body_ref_before, resolve_work_plane_ref},
    resolve::ResolveCtx,
};
use crate::surfacing::{
    align_rebuild::offset_curve_planar,
    curve_tools::{
        CurveFilletResult, combine_projections, conic_fillet, curve_fillet, fit_through,
        offset_without_loops, require_fillet_plane, tangent_line, trim_curve_at_crossing,
    },
    curves::NurbsCurve3D,
    primary_surfaces::NurbsSurfacePatch,
    trim_extend::{CurveOnSurface2D, offset_curve_on_surface, project_curve_onto_surface},
};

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
    if let (Some(source), Some(recipe)) = (ctx.first_curve()?, ctx.curve_edit_recipe)
        && let CurveEditRecipe::Offset {
            distance,
            cut_loops,
        } = recipe
        && let Some(offset) = offset_source(&source, *distance, *cut_loops, ctx)?
    {
        *curve = offset;
    }
    Ok(())
}

/// The offset on the selected surface, or in the selected plane.
fn offset_source(
    source: &NurbsCurve3D,
    distance: f64,
    cut_loops: bool,
    ctx: &ResolveCtx<'_>,
) -> Result<Option<NurbsCurve3D>, String> {
    if let Some(surface) = ctx.refs.body_refs.first() {
        let (patch, _) = resolve_surface_body_ref_before(ctx.snapshot, surface, ctx.self_id)?;
        return offset_curve_on_surface(source, &patch, distance).map(Some);
    }
    let Some(plane) = ctx.work_plane_ref() else {
        return Ok(None);
    };
    let (_, normal) = resolve_work_plane_ref(ctx.snapshot, plane)?;
    offset_in_plane(source, normal, distance, cut_loops).map(Some)
}

fn offset_in_plane(
    source: &NurbsCurve3D,
    normal: [f64; 3],
    distance: f64,
    cut_loops: bool,
) -> Result<NurbsCurve3D, String> {
    match cut_loops {
        true => offset_without_loops(source, normal, distance),
        false => offset_curve_planar(source, normal, distance),
    }
}

/// Trim the first source at its crossing with the second one.
pub(super) fn refresh_trimmed_curve(
    curve: &mut NurbsCurve3D,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let Some(CurveEditRecipe::Trim { keep_end }) = ctx.curve_edit_recipe else {
        return Ok(());
    };
    let sources = ctx.resolve_curves()?;
    let [source, cutter] = sources.as_slice() else {
        return Err(format!(
            "curve trim has {} curves: expected 2",
            sources.len()
        ));
    };
    *curve = trim_curve_at_crossing(source, cutter, *keep_end)?;
    Ok(())
}

/// Make the curve of two views, or the line that touches two curves.
pub(super) fn refresh_combined_curve(
    curve: &mut NurbsCurve3D,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let sources = ctx.resolve_curves()?;
    let [first, second] = sources.as_slice() else {
        let count = sources.len();
        return Err(format!("curve of two curves has {count}: expected 2"));
    };
    match ctx.curve_edit_recipe {
        Some(CurveEditRecipe::Combine { directions }) => {
            *curve = combine_projections([first, second], *directions)?;
        }
        Some(CurveEditRecipe::TangentLine { solution }) => {
            *curve = tangent_line(first, second, *solution)?;
        }
        _ => {}
    }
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

/// Fit a space curve through points of the surface, until it stays on the surface.
fn curve_in_space(
    on_surface: &CurveOnSurface2D,
    patch: &NurbsSurfacePatch,
) -> Result<NurbsCurve3D, String> {
    let (start, end) = on_surface.domain();
    fit_through(|r| {
        let [u, v] = on_surface.eval(start + r * (end - start));
        Ok(patch.eval(u, v))
    })
}
