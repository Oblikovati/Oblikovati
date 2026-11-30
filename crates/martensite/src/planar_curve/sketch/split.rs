// SPDX-License-Identifier: GPL-2.0-only
//! Geometric split planning for 2D sketch curves using Martensite planar intersections.
use super::{
    ResolvedSketchCurve, SketchCurveFailure, SketchIntersectionOptionsV1, SketchLineDomain, shape,
};
use crate::planar_curve::{PlanarIntersectionOptions, intersect_planar_curves};
use oblikovati_model::sketch::{
    OwnedSketchGeometry, Sketch2D, SketchArc2D, SketchCircle2D, SketchEntityId, SketchLine2D,
    SketchSplitEdit,
};
use std::f64::consts::TAU;

const PARAM_TOLERANCE: f64 = 1e-6;
const ANGLE_TOLERANCE: f64 = 1e-6;
const POINT_PICK_SNAP: f64 = 2e-2;

/// Planned split mutation together with its visible split marker positions.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchSplitPlan {
    pub edit: SketchSplitEdit,
    pub markers: Vec<[f64; 2]>,
}

/// Default intersection tolerances for interactive sketch curve splitting.
pub fn default_split_options() -> SketchIntersectionOptionsV1 {
    SketchIntersectionOptionsV1 {
        intersection: PlanarIntersectionOptions {
            confusion_tolerance: 1e-6,
            intersection_tolerance: 1e-6,
            maximum_point_residual: 1e-4,
        },
        maximum_endpoint_residual: 1e-4,
    }
}

