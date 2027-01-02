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
    feature::{
        AuthoredFeature, FeatureId, non_parametric_base::BrepBodyModel,
        work_geometry::WorkGeometryDefinition,
    },
    history::DocumentSnapshot,
    surfacing::{
        advanced_ops::{OffsetRecipe, trimmed_face_sheet},
        primary_surfaces::NurbsSurfacePatch,
    },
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
        recipe,
        ..
    } = op
    else {
        return Ok(false);
    };
    if let Some(source) = ctx.first_surf_ref() {
        (*base_surface, *base_body) = surface_and_trim(ctx.snapshot, source, ctx.self_id)?;
        recipe.require_untrimmed(base_body.is_some())?;
    }
    Ok(true)
}

/// An offset of the surface or the trimmed face `source` by `distance` cm.
///
/// # Example
/// `let operation = offset_operation(&snapshot, &reference, None, (0.1, recipe))?;`
pub(crate) fn offset_operation(
    snapshot: &DocumentSnapshot,
    source: &SurfacingGeometryRef,
    before: Option<FeatureId>,
    (distance, recipe): (f64, OffsetRecipe),
) -> Result<SurfacingOperation, String> {
    let (base_surface, base_body) = surface_and_trim(snapshot, source, before)?;
    recipe.require_untrimmed(base_body.is_some())?;
    Ok(SurfacingOperation::SurfaceOffset {
        base_surface,
        base_body,
        distance,
        recipe,
    })
}

/// The full surface of the source, and the trimmed sheet when a trim has an effect on the face.
///
/// A surfacing source gives its evaluated definition, because its live sheet has no trim stages. A
/// ruled surface gives its live sheet, and the other sources give the face of their definition.
pub(crate) fn surface_and_trim(
    snapshot: &DocumentSnapshot,
    source: &SurfacingGeometryRef,
    before: Option<FeatureId>,
) -> Result<(NurbsSurfacePatch, Option<Box<BrepBodyModel>>), String> {
    let (surface, body) = resolve_surface_body_ref_before(snapshot, source, before)?;
    let Some(body) = body else {
        return Ok((surface, None));
    };
    let index = selected_face(snapshot, source, before, (&surface, &body))?;
    let sheet = trimmed_face_sheet(&body, index)?;
    Ok((surface, sheet.map(Box::new)))
}

/// The place of the face of `source` in the `body` that the source gives with its `surface`.
pub(crate) fn selected_face(
    snapshot: &DocumentSnapshot,
    source: &SurfacingGeometryRef,
    before: Option<FeatureId>,
    (surface, body): (&NurbsSurfacePatch, &BrepBodyModel),
) -> Result<usize, String> {
    match face_with_key(snapshot, source, before, body)? {
        Some(index) => Ok(index),
        None => only_face_with(surface, body),
    }
}

type Record = AuthoredFeature<WorkGeometryDefinition>;

/// The two parts of a divided surface have the same surface, thus only the key tells them apart.
fn face_with_key(
    snapshot: &DocumentSnapshot,
    source: &SurfacingGeometryRef,
    before: Option<FeatureId>,
    body: &BrepBodyModel,
) -> Result<Option<usize>, String> {
    let slice = feature_prefix_slice(snapshot, before);
    let first = source_position(slice, source);
    let Some((first, selection)) = first.zip(source.face_selection()) else {
        return Ok(None);
    };
    let root = &slice[first];
    let end = follow_surfacing_chain(snapshot, slice, first, source);
    if end.is_none() && !has_definition(root) {
        return Ok(None);
    }
    let edited = end.map(|end| (end.record, end.face(selection.0, selection.1)));
    let (latest, selection) = edited.unwrap_or((root, selection));
    face_in_edited((snapshot, body), (latest, root), selection).map(Some)
}

/// The newest feature of the in-place edits and the first one can own the key of a face.
fn face_in_edited(
    (snapshot, body): (&DocumentSnapshot, &BrepBodyModel),
    (latest, root): (&Record, &Record),
    selection: (usize, Option<&str>),
) -> Result<usize, String> {
    let place = (latest.name(), (latest.id(), root.id()));
    resolve_body_face_index(&snapshot.live_inputs, body, place, selection)
}

/// Whether the reader gets the complete body of the definition, in which a key has one face.
fn has_definition(record: &Record) -> bool {
    matches!(
        record.definition(),
        WorkGeometryDefinition::NonParametricBase(_) | WorkGeometryDefinition::Freeform(_)
    )
}

impl SurfacingGeometryRef {
    /// The number and the key that select a face, for a reference to a surface.
    pub(super) fn face_selection(&self) -> Option<(usize, Option<&str>)> {
        match self {
            Self::SurfaceBody {
                face_index,
                reference_key,
                ..
            } => Some((*face_index, reference_key.as_deref())),
            _ => None,
        }
    }
}

fn source_position(
    slice: &[AuthoredFeature<WorkGeometryDefinition>],
    source: &SurfacingGeometryRef,
) -> Option<usize> {
    let name = source.body_feature_name()?;
    slice
        .iter()
        .position(|record| match source.bound_feature_id() {
            Some(id) => record.id() == id,
            None => record.name() == name,
        })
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
