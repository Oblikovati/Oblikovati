// SPDX-License-Identifier: GPL-2.0-only
//! The tangent and the curvature of a curve at one of its ends, as the Smooth relation sees them.
use super::{
    super::{Sketch2D, SketchEntityId, SketchError},
    SmoothCurveKind, curve_kind, curve_kinematics, curve_points,
};
use oblikovati_solve::{ad::DualNumber, residual::ResidualError};

/// The unit tangent that leaves `curve` at one of its ends, and the signed curvature there. They
/// are the values that the Smooth relation compares.
/// Example: `outward_shape(&sketch, arc, true)?`.
pub(in crate::sketch) fn outward_shape(
    sketch: &Sketch2D,
    curve: SketchEntityId,
    at_end: bool,
) -> Result<([f64; 2], f64), SketchError> {
    let mut places = Vec::new();
    for point in curve_points(sketch, curve, at_end)? {
        places.extend(sketch.point(point)?.position);
    }
    let kind = curve_kind(sketch, curve, at_end)?;
    shape_at(&places, kind).map_err(|cause| {
        SketchError::Definition(format!(
            "curve {curve:?} at its end: expected a tangent and a curvature: {cause}"
        ))
    })
}

fn shape_at(places: &[f64], kind: SmoothCurveKind) -> Result<([f64; 2], f64), ResidualError> {
    let constants = places.iter().copied().map(DualNumber::constant);
    let constants = constants.collect::<Result<Vec<_>, _>>()?;
    let (tangent, curvature) = curve_kinematics(&constants, kind, true)?;
    let [x, y] = tangent.components();
    Ok(([x.value(), y.value()], curvature.value()))
}
