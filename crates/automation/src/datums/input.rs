// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_model::feature::{
    work_axis::WorkAxisLine,
    work_geometry::{DatumLength, WorkAxisPoints, WorkPointReference},
    work_point::{WorkPointConstruction, WorkPointDefinition},
};

pub(super) fn definition(
    method: &str,
    request: &[u8],
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
) -> Result<PreparedDatum, Error> {
    match method {
        METHOD_WORK_POINTS_CREATE => point(decode(method, request)?, guid, snapshot),
        METHOD_WORK_AXES_CREATE => axis(decode(method, request)?, guid, snapshot),
        METHOD_WORK_PLANES_CREATE => {
            super::planes::prepare(decode(method, request)?, guid, snapshot)
        }
        _ => Err(Error(format!(
            "datum command {method:?}: expected {DATUM_COMMAND_METHODS:?}"
        ))),
    }
}
fn point(
    request: CreateWorkPointArgs,
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
) -> Result<PreparedDatum, Error> {
    match request.kind.as_str() {
        "" => position_point(request),
        kind if kind == WORK_POINT_POSITION.0 => position_point(request),
        kind if kind == WORK_POINT_ON_POINT.0 => associated_point(request, guid, snapshot),
        kind if kind == WORK_POINT_TWO_LINES.0 => two_lines_point(request, guid, snapshot),
        kind if kind == WORK_POINT_PLANE_AXIS_INTERSECTION.0 => {
            plane_line_point(request, guid, snapshot)
        }
        kind if kind == WORK_POINT_THREE_PLANES.0 => three_planes_point(request, guid, snapshot),
        _ => Err(Error(format!(
            "point constructor {:?}: expected supported {:?}, {:?}, {:?}, {:?}, or {:?}",
            request.kind,
            WORK_POINT_POSITION,
            WORK_POINT_ON_POINT,
            WORK_POINT_TWO_LINES,
            WORK_POINT_PLANE_AXIS_INTERSECTION,
            WORK_POINT_THREE_PLANES
        ))),
    }
}
fn work_point_datum(
    construction: WorkPointConstruction,
    construction_flag: bool,
) -> Result<PreparedDatum, Error> {
    let def = WorkPointDefinition::new(construction).map_err(api_error)?;
    Ok(PreparedDatum {
        definition: PreparedGeometry::Definition(WorkGeometryDefinition::WorkPoint(
            std::boxed::Box::new(def),
        )),
        construction: construction_flag,
        visible: true,
        collection: DatumCollection::Points,
    })
}
fn two_lines_point(
    request: CreateWorkPointArgs,
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
) -> Result<PreparedDatum, Error> {
    let refs = request.refs.as_deref().unwrap_or_default();
    let [first, second] = refs else {
        return Err(Error(format!(
            "two-lines point references {refs:?}: expected exactly two current axis references"
        )));
    };
    work_point_datum(
        WorkPointConstruction::TwoLines {
            first: axis_reference(guid, snapshot, first)?,
            second: axis_reference(guid, snapshot, second)?,
        },
        request.construction,
    )
}
fn plane_line_point(
    request: CreateWorkPointArgs,
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
) -> Result<PreparedDatum, Error> {
    let refs = request.refs.as_deref().unwrap_or_default();
    let [plane, line] = refs else {
        return Err(Error(format!(
            "plane-axis-intersection references {refs:?}: expected exactly [plane, axis]"
        )));
    };
    work_point_datum(
        WorkPointConstruction::PlaneAndLine {
            plane: super::planes::plane_reference(guid, snapshot, plane)?,
            line: axis_reference(guid, snapshot, line)?,
        },
        request.construction,
    )
}
fn three_planes_point(
    request: CreateWorkPointArgs,
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
) -> Result<PreparedDatum, Error> {
    let refs = request.refs.as_deref().unwrap_or_default();
    let [p0, p1, p2] = refs else {
        return Err(Error(format!(
            "three-planes point references {refs:?}: expected exactly three plane references"
        )));
    };
    work_point_datum(
        WorkPointConstruction::ThreePlanes([
            super::planes::plane_reference(guid, snapshot, p0)?,
            super::planes::plane_reference(guid, snapshot, p1)?,
            super::planes::plane_reference(guid, snapshot, p2)?,
        ]),
        request.construction,
    )
}
fn position_point(request: CreateWorkPointArgs) -> Result<PreparedDatum, Error> {
    let position = coordinates(request.at.as_deref(), "point position")?;
    Ok(PreparedDatum {
        definition: PreparedGeometry::Definition(WorkGeometryDefinition::Point(
            position.map(DatumLength::Constant),
        )),
        construction: request.construction,
        visible: true,
        collection: DatumCollection::Points,
    })
}
fn axis(
    request: CreateWorkAxisArgs,
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
) -> Result<PreparedDatum, Error> {
    let definition = match request.kind.as_str() {
        kind if kind == WORK_AXIS_LINE.0 => line(&request)?,
        kind if kind == WORK_AXIS_TWO_POINTS.0 => {
            two_points(request.refs.as_deref(), guid, snapshot)?
        }
        _ => {
            return Err(Error(format!(
                "axis constructor {:?}: expected supported {:?} or {:?}",
                request.kind, WORK_AXIS_LINE, WORK_AXIS_TWO_POINTS
            )));
        }
    };
    Ok(PreparedDatum {
        definition: PreparedGeometry::Definition(definition),
        construction: request.construction,
        visible: true,
        collection: DatumCollection::Axes,
    })
}
fn line(request: &CreateWorkAxisArgs) -> Result<WorkGeometryDefinition, Error> {
    let origin = coordinates(request.origin.as_deref(), "axis origin")?;
    let direction = coordinates(request.direction.as_deref(), "axis direction")?;
    WorkAxisLine::new(origin, direction)
        .map(WorkGeometryDefinition::Axis)
        .map_err(api_error)
}
pub(super) fn position(
    values: Option<&[f64]>,
    snapshot: &DocumentSnapshot,
    label: &str,
) -> Result<[f64; 3], Error> {
    let components = coordinates(values, label)?;
    let units = snapshot.parameters.units();
    let converted = components.map(|value| {
        units
            .from_preferred(value, oblikovati_model::quantity::Dimension::Length)
            .value
    });
    if converted.iter().any(|value| !value.is_finite()) {
        return Err(coordinate_error(label, values.unwrap_or_default()));
    }
    Ok(converted)
}
pub(super) fn coordinates(values: Option<&[f64]>, label: &str) -> Result<[f64; 3], Error> {
    let values = values.unwrap_or_default();
    let components = <[f64; 3]>::try_from(values).map_err(|_| coordinate_error(label, values))?;
    if components.iter().any(|value| !value.is_finite()) {
        return Err(coordinate_error(label, values));
    }
    Ok(components)
}
fn coordinate_error(label: &str, values: &[f64]) -> Error {
    Error(format!(
        "{label} {values:?}: expected exactly three finite components in document model units (direction is dimensionless)"
    ))
}
fn two_points(
    refs: Option<&[String]>,
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
) -> Result<WorkGeometryDefinition, Error> {
    let refs = refs.unwrap_or_default();
    let [first, second] = refs else {
        return Err(Error(format!(
            "two-point axis references {refs:?}: expected exactly two current point references"
        )));
    };
    Ok(WorkGeometryDefinition::AxisThroughPoints(WorkAxisPoints {
        first: point_reference(guid, snapshot, first)?,
        second: point_reference(guid, snapshot, second)?,
    }))
}
pub(in crate::datums) fn point_reference(
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
    reference: &str,
) -> Result<WorkPointReference, Error> {
    if reference == WORK_REF_CENTER {
        return Ok(WorkPointReference::Origin);
    }
    let id = reference::decode_reference(guid, snapshot, reference)?;
    let feature = snapshot.work_geometry.get(id).map_err(api_error)?;
    if !DatumCollection::Points.contains(feature.definition()) {
        return Err(Error(format!(
            "datum {reference:?} definition {:?}: expected a current point definition",
            feature.definition()
        )));
    }
    Ok(WorkPointReference::Feature(id))
}

