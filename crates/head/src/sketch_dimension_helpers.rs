// SPDX-License-Identifier: GPL-2.0-only
//! Duplicate detection, orientation/type parsing, and midpoint hit helpers for sketch dimensions.
use oblikovati_api::{
    types::{
        DIM_CONSTRAINT_ANGLE, DIM_CONSTRAINT_ARC_LENGTH, DIM_CONSTRAINT_DIAMETER,
        DIM_CONSTRAINT_DISTANCE, DIM_CONSTRAINT_OFFSET, DIM_CONSTRAINT_RADIUS,
        DimensionConstraintKind,
    },
    wire::AddDimensionArgs,
};
use oblikovati_model::sketch::{DistanceMeasure, PlanarConstraint, Sketch2D, SketchEntityId};

pub(crate) fn duplicate_linear_dimension(geometry: &Sketch2D, request: &AddDimensionArgs) -> bool {
    if let Some([curve]) = request
        .entities
        .as_deref()
        .and_then(|ids| <[u64; 1]>::try_from(ids).ok())
    {
        let target = SketchEntityId(curve);
        if request.kind == DIM_CONSTRAINT_RADIUS.0.as_ref()
            || request.kind == DIM_CONSTRAINT_DIAMETER.0.as_ref()
        {
            return geometry.constraints().iter().any(|row| {
                !geometry.dimension_is_reference(row.id).unwrap_or(false)
                    && matches!(
                        row.relation,
                        PlanarConstraint::Radius { curve, .. }
                            | PlanarConstraint::Diameter { curve, .. }
                            if curve == target
                    )
            });
        }
        if request.kind == DIM_CONSTRAINT_ARC_LENGTH.0.as_ref() {
            return geometry.constraints().iter().any(|row| {
                !geometry.dimension_is_reference(row.id).unwrap_or(false)
                    && matches!(
                        row.relation,
                        PlanarConstraint::ArcLength { arc, .. } if arc == target
                    )
            });
        }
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
        let wanted = super::dimension_distance_measure(&request.orientation);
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
    if request.kind == DIM_CONSTRAINT_ANGLE.0.as_ref() {
        return geometry.constraints().iter().any(|row| {
            matches!(
                row.relation,
                PlanarConstraint::Angle { lines, .. } if lines == [a, b] || lines == [b, a]
            )
        });
    }
    false
}
pub(crate) fn single_escape_dimension_kind(kind: &str) -> bool {
    kind == DIM_CONSTRAINT_DISTANCE.0.as_ref()
        || kind == DIM_CONSTRAINT_OFFSET.0.as_ref()
        || kind == DIM_CONSTRAINT_RADIUS.0.as_ref()
        || kind == DIM_CONSTRAINT_ANGLE.0.as_ref()
}
pub(crate) fn orientation_name(measure: DistanceMeasure) -> &'static str {
    match measure {
        DistanceMeasure::Horizontal => "horizontal",
        DistanceMeasure::Vertical => "vertical",
        DistanceMeasure::Aligned => "aligned",
    }
}
pub(crate) fn parse_curve_kind(name: &str) -> Result<DimensionConstraintKind, String> {
    if name == DIM_CONSTRAINT_RADIUS.0.as_ref() {
        Ok(DIM_CONSTRAINT_RADIUS)
    } else if name == DIM_CONSTRAINT_DIAMETER.0.as_ref() {
        Ok(DIM_CONSTRAINT_DIAMETER)
    } else if name == DIM_CONSTRAINT_ARC_LENGTH.0.as_ref() {
        Ok(DIM_CONSTRAINT_ARC_LENGTH)
    } else {
        Err(format!(
            "dimension type {name:?}: expected radius, diameter, or arc_length"
        ))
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
pub(crate) fn line_midpoint_hit(
    geometry: &Sketch2D,
    plane: oblikovati_model::sketch::SketchPlane,
    pixel: [i32; 2],
    window: &dyn crate::HeadWindow,
) -> Result<Option<[f64; 2]>, String> {
    let mut best: Option<(f64, [f64; 2])> = None;
    for line in geometry.lines() {
        let [a, b] = line.endpoints;
        let pa = geometry.point(a).map_err(|c| c.to_string())?.position;
        let pb = geometry.point(b).map_err(|c| c.to_string())?.position;
        let mid = [pa[0].midpoint(pb[0]), pa[1].midpoint(pb[1])];
        if let Ok(mid_px) = window.sketch_pixel(plane, mid) {
            let d = (f64::from(mid_px[0]) - f64::from(pixel[0]))
                .hypot(f64::from(mid_px[1]) - f64::from(pixel[1]));
            if d <= 3.5 && best.is_none_or(|(prev, _)| d < prev) {
                best = Some((d, mid));
            }
        }
    }
    for arc in geometry.arcs() {
        let center = geometry
            .point(arc.center)
            .map_err(|c| c.to_string())?
            .position;
        let start = geometry
            .point(arc.start)
            .map_err(|c| c.to_string())?
            .position;
        let end = geometry.point(arc.end).map_err(|c| c.to_string())?.position;
        let radius = (start[0] - center[0]).hypot(start[1] - center[1]);
        if !radius.is_finite() || radius <= 1e-9 {
            continue;
        }
        let a0 = (start[1] - center[1]).atan2(start[0] - center[0]);
        let a1 = (end[1] - center[1]).atan2(end[0] - center[0]);
        let mut sweep = a1 - a0;
        if arc.counter_clockwise {
            if sweep <= 0. {
                sweep += std::f64::consts::TAU;
            }
        } else if sweep >= 0. {
            sweep -= std::f64::consts::TAU;
        }
        let mid_angle = a0 + sweep * 0.5;
        let mid = [
            center[0] + radius * mid_angle.cos(),
            center[1] + radius * mid_angle.sin(),
        ];
        if let Ok(mid_px) = window.sketch_pixel(plane, mid) {
            let d = (f64::from(mid_px[0]) - f64::from(pixel[0]))
                .hypot(f64::from(mid_px[1]) - f64::from(pixel[1]));
            if d <= 3.5 && best.is_none_or(|(prev, _)| d < prev) {
                best = Some((d, mid));
            }
        }
    }
    Ok(best.map(|(_, mid)| mid))
}
