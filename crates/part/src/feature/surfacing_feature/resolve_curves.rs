// SPDX-License-Identifier: GPL-2.0-only
//! Associative recompute helpers for `SurfacingOperation::Curve3D` edits
//! (`blendCurve`, `rebuildCurve`, `fairCurve`, `planarizeCurve`, `reverseCurve`, `sectionCurve`)
//! (#4250, #4254).

use super::inputs::{resolve_surface_body_ref_before, resolve_work_plane_ref};
use super::resolve::ResolveCtx;
use super::{CurveEditRecipe, SurfacingCurveKind};
use crate::surfacing::align_rebuild::{fair_curve_with_tangent_lock, rebuild_curve};
use crate::surfacing::blend_curve::{BlendBetweenCurvesOptions, build_blend_between_curves};
use crate::surfacing::curve_tools::{planarize_curve, reverse_curve};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::trim_extend::surface_plane_section_curve;

/// Recompute a dependent `SurfacingOperation::Curve3D` from its live upstream parent geometry
/// and persisted [`CurveEditRecipe`].
pub(super) fn refresh_curve3d(
    kind: SurfacingCurveKind,
    curve: &mut NurbsCurve3D,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    match kind {
        SurfacingCurveKind::SectionCurve => refresh_section_curve(curve, ctx),
        SurfacingCurveKind::ReverseCurve => refresh_reversed_curve(curve, ctx),
        SurfacingCurveKind::BlendCurve => refresh_blend_curve(curve, ctx),
        SurfacingCurveKind::RebuildCurve => refresh_rebuilt_curve(curve, ctx),
        SurfacingCurveKind::FairCurve => refresh_faired_curve(curve, ctx),
        SurfacingCurveKind::PlanarizeCurve => refresh_planarized_curve(curve, ctx),
        // CvCurve and EditPointCurve store optional endpoint-snap targets in `sketch_curve_refs`,
        // not a replacement parent curve, so only KeypointCurve refreshes directly from `first_curve`.
        SurfacingCurveKind::KeypointCurve => refresh_direct_curve(curve, ctx),
        _ => Ok(()),
    }
}

fn refresh_direct_curve(curve: &mut NurbsCurve3D, ctx: &ResolveCtx<'_>) -> Result<(), String> {
    if let Some(c) = ctx.first_curve()? {
        *curve = c;
    }
    Ok(())
}

fn refresh_reversed_curve(curve: &mut NurbsCurve3D, ctx: &ResolveCtx<'_>) -> Result<(), String> {
    let Some(parent) = ctx.first_curve()? else {
        return Ok(());
    };
    *curve = reverse_curve(&parent);
    Ok(())
}

fn refresh_blend_curve(curve: &mut NurbsCurve3D, ctx: &ResolveCtx<'_>) -> Result<(), String> {
    let parents = ctx.resolve_curves()?;
    if parents.len() < 2 {
        return Ok(());
    }
    let options = match ctx.curve_edit_recipe {
        Some(CurveEditRecipe::Blend { options }) => *options,
        _ => BlendBetweenCurvesOptions::default(),
    };
    let built = build_blend_between_curves(&parents[0], &parents[1], &options)?;
    *curve = built.curve;
    Ok(())
}

fn refresh_rebuilt_curve(curve: &mut NurbsCurve3D, ctx: &ResolveCtx<'_>) -> Result<(), String> {
    let Some(parent) = ctx.first_curve()? else {
        return Ok(());
    };
    let Some(CurveEditRecipe::Rebuild { degree, spans }) = ctx.curve_edit_recipe else {
        return Ok(());
    };
    let rebuilt = rebuild_curve(&parent, *degree, *spans)?;
    *curve = rebuilt.curve;
    Ok(())
}

fn refresh_faired_curve(curve: &mut NurbsCurve3D, ctx: &ResolveCtx<'_>) -> Result<(), String> {
    let Some(parent) = ctx.first_curve()? else {
        return Ok(());
    };
    let Some(CurveEditRecipe::Fair {
        smoothing_factor,
        iterations,
        lock_end_tangents,
    }) = ctx.curve_edit_recipe
    else {
        return Ok(());
    };
    *curve =
        fair_curve_with_tangent_lock(&parent, *smoothing_factor, *iterations, *lock_end_tangents)?;
    Ok(())
}

fn refresh_planarized_curve(curve: &mut NurbsCurve3D, ctx: &ResolveCtx<'_>) -> Result<(), String> {
    let Some(parent) = ctx.first_curve()? else {
        return Ok(());
    };
    let Some(CurveEditRecipe::Planarize {
        plane_origin,
        plane_normal,
    }) = ctx.curve_edit_recipe
    else {
        return Ok(());
    };
    *curve = planarize_curve(&parent, *plane_origin, *plane_normal)?;
    Ok(())
}

fn refresh_section_curve(curve: &mut NurbsCurve3D, ctx: &ResolveCtx<'_>) -> Result<(), String> {
    let Some(surf_ref) = ctx.first_surf_ref() else {
        return Ok(());
    };
    let Some((origin, normal, degree, samples)) = resolve_section_plane(curve, ctx)? else {
        return Ok(());
    };
    let (patch, _) = resolve_surface_body_ref_before(ctx.snapshot, surf_ref, ctx.self_id)?;
    *curve = surface_plane_section_curve(&patch, origin, normal, degree, samples)
        .map_err(|e| e.to_string())?;
    Ok(())
}

type SectionPlaneSpec = ([f64; 3], [f64; 3], usize, usize);

fn resolve_section_plane(
    curve: &NurbsCurve3D,
    ctx: &ResolveCtx<'_>,
) -> Result<Option<SectionPlaneSpec>, String> {
    if let Some(wp_ref) = ctx.work_plane_ref() {
        let (origin, normal) = resolve_work_plane_ref(ctx.snapshot, wp_ref)?;
        return Ok(Some((origin, normal, curve.degree.max(1), 25)));
    }
    let Some(CurveEditRecipe::Section {
        plane_origin,
        plane_normal,
        degree,
        samples,
    }) = ctx.curve_edit_recipe
    else {
        return Ok(None);
    };
    Ok(Some((*plane_origin, *plane_normal, *degree, *samples)))
}