#[cfg(test)]
mod tests;

fn associated_point(
    request: CreateWorkPointArgs,
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
) -> Result<PreparedDatum, Error> {
    let refs = request.refs.as_deref().unwrap_or_default();
    let [reference] = refs else {
        return Err(Error(format!(
            "OnPoint references {refs:?}: expected exactly one current point reference"
        )));
    };
    Ok(PreparedDatum {
        definition: PreparedGeometry::Definition(WorkGeometryDefinition::PointAtReference(
            point_reference(guid, snapshot, reference)?,
        )),
        construction: request.construction,
        visible: true,
        collection: DatumCollection::Points,
    })
}

pub(crate) fn axis_reference(
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
    reference: &str,
) -> Result<oblikovati_model::feature::work_axis::WorkAxisReference, Error> {
    use oblikovati_model::feature::work_axis::WorkAxisReference;
    match reference {
        WORK_REF_X_AXIS => return Ok(WorkAxisReference::OriginX),
        WORK_REF_Y_AXIS => return Ok(WorkAxisReference::OriginY),
        WORK_REF_Z_AXIS => return Ok(WorkAxisReference::OriginZ),
        _ => {}
    }
    let id = reference::decode_reference(guid, snapshot, reference)?;
    let feature = snapshot.work_geometry.get(id).map_err(api_error)?;
    if !DatumCollection::Axes.contains(feature.definition()) {
        return Err(Error(format!(
            "datum {reference:?} definition {:?}: expected a current axis definition",
            feature.definition()
        )));
    }
    Ok(WorkAxisReference::Feature(id))
}