/// Plan a split edit for the picked portion of a sketch curve, or `None` when not splittable.
/// Example: `plan_sketch_split(&sketch, curve, pick, default_split_options())?;`.
pub fn plan_sketch_split(
    sketch: &Sketch2D,
    entity: SketchEntityId,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchSplitPlan>, SketchCurveFailure> {
    let index = sketch.read_index();
    let geometry = index
        .entity(entity)
        .map_err(|cause| SketchCurveFailure::model(entity, cause))?;
    match geometry {
        OwnedSketchGeometry::Line(line) => plan_line_split(sketch, line, pick, options),
        OwnedSketchGeometry::Circle(circle) => plan_circle_split(sketch, circle, pick, options),
        OwnedSketchGeometry::Arc(arc) => plan_arc_split(sketch, arc, pick, options),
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
    let targets = split_targets(&index, entity, options.maximum_endpoint_residual)?;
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

fn split_targets(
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

fn independent_points(sketch: &Sketch2D) -> Vec<[f64; 2]> {
    let index = sketch.read_index();
    index
        .entity_ids()
        .iter()
        .copied()
        .filter_map(|id| match index.entity(id) {
            Ok(OwnedSketchGeometry::Point(point)) => Some(point.position),
            _ => None,
        })
        .collect()
}

fn plan_line_split(
    sketch: &Sketch2D,
    line: SketchLine2D,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchSplitPlan>, SketchCurveFailure> {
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
    let perp = |p: [f64; 2]| ((p[0] - start[0]) * dir[1] - (p[1] - start[1]) * dir[0]).abs();
    let point_at = |t: f64| [start[0] + dir[0] * t, start[1] + dir[1] * t];

    let mut splits = Vec::new();
    for hit in collect_intersection_points(sketch, line.id, options)? {
        let t = project(hit);
        if t > PARAM_TOLERANCE && t < length - PARAM_TOLERANCE {
            splits.push(t);
        }
    }
    dedup_sorted(&mut splits, PARAM_TOLERANCE);
    let pick_t = project(pick).clamp(0.0, length);

    if splits.is_empty() {
        let snapped = independent_points(sketch)
            .into_iter()
            .filter_map(|point| {
                let t = project(point);
                (t > PARAM_TOLERANCE
                    && t < length - PARAM_TOLERANCE
                    && perp(point) <= options.maximum_endpoint_residual
                    && (pick_t - t).abs() <= POINT_PICK_SNAP)
                    .then_some(t)
            })
            .min_by(|a, b| (pick_t - a).abs().total_cmp(&(pick_t - b).abs()));
        let cut_t = snapped.unwrap_or(pick_t);
        if cut_t > PARAM_TOLERANCE && cut_t < length - PARAM_TOLERANCE {
            let cut = point_at(cut_t);
            return Ok(Some(SketchSplitPlan {
                edit: SketchSplitEdit::SplitLine {
                    line: line.id,
                    cuts: vec![cut],
                },
                markers: vec![cut],
            }));
        }
        return Ok(None);
    }

    let (low, high) = bracket_interval(0.0, length, &splits, pick_t);
    let mut cuts = Vec::with_capacity(2);
    if low > PARAM_TOLERANCE {
        cuts.push(point_at(low));
    }
    if high < length - PARAM_TOLERANCE {
        cuts.push(point_at(high));
    }
    if cuts.is_empty() {
        return Ok(None);
    }
    Ok(Some(SketchSplitPlan {
        edit: SketchSplitEdit::SplitLine {
            line: line.id,
            cuts: cuts.clone(),
        },
        markers: cuts,
    }))
}

fn plan_circle_split(
    sketch: &Sketch2D,
    circle: SketchCircle2D,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchSplitPlan>, SketchCurveFailure> {
    let center = sketch
        .point(circle.center)
        .map_err(|cause| SketchCurveFailure::model(circle.id, cause))?
        .position;
    let mut angles = Vec::new();
    for hit in collect_intersection_points(sketch, circle.id, options)? {
        angles.push(normalized_angle(center, hit));
    }
    for point in independent_points(sketch) {
        let dist = (point[0] - center[0]).hypot(point[1] - center[1]);
        if (dist - circle.radius).abs() <= options.maximum_endpoint_residual {
            angles.push(normalized_angle(center, point));
        }
    }
    dedup_cyclic_angles(&mut angles, ANGLE_TOLERANCE);
    if angles.len() < 2 {
        return Ok(None);
    }
    let pick_angle = normalized_angle(center, pick);
    let (a0, a1) = bracket_cyclic(&angles, pick_angle);
    let point_at = |angle: f64| {
        [
            center[0] + circle.radius * angle.cos(),
            center[1] + circle.radius * angle.sin(),
        ]
    };
    let p0 = point_at(a0);
    let p1 = point_at(a1);
    Ok(Some(SketchSplitPlan {
        edit: SketchSplitEdit::SplitCircle {
            circle: circle.id,
            cuts: [p0, p1],
        },
        markers: vec![p0, p1],
    }))
}

fn plan_arc_split(
    sketch: &Sketch2D,
    arc: SketchArc2D,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchSplitPlan>, SketchCurveFailure> {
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
    for point in independent_points(sketch) {
        let dist = (point[0] - center[0]).hypot(point[1] - center[1]);
        if (dist - radius).abs() <= options.maximum_endpoint_residual {
            let tau = sweep_delta(
                start_angle,
                normalized_angle(center, point),
                arc.counter_clockwise,
            );
            if tau > ANGLE_TOLERANCE && tau < span - ANGLE_TOLERANCE {
                splits.push(tau);
            }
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
    let sign = if arc.counter_clockwise { 1.0 } else { -1.0 };
    let point_at = |tau: f64| {
        let angle = start_angle + sign * tau;
        [
            center[0] + radius * angle.cos(),
            center[1] + radius * angle.sin(),
        ]
    };
    let (low, high) = bracket_interval(0.0, span, &splits, pick_tau);
    let mut cuts = Vec::with_capacity(2);
    if low > ANGLE_TOLERANCE {
        cuts.push(point_at(low));
    }
    if high < span - ANGLE_TOLERANCE {
        cuts.push(point_at(high));
    }
    if cuts.is_empty() {
        return Ok(None);
    }
    Ok(Some(SketchSplitPlan {
        edit: SketchSplitEdit::SplitArc {
            arc: arc.id,
            cuts: cuts.clone(),
        },
        markers: cuts,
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
    fn line_crossed_by_lower_semicircle_plans_two_cuts() {
        let mut sketch = Sketch2D::default();
        let p0 = SketchEntityId(1);
        let p1 = SketchEntityId(2);
        let line = SketchEntityId(3);
        let center = SketchEntityId(4);
        let a0 = SketchEntityId(5);
        let a1 = SketchEntityId(6);
        let arc = SketchEntityId(7);
        sketch.add_defining_point(p0, [-2.0, 0.0]).unwrap();
        sketch.add_defining_point(p1, [2.0, 0.0]).unwrap();
        sketch.add_line(line, [p0, p1]).unwrap();
        sketch.add_defining_point(center, [0.0, 0.0]).unwrap();
        sketch.add_defining_point(a0, [-1.0, 0.0]).unwrap();
        sketch.add_defining_point(a1, [1.0, 0.0]).unwrap();
        sketch.add_arc(arc, center, [a0, a1], true).unwrap();

        let plan = plan_sketch_split(&sketch, line, [0.0, 0.0], default_split_options())
            .unwrap()
            .expect("expected split plan");
        assert_eq!(plan.markers.len(), 2);
        assert!((plan.markers[0][0] + 1.0).abs() < 1e-6);
        assert!((plan.markers[1][0] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn line_with_fixed_interior_point_snaps_cut_to_point() {
        let mut sketch = Sketch2D::default();
        let p0 = SketchEntityId(1);
        let p1 = SketchEntityId(2);
        let line = SketchEntityId(3);
        let target = SketchEntityId(4);
        sketch.add_defining_point(p0, [-0.29835, 0.0]).unwrap();
        sketch.add_defining_point(p1, [0.29835, 0.0]).unwrap();
        sketch.add_line(line, [p0, p1]).unwrap();
        sketch.add_point(target, [-0.03605, 0.0]).unwrap();

        let plan = plan_sketch_split(&sketch, line, [-0.0360, 0.0], default_split_options())
            .unwrap()
            .expect("expected point-snapped line split");
        assert_eq!(plan.markers.len(), 1);
        assert!((plan.markers[0][0] + 0.03605).abs() < 1e-6);
    }

    #[test]
    fn circle_with_diameter_line_splits_into_two_semicircles_and_isolated_circle_is_none() {
        let mut sketch = Sketch2D::default();
        let center = SketchEntityId(1);
        let circle = SketchEntityId(2);
        sketch
            .add_defining_point(center, [1.4568, -0.4085])
            .unwrap();
        sketch.add_circle(circle, center, 0.25533).unwrap();
        assert!(
            plan_sketch_split(&sketch, circle, [1.4568, -0.15317], default_split_options())
                .unwrap()
                .is_none()
        );
        let l0 = SketchEntityId(3);
        let l1 = SketchEntityId(4);
        let line = SketchEntityId(5);
        sketch.add_defining_point(l0, [1.0, -0.4085]).unwrap();
        sketch.add_defining_point(l1, [2.0, -0.4085]).unwrap();
        sketch.add_line(line, [l0, l1]).unwrap();
        let plan = plan_sketch_split(&sketch, circle, [1.4568, -0.15317], default_split_options())
            .unwrap()
            .expect("expected circle split");
        assert_eq!(plan.markers.len(), 2);
        assert!(matches!(plan.edit, SketchSplitEdit::SplitCircle { .. }));
    }

    #[test]
    fn isolated_semicircle_produces_no_split_plan() {
        let mut sketch = Sketch2D::default();
        let center = SketchEntityId(1);
        let start = SketchEntityId(2);
        let end = SketchEntityId(3);
        let arc = SketchEntityId(4);
        sketch.add_defining_point(center, [0.0, 0.0]).unwrap();
        sketch.add_defining_point(start, [1.0, 0.0]).unwrap();
        sketch.add_defining_point(end, [-1.0, 0.0]).unwrap();
        sketch.add_arc(arc, center, [start, end], true).unwrap();
        assert!(
            plan_sketch_split(&sketch, arc, [0.0, 1.0], default_split_options())
                .unwrap()
                .is_none()
        );
    }
}
