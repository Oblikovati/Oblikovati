// SPDX-License-Identifier: GPL-2.0-only
//! The surface that an offset reads, with the trims of the selected face (#4405).

use super::{
    SurfacingGeometryRef, SurfacingOperation,
    inputs_face_key::resolve_body_face_index,
    inputs_resolve::{feature_prefix_slice, resolve_surface_body_ref_before},
    replacement_chain::follow_surfacing_chain,
    resolve::ResolveCtx,
};
use crate::{
    feature::{FeatureId, non_parametric_base::BrepBodyModel},
    history::DocumentSnapshot,
    surfacing::{advanced_ops::trimmed_face_sheet, primary_surfaces::NurbsSurfacePatch},
};

/// Read the source of an offset again, thus the offset follows an edit of the surface or its trim.
/// The result is `false` for an operation that is not an offset.
///
/// # Example
/// `let is_offset = refresh_offset_source(&mut operation, &ctx)?;`
pub(super) fn refresh_offset_source(
    op: &mut SurfacingOperation,
    ctx: &ResolveCtx<'_>,
) -> Result<bool, String> {
    let SurfacingOperation::SurfaceOffset {
        base_surface,
        base_body,
        ..
    } = op
    else {
        return Ok(false);
    };
    if let Some(source) = ctx.first_surf_ref() {
        (*base_surface, *base_body) = resolve_offset_source(ctx.snapshot, source, ctx.self_id)?;
    }
    Ok(true)
}

/// An offset of the surface or the trimmed face `source` by `distance` cm.
///
/// # Example
/// `let operation = offset_operation(&snapshot, &reference, None, 0.1)?;`
pub(crate) fn offset_operation(
    snapshot: &DocumentSnapshot,
    source: &SurfacingGeometryRef,
    before: Option<FeatureId>,
    distance: f64,
) -> Result<SurfacingOperation, String> {
    let (base_surface, base_body) = resolve_offset_source(snapshot, source, before)?;
    Ok(SurfacingOperation::SurfaceOffset {
        base_surface,
        base_body,
        distance,
    })
}

/// The full surface of the source, and the trimmed sheet when a trim has an effect on the face.
///
/// A surfacing source gives its evaluated definition, because its live sheet has no trim stages. A
/// ruled surface gives its live sheet, and the other sources give the face of their definition.
fn resolve_offset_source(
    snapshot: &DocumentSnapshot,
    source: &SurfacingGeometryRef,
    before: Option<FeatureId>,
) -> Result<(NurbsSurfacePatch, Option<Box<BrepBodyModel>>), String> {
    let (surface, body) = resolve_surface_body_ref_before(snapshot, source, before)?;
    let Some(body) = body else {
        return Ok((surface, None));
    };
    let index = match face_of_surfacing_source(snapshot, source, before, &body)? {
        Some(index) => index,
        None => only_face_with(&surface, &body)?,
    };
    let sheet = trimmed_face_sheet(&body, index)?;
    Ok((surface, sheet.map(Box::new)))
}

/// The two parts of a divided surface have the same surface, thus only the key tells them apart.
fn face_of_surfacing_source(
    snapshot: &DocumentSnapshot,
    source: &SurfacingGeometryRef,
    before: Option<FeatureId>,
    body: &BrepBodyModel,
) -> Result<Option<usize>, String> {
    let SurfacingGeometryRef::SurfaceBody {
        feature,
        feature_id,
        face_index,
        reference_key,
    } = source
    else {
        return Ok(None);
    };
    let Some((name, owners)) = surfacing_owners(snapshot, before, (feature, *feature_id)) else {
        return Ok(None);
    };
    resolve_body_face_index(body, name, *face_index, reference_key.as_deref(), owners).map(Some)
}

/// The newest feature of the in-place edits and the first one: both can own the key of a face.
fn surfacing_owners<'a>(
    snapshot: &'a DocumentSnapshot,
    before: Option<FeatureId>,
    (name, id): (&str, Option<FeatureId>),
) -> Option<(&'a str, (FeatureId, FeatureId))> {
    let slice = feature_prefix_slice(snapshot, before);
    let first = slice.iter().position(|f| match id {
        Some(id) => f.id() == id,
        None => f.name() == name,
    })?;
    let latest = follow_surfacing_chain(slice, first, None)?.record;
    Some((latest.name(), (latest.id(), slice[first].id())))
}

fn only_face_with(surface: &NurbsSurfacePatch, body: &BrepBodyModel) -> Result<usize, String> {
    let has_surface = |index: &usize| {
        let model = body.faces[*index].surface.bspline.as_ref();
        let read = model.map(NurbsSurfacePatch::from_bspline_surface_model);
        matches!(read, Some(Ok(read)) if read == *surface)
    };
    let found: Vec<usize> = (0..body.faces.len()).filter(has_surface).collect();
    match found.as_slice() {
        [index] => Ok(*index),
        _ => Err(format!(
            "the trims of the offset source are not clear: faces {found:?} have the selected \
             surface, expected one face"
        )),
    }
}
