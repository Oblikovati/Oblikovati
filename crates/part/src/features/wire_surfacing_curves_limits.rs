// SPDX-License-Identifier: GPL-2.0-only
//! The conditions between the continuity of an attachment, the curve that it is on, and the degree
//! of the new curve (#4405).

use crate::{
    document::PartDocument,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingGeometryRef, SurfacingOperation},
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing_curves_snap::{ResolvedCurveSnap, snap_derivative_rank},
    },
    surfacing::{ContinuityOrder, NurbsCurve3D},
    tolerances::{CONFUSION_TOL, SINGULARITY_TOL},
    vec3::{dist, dot, normalize, scale, sub},
};
use oblikovati_foundation::DomainError;

/// A straight curve has no curvature that an attachment could follow, thus more than G1 is refused
/// there. An edge of a surface is also straight at times, but its surface has a curvature.
pub(in crate::features) fn require_curved_parent(
    doc: &PartDocument,
    (curve, reference): (&NurbsCurve3D, Option<&SurfacingGeometryRef>),
    continuity: ContinuityOrder,
    label: &str,
) -> Result<(), DomainError> {
    let name = match continuity {
        ContinuityOrder::G2Curvature => "G2",
        ContinuityOrder::G3CurvatureRate => "G3",
        _ => return Ok(()),
    };
    if !is_free_curve(doc, reference) || !is_straight(curve) {
        return Ok(());
    }
    let expected = "at most G1 at a straight curve, which has no curvature to follow";
    Err(wire_err(format!("{label} {name}"), expected))
}

fn is_free_curve(doc: &PartDocument, reference: Option<&SurfacingGeometryRef>) -> bool {
    match reference {
        Some(SurfacingGeometryRef::SketchCurve { .. }) => true,
        Some(SurfacingGeometryRef::ModelEdge { feature_id, .. }) => {
            let feature = feature_id.and_then(|id| doc.features().get(id).ok());
            feature.is_some_and(|it| makes_curve(it.definition()))
        }
        _ => false,
    }
}

fn makes_curve(definition: &PartFeatureDefinition) -> bool {
    let PartFeatureDefinition::Surfacing(surface) = definition else {
        return false;
    };
    matches!(surface.operation(), SurfacingOperation::Curve3D { .. })
}

fn is_straight(curve: &NurbsCurve3D) -> bool {
    let points = &curve.control_points;
    let from = points[0];
    let far = points
        .iter()
        .max_by(|a, b| dist(**a, from).total_cmp(&dist(**b, from)));
    let Some(along) = far.and_then(|far| normalize(sub(*far, from), SINGULARITY_TOL)) else {
        return false;
    };
    points.iter().all(|point| {
        let to = sub(*point, from);
        dist(to, scale(along, dot(to, along))) <= CONFUSION_TOL
    })
}

/// One span of the degree `first + last + 1` has enough control points for the conditions at both
/// ends. The degree 0 lets the application choose.
pub(in crate::features) fn require_degree_for_ends(
    degree: i64,
    ends: [Option<&ResolvedCurveSnap>; 2],
    label: &str,
) -> Result<(), DomainError> {
    let ranks = ends.map(snap_derivative_rank);
    let least = ranks[0] + ranks[1] + 1;
    if degree <= 0 || usize::try_from(degree).is_ok_and(|degree| degree >= least) {
        return Ok(());
    }
    let [first, last] = ranks;
    Err(wire_err(
        format!("{label} {degree}"),
        format!("at least {least} for G{first} at the start and G{last} at the end"),
    ))
}

#[cfg(test)]
#[path = "wire_surfacing_curves_limits_tests.rs"]
mod tests;
