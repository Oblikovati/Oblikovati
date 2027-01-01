// SPDX-License-Identifier: GPL-2.0-only
//! What the panel of Project tells about its target and its vector: the body, the selected object,
//! and the direction (#4405).
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{CurveProjection, ProjectionVector, SurfacingInputRefs},
        work_axis::{WorkAxisReference, WorkAxisReferenceExt},
    },
    kernel::curve_projection::ProjectionRule,
};

/// The target, the selected object, and the unit direction of a projection. A projection along the
/// normals has no vector, and other features give no line. The target is always a whole body, thus
/// its line has the name of the feature that made the body.
///
/// # Example
/// `let lines = vector_lines(doc, &evaluated, id); // "Direction: 0.000, 0.000, -1.000"`
pub(crate) fn vector_lines(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    id: FeatureId,
) -> Vec<String> {
    let feature = doc.features().get(id).ok();
    let projection = feature.and_then(|it| match it.definition() {
        PartFeatureDefinition::Surfacing(made) => Some((made, made.curve_projection()?)),
        _ => None,
    });
    projection.map_or_else(Vec::new, |(made, projection)| {
        let lines = [
            target_line(doc, made.input_refs()),
            object_line(doc, projection),
            direction_line(evaluated, projection),
        ];
        lines.into_iter().flatten().collect()
    })
}

fn target_line(doc: &PartDocument, refs: &SurfacingInputRefs) -> Option<String> {
    let id = refs.body_refs.first()?.bound_feature_id()?;
    let name = doc.features().get(id).ok()?.name();
    Some(format!("Target: body {name}"))
}

fn object_line(doc: &PartDocument, projection: &CurveProjection) -> Option<String> {
    let is_picked = projection.vector == ProjectionVector::Picked;
    let name = match projection.picked.filter(|_| is_picked)? {
        WorkAxisReference::OriginX => "X Axis",
        WorkAxisReference::OriginY => "Y Axis",
        WorkAxisReference::OriginZ => "Z Axis",
        WorkAxisReference::Feature(id) => doc.features().get(id).ok()?.name(),
    };
    Some(format!("Vector: {name}"))
}

fn direction_line(evaluated: &EvaluatedPart, projection: &CurveProjection) -> Option<String> {
    let datums = evaluated.evaluation().datum_evaluation();
    let rule = projection.rule(|axis| {
        let line = axis.line(&datums).map_err(|cause| cause.to_string())?;
        Ok(line.direction())
    });
    let ProjectionRule::Along { direction, .. } = rule.ok()? else {
        return None;
    };
    // The sum with zero removes the sign of a negative zero.
    let [x, y, z] = direction.map(|part| part + 0.0);
    Some(format!("Direction: {x:.3}, {y:.3}, {z:.3}"))
}
