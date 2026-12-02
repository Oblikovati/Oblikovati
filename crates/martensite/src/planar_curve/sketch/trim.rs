// SPDX-License-Identifier: GPL-2.0-only
//! Geometric trim planning for 2D sketch curves using Martensite planar intersections.
use super::edit_support::{
    ANGLE_TOLERANCE, ArcFrame, LineFrame, PARAM_TOLERANCE, bracket_cyclic, bracket_interval,
    circle_point_at, collect_intersection_points, dedup_cyclic_angles, dedup_sorted,
    default_edit_options, normalized_angle,
};
use super::{SketchCurveFailure, SketchIntersectionOptionsV1};
use oblikovati_model::sketch::{
    OwnedSketchGeometry, Sketch2D, SketchArc2D, SketchCircle2D, SketchEntityId, SketchLine2D,
    SketchLineEnd, SketchTrimEdit,
};

/// Default intersection tolerances for interactive sketch curve trimming.
pub fn default_trim_options() -> SketchIntersectionOptionsV1 {
    default_edit_options()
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

fn plan_line_trim(
    sketch: &Sketch2D,
    line: SketchLine2D,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchTrimEdit>, SketchCurveFailure> {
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
    if splits.is_empty() {
        return Ok(None);
    }
    let pick_t = frame.project(pick).clamp(0.0, frame.length);
    let (low, high) = bracket_interval(0.0, frame.length, &splits, pick_t);
    if low <= PARAM_TOLERANCE {
        return Ok(Some(SketchTrimEdit::ShortenLine {
            line: line.id,
            end: SketchLineEnd::First,
            position: frame.point_at(high),
        }));
    }
    if high >= frame.length - PARAM_TOLERANCE {
        return Ok(Some(SketchTrimEdit::ShortenLine {
            line: line.id,
            end: SketchLineEnd::Last,
            position: frame.point_at(low),
        }));
    }
    Ok(Some(SketchTrimEdit::SplitRemoveLine {
        line: line.id,
        gap: [frame.point_at(low), frame.point_at(high)],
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
    Ok(Some(SketchTrimEdit::CircleToArc {
        circle: circle.id,
        start: circle_point_at(center, circle.radius, remove_end),
        end: circle_point_at(center, circle.radius, remove_start),
        counter_clockwise: true,
    }))
}

fn plan_arc_trim(
    sketch: &Sketch2D,
    arc: SketchArc2D,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchTrimEdit>, SketchCurveFailure> {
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
    dedup_sorted(&mut splits, ANGLE_TOLERANCE);
    if splits.is_empty() {
        return Ok(None);
    }
    let pick_tau = frame.tau(pick).clamp(0.0, frame.span);
    let (low, high) = bracket_interval(0.0, frame.span, &splits, pick_tau);
    if low <= ANGLE_TOLERANCE {
        return Ok(Some(SketchTrimEdit::ShortenArc {
            arc: arc.id,
            replace_start: true,
            position: frame.point_at_tau(high),
        }));
    }
    if high >= frame.span - ANGLE_TOLERANCE {
        return Ok(Some(SketchTrimEdit::ShortenArc {
            arc: arc.id,
            replace_start: false,
            position: frame.point_at_tau(low),
        }));
    }
    Ok(Some(SketchTrimEdit::SplitRemoveArc {
        arc: arc.id,
        gap: [frame.point_at_tau(low), frame.point_at_tau(high)],
    }))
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
