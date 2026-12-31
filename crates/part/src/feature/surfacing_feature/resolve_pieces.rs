// SPDX-License-Identifier: GPL-2.0-only
//! The trimmed surface that a trim, an untrim, or a mesh tool reads from its source.
//!
//! The body of the source can have other surfaces. They are not an input of the tool, because they
//! stay in their body (#4405).
use super::{
    SurfaceTrimTool, SurfacingGeometryRef,
    inputs_resolve::resolve_surface_body_ref_before,
    resolve::{ResolveCtx, refresh_trim_tool},
    resolve_offset::selected_face,
};
use crate::{
    feature::{FeatureId, non_parametric_base::BrepBodyModel},
    history::DocumentSnapshot,
    surfacing::{advanced_ops::surface_parts, primary_surfaces::NurbsSurfacePatch},
};

/// The surface of `source`, and the parts of it with the place of the selected one when the source
/// has a trim. `place` selects the part in a body that has only this surface.
pub(super) fn surface_and_parts(
    snapshot: &DocumentSnapshot,
    source: &SurfacingGeometryRef,
    before: Option<FeatureId>,
    place: usize,
) -> Result<(NurbsSurfacePatch, Option<(BrepBodyModel, usize)>), String> {
    let (surface, body) = resolve_surface_body_ref_before(snapshot, source, before)?;
    let Some(body) = body else {
        return Ok((surface, None));
    };
    let first = body.faces.first().map(|face| &face.surface);
    if body.faces.iter().all(|face| Some(&face.surface) == first) {
        return Ok((surface, Some((body, place))));
    }
    let selected = selected_face(snapshot, source, before, (&surface, &body))?;
    let parts = surface_parts(&body, selected)?;
    Ok((surface, Some(parts)))
}

pub(super) fn refresh_untrimmed(
    body: &mut BrepBodyModel,
    face_index: &mut usize,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let Some(source) = ctx.first_surf_ref() else {
        return Ok(());
    };
    let (_, parts) = surface_and_parts(ctx.snapshot, source, ctx.self_id, *face_index)?;
    let parts = parts.ok_or_else(|| format!("surface {source:?} has no body: expected one"))?;
    (*body, *face_index) = parts;
    Ok(())
}

pub(super) fn refresh_trim_surface(
    base_surface: &mut NurbsSurfacePatch,
    base_body: &mut Option<Box<BrepBodyModel>>,
    tool: &mut SurfaceTrimTool,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    if let Some(source) = ctx.first_surf_ref() {
        let (surface, parts) = surface_and_parts(ctx.snapshot, source, ctx.self_id, 0)?;
        *base_surface = surface;
        *base_body = parts.map(|(body, _)| Box::new(body));
    }
    refresh_trim_tool(tool, ctx)
}
