// SPDX-License-Identifier: GPL-2.0-only
//! Geometric split planning for 2D sketch curves using Martensite planar intersections.
use super::edit_support::{
    ANGLE_TOLERANCE, ArcFrame, LineFrame, PARAM_TOLERANCE, bracket_cyclic, bracket_interval,
    circle_point_at, collect_intersection_points, dedup_cyclic_angles, dedup_sorted,
    default_edit_options, normalized_angle,
};
use super::{SketchCurveFailure, SketchIntersectionOptionsV1};
use oblikovati_model::sketch::{
    OwnedSketchGeometry, Sketch2D, SketchArc2D, SketchCircle2D, SketchEntityId, SketchLine2D,
    SketchSplitEdit,
};

const POINT_PICK_SNAP: f64 = 2e-2;

/// Planned split mutation together with its visible split marker positions.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchSplitPlan {
    pub edit: SketchSplitEdit,
    pub markers: Vec<[f64; 2]>,
}

/// Default intersection tolerances for interactive sketch curve splitting.
pub fn default_split_options() -> SketchIntersectionOptionsV1 {
    default_edit_options()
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
    let Some(frame) = LineFrame::resolve(sketch, line)? else {
        return Ok(None);
    };
    let mut splits = Vec::new();
    for hit in collect_intersection_points(sketch, line.id, options)? {
        let t = frame.project(hit);
        if t > PARAM_TOLERANCE && t < frame.length - PARAM_TOLERANCE {
            splits.push(t);
        }
    }
    dedup_sorted(&mut splits, PARAM_TOLERANCE);
    let pick_t = frame.project(pick).clamp(0.0, frame.length);

    if splits.is_empty() {
        let snapped = independent_points(sketch)
            .into_iter()
            .filter_map(|point| {
                let t = frame.project(point);
                (t > PARAM_TOLERANCE
                    && t < frame.length - PARAM_TOLERANCE
                    && frame.perp(point) <= options.maximum_endpoint_residual
                    && (pick_t - t).abs() <= POINT_PICK_SNAP)
                    .then_some(t)
            })
            .min_by(|a, b| (pick_t - a).abs().total_cmp(&(pick_t - b).abs()));
        let cut_t = snapped.unwrap_or(pick_t);
        if cut_t > PARAM_TOLERANCE && cut_t < frame.length - PARAM_TOLERANCE {
            let cut = frame.point_at(cut_t);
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

    let (low, high) = bracket_interval(0.0, frame.length, &splits, pick_t);
    let mut cuts = Vec::with_capacity(2);
    if low > PARAM_TOLERANCE {
        cuts.push(frame.point_at(low));
    }
    if high < frame.length - PARAM_TOLERANCE {
        cuts.push(frame.point_at(high));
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
    let p0 = circle_point_at(center, circle.radius, a0);
    let p1 = circle_point_at(center, circle.radius, a1);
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
    let Some(frame) = ArcFrame::resolve(sketch, arc)? else {
        return Ok(None);
    };
    let mut splits = Vec::new();
    for hit in collect_intersection_points(sketch, arc.id, options)? {
        let tau = frame.tau(hit);
        if tau > ANGLE_TOLERANCE && tau < frame.span - ANGLE_TOLERANCE {
            splits.push(tau);
        }
    }
    for point in independent_points(sketch) {
        let dist = (point[0] - frame.center[0]).hypot(point[1] - frame.center[1]);
        if (dist - frame.radius).abs() <= options.maximum_endpoint_residual {
            let tau = frame.tau(point);
            if tau > ANGLE_TOLERANCE && tau < frame.span - ANGLE_TOLERANCE {
                splits.push(tau);
            }
        }
    }
    dedup_sorted(&mut splits, ANGLE_TOLERANCE);
    if splits.is_empty() {
        return Ok(None);
    }
    let pick_tau = frame.tau(pick).clamp(0.0, frame.span);
    let (low, high) = bracket_interval(0.0, frame.span, &splits, pick_tau);
    let mut cuts = Vec::with_capacity(2);
    if low > ANGLE_TOLERANCE {
        cuts.push(frame.point_at_tau(low));
    }
    if high < frame.span - ANGLE_TOLERANCE {
        cuts.push(frame.point_at_tau(high));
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
