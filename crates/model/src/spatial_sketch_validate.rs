// SPDX-License-Identifier: GPL-2.0-only
//! Geometry validation helpers for `SpatialSketch`.
use std::collections::BTreeSet;

use super::{
    SpatialSketchArc, SpatialSketchAxisConstraint, SpatialSketchCoincident, SpatialSketchHelix,
    SpatialSketchLengthAnnotation, SpatialSketchLine, SpatialSketchPoint,
    SpatialSketchRadiusAnnotation, constraints,
};
use crate::sketch::SketchEntityId;

#[allow(clippy::too_many_arguments)]
pub(super) fn validate_geometry(
    points: &[SpatialSketchPoint],
    lines: &[SpatialSketchLine],
    arcs: &[SpatialSketchArc],
    center_points: &[SketchEntityId],
    helices: &[SpatialSketchHelix],
    constraints_list: &[SpatialSketchCoincident],
    axis_constraints: &[SpatialSketchAxisConstraint],
    annotations: &[SpatialSketchLengthAnnotation],
    radius_annotations: &[SpatialSketchRadiusAnnotation],
) -> Result<(), String> {
    let mut identities = BTreeSet::new();
    for point in points {
        validate_identity(&mut identities, point.id)?;
        if !point.position.iter().all(|value| value.is_finite()) {
            return Err(format!(
                "spatial point {:?} position {:?}: expected three finite coordinates",
                point.id, point.position
            ));
        }
    }
    let point_ids = identities.clone();
    for &cp in center_points {
        if !point_ids.contains(&cp) {
            return Err(format!(
                "spatial center point {cp:?}: expected a point in the same sketch"
            ));
        }
    }
    let mut line_ids = BTreeSet::new();
    for line in lines {
        validate_identity(&mut identities, line.id)?;
        validate_line_endpoints(line, &point_ids)?;
        line_ids.insert(line.id);
    }
    let mut arc_ids = BTreeSet::new();
    for arc in arcs {
        validate_identity(&mut identities, arc.id)?;
        arc.validate(&point_ids)?;
        arc_ids.insert(arc.id);
    }
    for helix in helices {
        validate_identity(&mut identities, helix.id)?;
        helix.validate()?;
    }
    constraints::validate_constraints(
        constraints_list,
        axis_constraints,
        annotations,
        radius_annotations,
        &point_ids,
        &line_ids,
        &arc_ids,
        &mut identities,
    )
}

fn validate_identity(
    seen: &mut BTreeSet<SketchEntityId>,
    id: SketchEntityId,
) -> Result<(), String> {
    if id.0 == 0 || !seen.insert(id) {
        return Err(format!(
            "spatial sketch entity {id:?}: expected a unique nonzero identity"
        ));
    }
    Ok(())
}

fn validate_line_endpoints(
    line: &SpatialSketchLine,
    points: &BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    for endpoint in line.endpoints {
        if !points.contains(&endpoint) {
            return Err(format!(
                "spatial line {:?} endpoint {endpoint:?}: expected a point in the same sketch",
                line.id
            ));
        }
    }
    Ok(())
}
