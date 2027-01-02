// SPDX-License-Identifier: GPL-2.0-only
//! Associative recompute helpers for `SurfacingOperation::Curve3D` edits
//! (`cvCurve`, `editPointCurve`, `blendCurve`, `rebuildCurve`, `fairCurve`,
//! `planarizeCurve`, `reverseCurve`, `sectionCurve`) (#4250, #4254).

use super::curve_edit_recipe::refresh_reshaped_curve;
use super::inputs::{
    resolve_curve_ref_before, resolve_surface_body_ref_before, resolve_work_plane_ref,
};
use super::resolve::ResolveCtx;
use super::resolve_curve_tools::{
    live_plane, refresh_combined_curve, refresh_curve_fillet, refresh_offset_curve,
    refresh_projected_curve, refresh_trimmed_curve,
};
use super::{CurveEditRecipe, CurveSnapAt, CurveSnapRecipe, SurfacingCurveKind};
use crate::surfacing::align_rebuild::{fair_curve_with_tangent_lock, rebuild_curve, refit_curve};
use crate::surfacing::blend_curve::{
    BlendBetweenCurvesOptions, CurveEnd, build_blend_between_curves,
};
use crate::surfacing::curve_tools::{planarize_curve, planarize_with_locked_ends, reverse_curve};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::curves_options::{
    CurveSnapConstraint, EditPointInterpRequest, build_cv_base_curve_opts,
    extract_snap_endpoint_state, pin_endpoint_points,
};
use crate::surfacing::trim_extend::surface_plane_section_curve;

impl ResolveCtx<'_> {
    pub(super) fn curve_at(&self, idx: usize) -> Result<Option<NurbsCurve3D>, String> {
        let Some(geom_ref) = self.refs.sketch_curve_refs.get(idx) else {
            return Ok(None);
        };
        resolve_curve_ref_before(self.snapshot, geom_ref, self.self_id).map(Some)
    }
}

/// Recompute a dependent `SurfacingOperation::Curve3D` from its live upstream parent geometry
/// and persisted [`CurveEditRecipe`].
pub(super) fn refresh_curve3d(
    kind: SurfacingCurveKind,
    curve: &mut NurbsCurve3D,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    use SurfacingCurveKind as K;
    match kind {
        K::SectionCurve => refresh_section_curve(curve, ctx),
        K::ReverseCurve => refresh_reversed_curve(curve, ctx),
        K::BlendCurve => refresh_blend_curve(curve, ctx),
        K::RebuildCurve => refresh_rebuilt_curve(curve, ctx),
        K::FairCurve => refresh_faired_curve(curve, ctx),
        K::PlanarizeCurve => refresh_planarized_curve(curve, ctx),
        K::CvCurve | K::EditPointCurve => refresh_snapped_curve(curve, ctx),
        K::KeypointCurve => refresh_direct_curve(curve, ctx),
        K::OffsetCurve => refresh_offset_curve(curve, ctx),
        K::ProjectedCurve => refresh_projected_curve(curve, ctx),
        _ => refresh_from_several(kind, curve, ctx),
    }
}

fn refresh_from_several(
    kind: SurfacingCurveKind,
    curve: &mut NurbsCurve3D,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    match kind {
        SurfacingCurveKind::TrimmedCurve => refresh_trimmed_curve(curve, ctx),
        SurfacingCurveKind::CombinedCurve | SurfacingCurveKind::TangentLine => {
            refresh_combined_curve(curve, ctx)
        }
        SurfacingCurveKind::CurveFillet => refresh_curve_fillet(curve, ctx),
        _ => refresh_reshaped_curve(curve, ctx),
    }
}

fn refresh_snapped_curve(curve: &mut NurbsCurve3D, ctx: &ResolveCtx<'_>) -> Result<(), String> {
    let Some(recipe) = ctx.curve_edit_recipe else {
        return Ok(());
    };
    let Some((is_ep, mut req)) = snapped_base_request(recipe) else {
        return Ok(());
    };
    let (s_rec, e_rec) = snapped_endpoint_recipes(recipe);
    let start_c = resolve_snap_constraint(ctx, s_rec, true)?;
    let end_c = resolve_snap_constraint(ctx, e_rec, false)?;
    (req.start_snap, req.end_snap) = (start_c.as_ref(), end_c.as_ref());
    *curve = rebuild_snapped_curve(is_ep, &req)?;
    Ok(())
}

fn snapped_endpoint_recipes(
    recipe: &CurveEditRecipe,
) -> (Option<&CurveSnapRecipe>, Option<&CurveSnapRecipe>) {
    match recipe {
        CurveEditRecipe::Snapped {
            start_snap,
            end_snap,
            ..
        } => (start_snap.as_ref(), end_snap.as_ref()),
        _ => (None, None),
    }
}

