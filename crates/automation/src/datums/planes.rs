// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_model::{feature::work_plane::WorkPlaneResolver, sketch::SketchPlane};
pub(in crate::datums) mod axis_point;
mod display;
pub(in crate::datums) mod extended;
mod inputs;
pub(in crate::datums) mod line_angle;
mod metadata;
mod origins;
pub(in crate::datums) mod parallel;
pub(in crate::datums) mod reference_only;
pub(in crate::datums) mod three_points;
pub(in crate::datums) mod two_axes;
pub(super) use inputs::plane_reference;
pub(super) use inputs::prepare;
type PlaneEntry = AuthoredFeature<WorkGeometryDefinition>;
/// Identify datum programs that require named part geometry.
/// Example: `requires_part_replay(snapshot)` before resolving sketch placement.
pub fn requires_part_replay(snapshot: &DocumentSnapshot) -> bool {
    snapshot.requires_named_part_replay()
}
/// Resolve a selected plane by document-qualified identity, independent of its display label.
/// Example: `work_plane_reference(document_guid, &snapshot, selected_id)?`.
pub fn work_plane_reference(
    document: DocumentGuid,
    snapshot: &DocumentSnapshot,
    id: FeatureId,
) -> Result<String, Error> {
    require_plane(snapshot, id)?;
    reference::encode_reference(document, snapshot, id)
}
pub(crate) fn resolve_work_plane_reference(
    document: DocumentGuid,
    snapshot: &DocumentSnapshot,
    value: &str,
) -> Result<FeatureId, Error> {
    let id = reference::decode_reference(document, snapshot, value)?;
    require_plane(snapshot, id)?;
    Ok(id)
}
fn require_plane(snapshot: &DocumentSnapshot, id: FeatureId) -> Result<(), Error> {
    let feature = snapshot.work_geometry.get(id).map_err(api_error)?;
    if !DatumCollection::Planes.contains(feature.definition()) {
        return Err(Error(format!("feature {id:?}: expected a work plane")));
    }
    Ok(())
}
pub(super) fn current_info(
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
    id: FeatureId,
    index: i64,
) -> Result<WorkPlaneInfo, Error> {
    let evaluation = rows::evaluate(snapshot)?;
    let feature = snapshot.work_geometry.get(id).map_err(api_error)?;
    plane_info(guid, snapshot, feature, index, &evaluation)
}

pub(super) fn list(
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
    request: ListWorkPlanesArgs,
) -> Result<Vec<u8>, Error> {
    list_evaluated(guid, snapshot, request, &rows::evaluate(snapshot)?)
}
pub(super) fn list_evaluated(
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
    request: ListWorkPlanesArgs,
    evaluation: &WorkGeometryEvaluation,
) -> Result<Vec<u8>, Error> {
    rows::require_local_occurrence(request.occurrence.as_deref())?;
    let planes = rows::rows_with_evaluation(
        guid,
        snapshot,
        DatumCollection::Planes,
        request.include_construction,
        origins::planes(snapshot)?,
        plane_info,
        evaluation,
    )?;
    encode(&ListWorkPlanesResult {
        planes: Some(planes),
    })
}
pub(super) fn plane_info(
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
    feature: &PlaneEntry,
    index: i64,
    evaluation: &WorkGeometryEvaluation,
) -> Result<WorkPlaneInfo, Error> {
    let mut info = identity(guid, snapshot, feature, index)?;
    let geometry = evaluation.plane(feature.id());
    info.healthy = geometry.is_ok();
    info.reason = health::reason(evaluation, feature.id(), geometry.as_ref().err())?;
    display::append(
        &mut info,
        snapshot,
        feature,
        geometry.as_ref().ok().copied(),
    )?;
    let units = snapshot.parameters.units();
    info.origin = geometry
        .as_ref()
        .ok()
        .map(|frame| {
            frame
                .recipe()
                .origin
                .into_iter()
                .map(|value| {
                    let displayed = units.to_preferred(oblikovati_model::quantity::Quantity::new(
                        value,
                        oblikovati_model::quantity::Dimension::Length,
                    ));
                    if !displayed.is_finite() {
                        return Err(Error(format!(
                            "plane origin {value} displayed as {displayed}: expected a finite coordinate in preferred units"
                        )));
                    }
                    Ok(displayed)
                })
                .collect::<Result<Vec<_>, Error>>()
        })
        .transpose()?;
    info.normal = geometry.ok().map(|frame| frame.normal().to_vec());
    metadata::append_inputs(&mut info, snapshot, feature.definition().clone())?;
    Ok(info)
}
fn identity(
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
    feature: &PlaneEntry,
    index: i64,
) -> Result<WorkPlaneInfo, Error> {
    Ok(WorkPlaneInfo {
        index,
        ref_: reference::encode_reference(guid, snapshot, feature.id())?,
        name: feature.name().into(),
        kind: metadata::constructor(feature.definition().clone())?,
        visible: feature.is_visible(),
        construction: feature.is_construction_datum(),
        auto_resize: feature.plane_display_settings().auto_resize(),
        grounded: feature.plane_display_settings().grounded(),
        ..Default::default()
    })
}
pub(super) fn creation_reply(
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
    feature: &PlaneEntry,
    index: i64,
    evaluation: &WorkGeometryEvaluation,
) -> Result<Vec<u8>, Error> {
    let info = plane_info(guid, snapshot, feature, index, evaluation)?;
    encode(&CreateWorkPlaneResult {
        index: info.index,
        ref_: info.ref_,
        name: info.name,
        healthy: info.healthy,
    })
}

#[cfg(test)]
mod tests;
