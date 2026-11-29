// SPDX-License-Identifier: GPL-2.0-only
//! Dimension orientation, arc dimension type parsing, and duplicate-dimension detection.
use oblikovati_api::{
    types::{
        DIM_CONSTRAINT_ARC_LENGTH, DIM_CONSTRAINT_DIAMETER, DIM_CONSTRAINT_DISTANCE,
        DIM_CONSTRAINT_OFFSET, DIM_CONSTRAINT_RADIUS, DimensionConstraintKind,
    },
    wire::AddDimensionArgs,
};
use oblikovati_model::sketch::{DistanceMeasure, PlanarConstraint, Sketch2D, SketchEntityId};

pub(crate) fn duplicate_linear_dimension(geometry: &Sketch2D, request: &AddDimensionArgs) -> bool {
    if request.kind == DIM_CONSTRAINT_DIAMETER.0.as_ref()
        && let Some(&[curve]) = request.entities.as_deref()
    {
        let target = SketchEntityId(curve);
        return geometry.constraints().iter().any(|row| {
            !geometry.dimension_is_reference(row.id).unwrap_or(false)
                && matches!(
                    row.relation,
                    PlanarConstraint::Diameter { curve, .. }
                        | PlanarConstraint::Radius { curve, .. }
                        if curve == target
                )
        });
    }
    let Some([first, second]) = request
        .entities
        .as_deref()
        .and_then(|ids| <[u64; 2]>::try_from(ids).ok())
    else {
        return false;
    };
    let (a, b) = (SketchEntityId(first), SketchEntityId(second));
    if request.kind == DIM_CONSTRAINT_DISTANCE.0.as_ref() {
        let wanted = dimension_distance_measure(&request.orientation);
        return geometry.constraints().iter().any(|row| {
            matches!(
                row.relation,
                PlanarConstraint::Distance { points, measure, .. }
                    if measure == wanted && (points == [a, b] || points == [b, a])
            )
        });
    }
    if request.kind == DIM_CONSTRAINT_OFFSET.0.as_ref() {
        return geometry.constraints().iter().any(|row| {
            matches!(
                row.relation,
                PlanarConstraint::Offset { point, line, .. } if point == a && line == b
            )
        });
    }
    false
}

pub(crate) fn orientation_name(measure: DistanceMeasure) -> &'static str {
    match measure {
        DistanceMeasure::Horizontal => "horizontal",
        DistanceMeasure::Vertical => "vertical",
        DistanceMeasure::Aligned => "aligned",
    }
}

pub(crate) fn parse_orientation(name: &str) -> Result<DistanceMeasure, String> {
    match name {
        "horizontal" => Ok(DistanceMeasure::Horizontal),
        "vertical" => Ok(DistanceMeasure::Vertical),
        "aligned" => Ok(DistanceMeasure::Aligned),
        _ => Err(format!(
            "dimension orientation {name:?}: expected aligned, horizontal, or vertical"
        )),
    }
}

pub(crate) fn parse_arc_type(name: &str) -> Result<DimensionConstraintKind, String> {
    match name {
        "radius" => Ok(DIM_CONSTRAINT_RADIUS),
        "diameter" => Ok(DIM_CONSTRAINT_DIAMETER),
        "arc_length" => Ok(DIM_CONSTRAINT_ARC_LENGTH),
        _ => Err(format!(
            "arc dimension type {name:?}: expected radius, diameter, or arc_length"
        )),
    }
}

pub(super) fn arc_type_name(kind: &DimensionConstraintKind) -> &'static str {
    if *kind == DIM_CONSTRAINT_DIAMETER {
        "diameter"
    } else if *kind == DIM_CONSTRAINT_ARC_LENGTH {
        "arc_length"
    } else {
        "radius"
    }
}

pub(super) fn dimension_distance_measure(orientation: &str) -> DistanceMeasure {
    match orientation {
        "horizontal" => DistanceMeasure::Horizontal,
        "vertical" => DistanceMeasure::Vertical,
        _ => DistanceMeasure::Aligned,
    }
}