fn snapped_weights_knots(recipe: &CurveEditRecipe) -> (Option<&[f64]>, Option<&[f64]>) {
    match recipe {
        CurveEditRecipe::Snapped { weights, knots, .. } => (weights.as_deref(), knots.as_deref()),
        _ => (None, None),
    }
}

type SnappedCore<'a> = (
    bool,
    usize,
    &'a [[f64; 3]],
    crate::surfacing::KnotSpacing,
    bool,
);

fn snapped_core(recipe: &CurveEditRecipe) -> Option<SnappedCore<'_>> {
    let CurveEditRecipe::Snapped {
        is_edit_point,
        base_points,
        degree,
        spacing,
        progressive_degree,
        ..
    } = recipe
    else {
        return None;
    };
    Some((
        *is_edit_point,
        *degree,
        base_points,
        *spacing,
        *progressive_degree,
    ))
}

fn snapped_base_request(recipe: &CurveEditRecipe) -> Option<(bool, EditPointInterpRequest<'_>)> {
    let (is_ep, degree, points, knot_spacing, progressive_degree) = snapped_core(recipe)?;
    let (weights, knots) = snapped_weights_knots(recipe);
    let req = EditPointInterpRequest {
        degree,
        points,
        knot_spacing,
        progressive_degree,
        weights,
        knots,
        start_snap: None,
        end_snap: None,
    };
    Some((is_ep, req))
}

fn rebuild_snapped_curve(
    is_edit_point: bool,
    req: &EditPointInterpRequest<'_>,
) -> Result<NurbsCurve3D, String> {
    if is_edit_point {
        return NurbsCurve3D::interpolate_edit_points_with_snaps(req);
    }
    let mut pts = req.points.to_vec();
    pin_endpoint_points(&mut pts, req.start_snap, req.end_snap);
    let base = build_cv_base_curve_opts(pts, req)?;
    base.with_endpoint_snaps(req.start_snap, req.end_snap)
}

fn resolve_snap_constraint(
    ctx: &ResolveCtx<'_>,
    recipe: Option<&CurveSnapRecipe>,
    is_start: bool,
) -> Result<Option<CurveSnapConstraint>, String> {
    let Some(r) = recipe else {
        return Ok(None);
    };
    let target = resolve_snap_target_curve(ctx, r.target_ref_index)?;
    let (end, param) = snap_at_parts(r.at);
    let state = extract_snap_endpoint_state(&target, end, param, is_start, r.flip)?;
    Ok(Some(CurveSnapConstraint {
        state,
        continuity: r.continuity,
        scale: r.scale,
    }))
}

fn resolve_snap_target_curve(ctx: &ResolveCtx<'_>, idx: usize) -> Result<NurbsCurve3D, String> {
    ctx.curve_at(idx)?
        .ok_or_else(|| format!("missing snap target curve ref at index {idx}"))
}

fn snap_at_parts(at: CurveSnapAt) -> (Option<CurveEnd>, Option<f64>) {
    match at {
        CurveSnapAt::Start => (Some(CurveEnd::Start), None),
        CurveSnapAt::End => (Some(CurveEnd::End), None),
        CurveSnapAt::Param(u) => (None, Some(u)),
    }
}

fn refresh_direct_curve(curve: &mut NurbsCurve3D, ctx: &ResolveCtx<'_>) -> Result<(), String> {
    if let Some(CurveEditRecipe::Keypoint { shape, form }) = ctx.curve_edit_recipe {
        *curve = shape.curve_in(*form)?;
        return Ok(());
    }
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
    *curve = match ctx.curve_edit_recipe {
        Some(CurveEditRecipe::Rebuild { degree, spans }) => {
            rebuild_curve(&parent, *degree, *spans)?.curve
        }
        Some(CurveEditRecipe::Refit { refit }) => {
            refit_curve(&parent, ctx.curve_at(1)?.as_ref(), refit)?
        }
        _ => return Ok(()),
    };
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
    let Some(CurveEditRecipe::Planarize {
        plane_origin,
        plane_normal,
        lock_ends,
        ..
    }) = ctx.curve_edit_recipe
    else {
        return Ok(());
    };
    let Some(parent) = ctx.first_curve()? else {
        return Ok(());
    };
    let given = (*plane_origin, *plane_normal);
    let plane = live_plane(ctx, given, |origin, normal| (Some(origin), Some(normal)))?;
    *curve = flat_curve(&parent, plane, *lock_ends)?;
    Ok(())
}

/// `parent` on the given plane, or on its own best plane when `normal` is absent.
fn flat_curve(
    parent: &NurbsCurve3D,
    (origin, normal): (Option<[f64; 3]>, Option<[f64; 3]>),
    lock_ends: bool,
) -> Result<NurbsCurve3D, String> {
    match lock_ends && normal.is_none() {
        true => planarize_with_locked_ends(parent),
        false => planarize_curve(parent, origin, normal),
    }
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
