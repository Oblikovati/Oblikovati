// SPDX-License-Identifier: GPL-2.0-only
//! Geometric trim planning for 2D sketch curves using Martensite planar intersections.
use super::{
    ResolvedSketchCurve, SketchCurveFailure, SketchIntersectionOptionsV1, SketchLineDomain, shape,
};
use crate::planar_curve::{PlanarIntersectionOptions, intersect_planar_curves};
use oblikovati_model::sketch::{
    OwnedSketchGeometry, Sketch2D, SketchArc2D, SketchCircle2D, SketchEntityId, SketchLine2D,
    SketchLineEnd, SketchTrimEdit,
};
use std::f64::consts::TAU;

const PARAM_TOLERANCE: f64 = 1e-6;
const ANGLE_TOLERANCE: f64 = 1e-6;

/// Default intersection tolerances for interactive sketch curve trimming.
pub fn default_trim_options() -> SketchIntersectionOptionsV1 {
    SketchIntersectionOptionsV1 {
        intersection: PlanarIntersectionOptions {
            confusion_tolerance: 1e-6,
            intersection_tolerance: 1e-6,
            maximum_point_residual: 1e-4,
        },
        maximum_endpoint_residual: 1e-4,
    }
}

/// Plan a trim edit for the picked portion of a sketch curve, or `None` when no boundary splits it.
/// Example: `plan_sketch_trim(&sketch, curve, pick, default_trim_options())?;`.
pub fn plan_sketch_trim(
    sketch: &Sketch2D,
    entity: SketchEntityId,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchTrimEdit>, SketchCurveFailure> {
    let index = sketch.read_index();
    let geometry = index
        .entity(entity)
        .map_err(|cause| SketchCurveFailure::model(entity, cause))?;
    match geometry {
        OwnedSketchGeometry::Line(line) => plan_line_trim(sketch, line, pick, options),
        OwnedSketchGeometry::Circle(circle) => plan_circle_trim(sketch, circle, pick, options),
        OwnedSketchGeometry::Arc(arc) => plan_arc_trim(sketch, arc, pick, options),
        _ => Ok(None),
    }
}

fn collect_intersection_points(
    sketch: &Sketch2D,
    entity: SketchEntityId,
    options: SketchIntersectionOptionsV1,
) -> Result<Vec<[f64; 2]>, SketchCurveFailure> {
    let index = sketch.read_index();
    let source = shape::resolve(
        &index,
        entity,
        SketchLineDomain::Segment,
        options.maximum_endpoint_residual,
    )?;
    let targets = trim_targets(&index, entity, options.maximum_endpoint_residual)?;
    let mut hits = Vec::new();
    for target in targets {
        let report =
            intersect_planar_curves(&source.definition, &target.definition, options.intersection)
                .map_err(|cause| SketchCurveFailure::curve(target.entity, cause))?;
        for point in report.points {
            hits.push(point.position);
        }
        for overlap in report.overlaps {
            if let Some(first) = overlap.first {
                hits.push(first.position);
            }
            if let Some(last) = overlap.last {
                hits.push(last.position);
            }
        }
    }
    Ok(hits)
}

fn trim_targets(
    sketch: &oblikovati_model::sketch::SketchReadIndex<'_>,
    source: SketchEntityId,
    limit: f64,
) -> Result<Vec<ResolvedSketchCurve>, SketchCurveFailure> {
    let mut targets = Vec::new();
    for entity in sketch
        .entity_ids()
        .iter()
        .copied()
        .filter(|id| *id != source)
    {
        if matches!(
            sketch.entity(entity),
            Ok(OwnedSketchGeometry::Point(_) | OwnedSketchGeometry::Text(_))
        ) {
            continue;
        }
        targets.push(shape::resolve(
            sketch,
            entity,
            SketchLineDomain::Segment,
            limit,
        )?);
    }
    targets.sort_by_key(|target| target.entity);
    Ok(targets)
}

fn plan_line_trim(
    sketch: &Sketch2D,
    line: SketchLine2D,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchTrimEdit>, SketchCurveFailure> {
    let start = sketch
        .point(line.endpoints[0])
        .map_err(|cause| SketchCurveFailure::model(line.id, cause))?
        .position;
    let end = sketch
        .point(line.endpoints[1])
        .map_err(|cause| SketchCurveFailure::model(line.id, cause))?
        .position;
    let dx = end[0] - start[0];
    let dy = end[1] - start[1];
    let length = dx.hypot(dy);
    if length <= PARAM_TOLERANCE {
        return Ok(None);
    }
    let dir = [dx / length, dy / length];
    let project = |p: [f64; 2]| (p[0] - start[0]) * dir[0] + (p[1] - start[1]) * dir[1];
    let mut splits = Vec::new();
    for hit in collect_intersection_points(sketch, line.id, options)? {
        let t = project(hit);
        if t > PARAM_TOLERANCE && t < length - PARAM_TOLERANCE {
            splits.push(t);
        }
    }
    dedup_sorted(&mut splits, PARAM_TOLERANCE);
    if splits.is_empty() {
        return Ok(None);
    }
    let pick_t = project(pick).clamp(0.0, length);
    let (low, high) = bracket_interval(0.0, length, &splits, pick_t);
    let point_at = |t: f64| [start[0] + dir[0] * t, start[1] + dir[1] * t];
    if low <= PARAM_TOLERANCE {
        return Ok(Some(SketchTrimEdit::ShortenLine {
            line: line.id,
            end: SketchLineEnd::First,
            position: point_at(high),
        }));
    }
    if high >= length - PARAM_TOLERANCE {
        return Ok(Some(SketchTrimEdit::ShortenLine {
            line: line.id,
            end: SketchLineEnd::Last,
            position: point_at(low),
        }));
    }
    Ok(Some(SketchTrimEdit::SplitRemoveLine {
        line: line.id,
        gap: [point_at(low), point_at(high)],
    }))
}

fn plan_circle_trim(
    sketch: &Sketch2D,
    circle: SketchCircle2D,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchTrimEdit>, SketchCurveFailure> {
    let center = sketch
        .point(circle.center)
        .map_err(|cause| SketchCurveFailure::model(circle.id, cause))?
        .position;
    let mut angles = Vec::new();
    for hit in collect_intersection_points(sketch, circle.id, options)? {
        angles.push(normalized_angle(center, hit));
    }
    dedup_cyclic_angles(&mut angles, ANGLE_TOLERANCE);
    if angles.len() < 2 {
        return Ok(None);
    }
    let pick_angle = normalized_angle(center, pick);
    let (remove_start, remove_end) = bracket_cyclic(&angles, pick_angle);
    let point_at = |angle: f64| {
        [
            center[0] + circle.radius * angle.cos(),
            center[1] + circle.radius * angle.sin(),
        ]
    };
    Ok(Some(SketchTrimEdit::CircleToArc {
        circle: circle.id,
        start: point_at(remove_end),
        end: point_at(remove_start),
        counter_clockwise: true,
    }))
}

fn plan_arc_trim(
    sketch: &Sketch2D,
    arc: SketchArc2D,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchTrimEdit>, SketchCurveFailure> {
    let center = sketch
        .point(arc.center)
        .map_err(|cause| SketchCurveFailure::model(arc.id, cause))?
        .position;
    let start_pos = sketch
        .point(arc.start)
        .map_err(|cause| SketchCurveFailure::model(arc.id, cause))?
        .position;
    let end_pos = sketch
        .point(arc.end)
        .map_err(|cause| SketchCurveFailure::model(arc.id, cause))?
        .position;
    let radius = (start_pos[0] - center[0]).hypot(start_pos[1] - center[1]);
    if radius <= PARAM_TOLERANCE {
        return Ok(None);
    }
    let start_angle = normalized_angle(center, start_pos);
    let end_angle = normalized_angle(center, end_pos);
    let span = sweep_delta(start_angle, end_angle, arc.counter_clockwise);
    if span <= ANGLE_TOLERANCE {
        return Ok(None);
    }
    let mut splits = Vec::new();
    for hit in collect_intersection_points(sketch, arc.id, options)? {
        let tau = sweep_delta(
            start_angle,
            normalized_angle(center, hit),
            arc.counter_clockwise,
        );
        if tau > ANGLE_TOLERANCE && tau < span - ANGLE_TOLERANCE {
            splits.push(tau);
        }
    }
    dedup_sorted(&mut splits, ANGLE_TOLERANCE);
    if splits.is_empty() {
        return Ok(None);
    }
    let pick_tau = sweep_delta(
        start_angle,
        normalized_angle(center, pick),
        arc.counter_clockwise,
    )
    .clamp(0.0, span);
    let (low, high) = bracket_interval(0.0, span, &splits, pick_tau);
    let sign = if arc.counter_clockwise { 1.0 } else { -1.0 };
    let point_at = |tau: f64| {
        let angle = start_angle + sign * tau;
        [
            center[0] + radius * angle.cos(),
            center[1] + radius * angle.sin(),
        ]
    };
    if low <= ANGLE_TOLERANCE {
        return Ok(Some(SketchTrimEdit::ShortenArc {
            arc: arc.id,
            replace_start: true,
            position: point_at(high),
        }));
    }
    if high >= span - ANGLE_TOLERANCE {
        return Ok(Some(SketchTrimEdit::ShortenArc {
            arc: arc.id,
            replace_start: false,
            position: point_at(low),
        }));
    }
    Ok(Some(SketchTrimEdit::SplitRemoveArc {
        arc: arc.id,
        gap: [point_at(low), point_at(high)],
    }))
}

fn normalized_angle(center: [f64; 2], point: [f64; 2]) -> f64 {
    (point[1] - center[1])
        .atan2(point[0] - center[0])
        .rem_euclid(TAU)
}

fn sweep_delta(start: f64, target: f64, counter_clockwise: bool) -> f64 {
    if counter_clockwise {
        (target - start).rem_euclid(TAU)
    } else {
        (start - target).rem_euclid(TAU)
    }
}

fn dedup_sorted(values: &mut Vec<f64>, tolerance: f64) {
    values.sort_by(f64::total_cmp);
    let mut unique: Vec<f64> = Vec::with_capacity(values.len());
    for value in values.iter().copied() {
        if unique
            .last()
            .is_none_or(|previous| (value - previous).abs() > tolerance)
        {
            unique.push(value);
        }
    }
    *values = unique;
}

fn dedup_cyclic_angles(angles: &mut Vec<f64>, tolerance: f64) {
    dedup_sorted(angles, tolerance);
    if angles.len() >= 2
        && let (Some(&first), Some(&last)) = (angles.first(), angles.last())
        && (TAU - last + first) <= tolerance
    {
        angles.pop();
    }
}

fn bracket_interval(start: f64, end: f64, splits: &[f64], pick: f64) -> (f64, f64) {
    let mut low = start;
    for &split in splits {
        if pick < split {
            return (low, split);
        }
        low = split;
    }
    (low, end)
}

fn bracket_cyclic(angles: &[f64], pick: f64) -> (f64, f64) {
    for pair in angles.windows(2) {
        if pick >= pair[0] && pick <= pair[1] {
            return (pair[0], pair[1]);
        }
    }
    let last = angles[angles.len() - 1];
    let first = angles[0];
    (last, first)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossed_circle_trims_upper_half_to_lower_arc() {
        let mut sketch = Sketch2D::default();
        let center = SketchEntityId(1);
        let circle = SketchEntityId(2);
        let p0 = SketchEntityId(3);
        let p1 = SketchEntityId(4);
        let line = SketchEntityId(5);
        sketch.add_defining_point(center, [0.0, 0.0]).unwrap();
        sketch.add_circle(circle, center, 0.41875).unwrap();
        sketch.add_defining_point(p0, [-0.6, 0.0]).unwrap();
        sketch.add_defining_point(p1, [0.6, 0.0]).unwrap();
        sketch.add_line(line, [p0, p1]).unwrap();
        let edit = plan_sketch_trim(&sketch, circle, [0.0, 0.41875], default_trim_options())
            .unwrap()
            .expect("expected circle trim");
        match edit {
            SketchTrimEdit::CircleToArc {
                circle: id,
                start,
                end,
                counter_clockwise,
            } => {
                assert_eq!(id, circle);
                assert!(counter_clockwise);
                assert!((start[0] + 0.41875).abs() < 1e-6);
                assert!(start[1].abs() < 1e-6);
                assert!((end[0] - 0.41875).abs() < 1e-6);
                assert!(end[1].abs() < 1e-6);
            }
            other => panic!("unexpected edit {other:?}"),
        }
    }

    #[test]
    fn controlled_line_trims_right_portion_between_boundaries() {
        let mut sketch = Sketch2D::default();
        let ids: Vec<_> = (1..=9).map(SketchEntityId).collect();
        sketch.add_defining_point(ids[0], [0.0, 0.0]).unwrap();
        sketch.add_defining_point(ids[1], [1.7022, 0.0]).unwrap();
        sketch.add_line(ids[2], [ids[0], ids[1]]).unwrap();
        sketch.add_defining_point(ids[3], [1.2767, -0.5]).unwrap();
        sketch.add_defining_point(ids[4], [1.2767, 0.5]).unwrap();
        sketch.add_line(ids[5], [ids[3], ids[4]]).unwrap();
        sketch.add_defining_point(ids[6], [1.7022, -0.5]).unwrap();
        sketch.add_defining_point(ids[7], [1.7022, 0.5]).unwrap();
        sketch.add_line(ids[8], [ids[6], ids[7]]).unwrap();
        let edit = plan_sketch_trim(&sketch, ids[2], [1.5, 0.0], default_trim_options())
            .unwrap()
            .expect("expected line trim");
        match edit {
            SketchTrimEdit::ShortenLine {
                line,
                end,
                position,
            } => {
                assert_eq!(line, ids[2]);
                assert_eq!(end, SketchLineEnd::Last);
                assert!((position[0] - 1.2767).abs() < 1e-6);
                assert!(position[1].abs() < 1e-6);
            }
            other => panic!("unexpected edit {other:?}"),
        }
    }
}
