// SPDX-License-Identifier: GPL-2.0-only
use super::axis_point::AxisPointPlaneConstructor;
use super::*;
use oblikovati_model::feature::work_plane::{WorkPlaneOrigin, WorkPlaneReference};
pub(in crate::datums) fn prepare(
    request: CreateWorkPlaneArgs,
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
) -> Result<PreparedDatum, Error> {
    Ok(PreparedDatum {
        definition: plane_geometry(&request, guid, snapshot)?,
        collection: DatumCollection::Planes,
        construction: request.construction,
        visible: request.visible.as_deref().copied().unwrap_or(true),
    })
}
fn plane_geometry(
    request: &CreateWorkPlaneArgs,
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
) -> Result<PreparedGeometry, Error> {
    match request.kind.as_str() {
        kind if kind == WORK_PLANE_FIXED.0 => fixed_frame(request, snapshot),
        kind if kind == WORK_PLANE_OFFSET.0 || kind == "offsetFromPlane" => {
            offset(request, guid, snapshot)
        }
        kind if kind == WORK_PLANE_LINE_PLANE_ANGLE.0 => {
            line_angle::create(request, guid, snapshot)
        }
        kind if kind == WORK_PLANE_NORMAL_TO_CURVE.0 => axis_point::create(
            request,
            guid,
            snapshot,
            AxisPointPlaneConstructor::NormalToAxis,
        ),
        kind if kind == WORK_PLANE_LINE_AND_POINT.0 => axis_point::create(
            request,
            guid,
            snapshot,
            AxisPointPlaneConstructor::ContainsLine,
        ),
        kind if kind == WORK_PLANE_TWO_LINES.0 => two_axes::create(request, guid, snapshot),
        kind if kind == WORK_PLANE_THREE_POINTS.0 => three_points::create(request, guid, snapshot),
        kind if kind == WORK_PLANE_PLANE_AND_POINT.0 => parallel::create(request, guid, snapshot),
        kind if kind == WORK_PLANE_TWO_PLANES.0 => {
            super::extended::create_midplane(request, guid, snapshot)
        }
        _ => Err(Error(format!(
            "plane constructor {:?}: expected supported {WORK_PLANE_FIXED:?}, {WORK_PLANE_OFFSET:?}, {WORK_PLANE_PLANE_AND_POINT:?}, {WORK_PLANE_THREE_POINTS:?}, {WORK_PLANE_LINE_AND_POINT:?}, {WORK_PLANE_NORMAL_TO_CURVE:?}, {WORK_PLANE_TWO_LINES:?}, or {WORK_PLANE_LINE_PLANE_ANGLE:?}",
            request.kind
        ))),
    }
}
fn fixed_frame(
    request: &CreateWorkPlaneArgs,
    snapshot: &DocumentSnapshot,
) -> Result<PreparedGeometry, Error> {
    let origin = input::position(request.origin.as_deref(), snapshot, "plane origin")?;
    let x_axis = input::coordinates(request.x_axis.as_deref(), "plane X direction")?;
    let y_axis = input::coordinates(request.y_axis.as_deref(), "plane Y direction")?;
    let frame = SketchPlane::from_directions(origin, x_axis, y_axis, Default::default())
        .map_err(api_error)?;
    Ok(PreparedGeometry::Definition(WorkGeometryDefinition::Fixed(
        frame,
    )))
}
fn offset(
    request: &CreateWorkPlaneArgs,
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
) -> Result<PreparedGeometry, Error> {
    let refs = request.refs.as_deref().unwrap_or_default();
    let [reference] = refs else {
        return Err(Error(format!(
            "offset references {refs:?}: expected exactly one plane reference"
        )));
    };
    let base = plane_reference(guid, snapshot, reference)?;
    scalars::validate_offset(snapshot, &request.offset)?;
    Ok(PreparedGeometry::Offset {
        base,
        expression: request.offset.clone(),
    })
}
pub(in crate::datums) fn plane_reference(
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
    reference: &str,
) -> Result<WorkPlaneReference, Error> {
    if let Some(origin) = origin_reference(reference) {
        return Ok(WorkPlaneReference::Origin(origin));
    }
    let id = reference::decode_reference(guid, snapshot, reference)?;
    let definition = snapshot
        .work_geometry
        .get(id)
        .map_err(api_error)?
        .definition();
    if !DatumCollection::Planes.contains(definition) {
        return Err(Error(format!(
            "plane reference {reference:?}: expected a current plane definition"
        )));
    }
    Ok(WorkPlaneReference::Feature(id))
}
fn origin_reference(reference: &str) -> Option<WorkPlaneOrigin> {
    match reference {
        WORK_REF_XY_PLANE => Some(WorkPlaneOrigin::XY),
        WORK_REF_XZ_PLANE => Some(WorkPlaneOrigin::XZ),
        WORK_REF_YZ_PLANE => Some(WorkPlaneOrigin::YZ),
        _ => None,
    }
}
