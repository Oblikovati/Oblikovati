// SPDX-License-Identifier: GPL-2.0-only
//! Line at Angle: a line from a point, with an angle to a line of the part (#4405).
use super::{
    super::{curve_input::CurveInputs, source_args::SourceArgs},
    KIND_KEYPOINT_CURVE,
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::surfacing_feature::KeypointShape,
    features::{spec::prelude::eval_angle_expr_rad, wire_helpers::wire_err},
    surfacing::NurbsCurve3D,
    tolerances::{CONFUSION_TOL, PART_POLICY_ANGULAR_TOL},
    vec3::{add, cross, dot, norm, normalize, scale, sub},
};
use oblikovati_foundation::DomainError;
use serde_json::Value;

const PLANE_NORMAL: [f64; 3] = [0.0, 0.0, 1.0];

/// The line from `start`. Its angle is counterclockwise from the line of the argument `curve`.
pub(super) fn line_at_angle(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
    start: [f64; 3],
) -> Result<KeypointShape, DomainError> {
    let kind = KIND_KEYPOINT_CURVE;
    let source = SourceArgs { args, kind };
    let reference = CurveInputs::new(doc, eval, args, kind).curve("curve")?;
    let along = direction_of(&reference);
    let along = along.map_err(|cause| wire_err(source.label("curve"), cause))?;
    let angle = source.text("angle").unwrap_or_default();
    let angle = eval_angle_expr_rad(doc, angle, &source.label("angle"), 0.0)?;
    let length = source.length(doc, "length")?;
    Ok(KeypointShape::Line {
        start,
        end: add(start, scale(turned(along, angle), length)),
        degree: super::wire_add::line_degree(source)?,
    })
}

/// Turn a direction of the XY plane by `angle` in radians.
fn turned(along: [f64; 3], angle: f64) -> [f64; 3] {
    let (sin, cos) = angle.sin_cos();
    add(scale(along, cos), scale(cross(PLANE_NORMAL, along), sin))
}

/// The direction of a straight curve that is parallel to the XY plane.
fn direction_of(curve: &NurbsCurve3D) -> Result<[f64; 3], String> {
    let poles = &curve.control_points;
    let chord = sub(poles[poles.len() - 1], poles[0]);
    let along = normalize(chord, CONFUSION_TOL).ok_or("Pick a line: the curve is closed")?;
    let beside = |pole: &[f64; 3]| norm(cross(sub(*pole, poles[0]), along));
    if poles.iter().any(|pole| beside(pole) > CONFUSION_TOL) {
        return Err("Pick a line: the curve is not straight".into());
    }
    if dot(along, PLANE_NORMAL).abs() > PART_POLICY_ANGULAR_TOL {
        return Err(format!(
            "direction {along:?}: expected a line parallel to the XY plane"
        ));
    }
    Ok(along)
}
