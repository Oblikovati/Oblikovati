// SPDX-License-Identifier: GPL-2.0-only
//! The entity list of a sketch in the form of the API (`sketch.entities`).

use super::{DocumentSketchId, DocumentSketchReferenceIndex, DocumentSketches};
use crate::sketch::{SketchEntityInspection, SketchError, SketchPoint2D};
use oblikovati_api::{
    types::{
        GeometryMoveableStatus, MOVEABLE_BY_DIMENSION_CHANGE, MOVEABLE_FIXED, MOVEABLE_FREE,
        SPLINE_FIT_CHORD, SPLINE_FIT_SMOOTH, SPLINE_FIT_SWEET, SplineFitMethod,
    },
    wire::SketchEntityInfo,
};
use oblikovati_foundation::DocumentGuid;
use oblikovati_parameters::ParameterSheet;

impl DocumentSketches {
    /// List all entities in authored order, with lengths in centimetres and durable keys.
    /// `anchors` are the current projected points of the sketch.
    /// Example: `let rows = sketches.entity_infos(id, &parameters, &anchors, guid)?;`.
    pub fn entity_infos(
        &self,
        id: DocumentSketchId,
        parameters: &ParameterSheet,
        anchors: &[SketchPoint2D],
        guid: DocumentGuid,
    ) -> Result<Vec<SketchEntityInfo>, SketchError> {
        let placed = self.get(id)?;
        let shapes = placed
            .geometry()
            .inspect_entities(parameters, anchors, Default::default())?;
        let names = DocumentSketchReferenceIndex::new(self, guid)?;
        let scale = parameters.units().working_scale();
        (0_i64..)
            .zip(shapes)
            .map(|(idx, s)| build_entity_row(id, idx, s, (&names, anchors, placed), scale))
            .collect()
    }
}

fn build_entity_row(
    id: DocumentSketchId,
    index: i64,
    shape: SketchEntityInspection,
    (names, anchors, placed): (
        &DocumentSketchReferenceIndex,
        &[SketchPoint2D],
        &super::PlacedSketch,
    ),
    scale: f64,
) -> Result<SketchEntityInfo, SketchError> {
    let key = names.entity_key(id, shape.id)?;
    let reference = is_reference_entity(shape.id, anchors, placed.geometry_projections());
    Ok(SketchEntityInfo {
        reference,
        ..entity_info(index, shape, key, scale)?
    })
}

fn is_reference_entity(
    id: crate::sketch::SketchEntityId,
    anchors: &[SketchPoint2D],
    projections: &[super::SketchGeometryProjection],
) -> bool {
    anchors.iter().any(|anchor| anchor.id == id)
        || projections
            .iter()
            .any(|proj| proj.entity == id || proj.points.contains(&id))
}

fn entity_info(
    index: i64,
    shape: SketchEntityInspection,
    reference_key: String,
    scale: f64,
) -> Result<SketchEntityInfo, SketchError> {
    Ok(SketchEntityInfo {
        index,
        id: shape.id.0,
        kind: shape.kind.0.into_owned(),
        construction: shape.construction,
        points: Some(scale_points(&shape.points, scale)?),
        radius: centimetres(shape.radius, scale)?,
        reference_key,
        moveable_status: movement_name(shape.movement)?.into(),
        fit_method: fit_method_name(shape.fit_method)?.into(),
        ..Default::default()
    })
}

fn scale_points(points: &[[f64; 2]], scale: f64) -> Result<Vec<Option<Vec<f64>>>, SketchError> {
    points.iter().map(|p| scale_point(p, scale)).collect()
}

fn scale_point(point: &[f64; 2], scale: f64) -> Result<Option<Vec<f64>>, SketchError> {
    point
        .map(|value| centimetres(value, scale))
        .into_iter()
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}

fn centimetres(value: f64, scale: f64) -> Result<f64, SketchError> {
    let converted = value * scale;
    if converted.is_finite() {
        return Ok(converted);
    }
    Err(SketchError::Definition(format!(
        "sketch length {value:?} at scale {scale:?}: expected finite centimetres"
    )))
}

fn movement_name(status: GeometryMoveableStatus) -> Result<&'static str, SketchError> {
    match status {
        MOVEABLE_FREE => Ok("freeToMove"),
        MOVEABLE_FIXED => Ok("fixed"),
        MOVEABLE_BY_DIMENSION_CHANGE => Ok("byDimensionChange"),
        _ => Err(SketchError::Definition(format!(
            "sketch movement {status:?}: expected free, fixed, or by dimension change"
        ))),
    }
}

fn fit_method_name(method: Option<SplineFitMethod>) -> Result<&'static str, SketchError> {
    match method {
        None => Ok(""),
        Some(SPLINE_FIT_SMOOTH) => Ok("smooth"),
        Some(SPLINE_FIT_CHORD) => Ok("chord"),
        Some(SPLINE_FIT_SWEET) => Ok("sweet"),
        Some(other) => Err(SketchError::Definition(format!(
            "spline fit method {other:?}: expected smooth, chord, or sweet"
        ))),
    }
}
