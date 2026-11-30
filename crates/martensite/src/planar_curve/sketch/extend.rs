// SPDX-License-Identifier: GPL-2.0-only
//! Geometric extend planning for 2D sketch curves using Martensite planar intersections.
use super::{
    ResolvedSketchCurve, SketchCurveFailure, SketchIntersectionOptionsV1, SketchLineDomain, shape,
};
use crate::planar_curve::{
    PlanarConicFrame, PlanarCurveDefinition, PlanarGeometry, PlanarIntersectionOptions,
    intersect_planar_curves,
};
use oblikovati_model::sketch::{
    OwnedSketchGeometry, Sketch2D, SketchArc2D, SketchEntityId, SketchExtendEdit, SketchLine2D,
    SketchLineEnd,
};
use std::f64::consts::TAU;

const PARAM_TOLERANCE: f64 = 1e-6;
const ANGLE_TOLERANCE: f64 = 1e-6;

/// Default intersection tolerances for interactive sketch curve extension.
pub fn default_extend_options() -> SketchIntersectionOptionsV1 {
    SketchIntersectionOptionsV1 {
        intersection: PlanarIntersectionOptions {
            confusion_tolerance: 1e-6,
            intersection_tolerance: 1e-6,
            maximum_point_residual: 1e-4,
        },
        maximum_endpoint_residual: 1e-4,
    }
}

/// Plan an extend edit for the picked end of a sketch curve, or `None` when no boundary is hit.
/// Example: `plan_sketch_extend(&sketch, curve, pick, default_extend_options())?;`.
pub fn plan_sketch_extend(
    sketch: &Sketch2D,
    entity: SketchEntityId,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchExtendEdit>, SketchCurveFailure> {
    let index = sketch.read_index();
    let geometry = index
        .entity(entity)
        .map_err(|cause| SketchCurveFailure::model(entity, cause))?;
    match geometry {
        OwnedSketchGeometry::Line(line) => plan_line_extend(sketch, line, pick, options),
        OwnedSketchGeometry::Arc(arc) => plan_arc_extend(sketch, arc, pick, options),
        _ => Ok(None),
    }
}

fn extend_targets(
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

fn intersect_against_targets(
    source_definition: &PlanarCurveDefinition,
    targets: &[ResolvedSketchCurve],
    options: SketchIntersectionOptionsV1,
) -> Result<Vec<[f64; 2]>, SketchCurveFailure> {
    let mut hits = Vec::new();
    for target in targets {
        let report =
            intersect_planar_curves(source_definition, &target.definition, options.intersection)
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

fn plan_line_extend(
    sketch: &Sketch2D,
    line: SketchLine2D,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchExtendEdit>, SketchCurveFailure> {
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
    let extend_last = project(pick) >= length * 0.5;
    let index = sketch.read_index();
    let support = shape::resolve(
        &index,
        line.id,
        SketchLineDomain::Support,
        options.maximum_endpoint_residual,
    )?;
    let targets = extend_targets(&index, line.id, options.maximum_endpoint_residual)?;
    let hits = intersect_against_targets(&support.definition, &targets, options)?;
    let best_t = if extend_last {
        hits.into_iter()
            .map(project)
            .filter(|t| *t > length + PARAM_TOLERANCE)
            .min_by(f64::total_cmp)
    } else {
        hits.into_iter()
            .map(project)
            .filter(|t| *t < -PARAM_TOLERANCE)
            .max_by(f64::total_cmp)
    };
    let Some(t) = best_t else {
        return Ok(None);
    };
    let point_at = [start[0] + dir[0] * t, start[1] + dir[1] * t];
    Ok(Some(SketchExtendEdit::ExtendLine {
        line: line.id,
        end: if extend_last {
            SketchLineEnd::Last
        } else {
            SketchLineEnd::First
        },
        position: point_at,
    }))
}

fn plan_arc_extend(
    sketch: &Sketch2D,
    arc: SketchArc2D,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchExtendEdit>, SketchCurveFailure> {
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
    if span <= ANGLE_TOLERANCE || span >= TAU - ANGLE_TOLERANCE {
        return Ok(None);
    }
    let pick_tau = sweep_delta(
        start_angle,
        normalized_angle(center, pick),
        arc.counter_clockwise,
    );
    let replace_start = if pick_tau <= span {
        pick_tau < span * 0.5
    } else {
        (TAU - pick_tau) < (pick_tau - span)
    };
    let support = PlanarCurveDefinition {
        geometry: PlanarGeometry::Circle {
            frame: PlanarConicFrame {
                center,
                axis: [1.0, 0.0],
                counterclockwise: true,
            },
            radius,
        },
        bounds: None,
        left_offset: 0.0,
    };
    let index = sketch.read_index();
    let targets = extend_targets(&index, arc.id, options.maximum_endpoint_residual)?;
    let hits = intersect_against_targets(&support, &targets, options)?;
    let best_delta = hits
        .into_iter()
        .map(|hit| {
            let angle = normalized_angle(center, hit);
            if replace_start {
                sweep_delta(start_angle, angle, !arc.counter_clockwise)
            } else {
                sweep_delta(end_angle, angle, arc.counter_clockwise)
            }
        })
        .filter(|delta| *delta > ANGLE_TOLERANCE && span + *delta < TAU - ANGLE_TOLERANCE)
        .min_by(f64::total_cmp);
    let Some(delta) = best_delta else {
        return Ok(None);
    };
    let sign = if arc.counter_clockwise { 1.0 } else { -1.0 };
    let new_angle = if replace_start {
        start_angle - sign * delta
    } else {
        end_angle + sign * delta
    };
    let position = [
        center[0] + radius * new_angle.cos(),
        center[1] + radius * new_angle.sin(),
    ];
    Ok(Some(SketchExtendEdit::ExtendArc {
        arc: arc.id,
        replace_start,
        position,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_extends_successively_to_two_vertical_boundaries() {
        let mut sketch = Sketch2D::default();
        let ids: Vec<_> = (1..=9).map(SketchEntityId).collect();
        sketch.add_defining_point(ids[0], [0.0, 0.0]).unwrap();
        sketch.add_defining_point(ids[1], [0.8511, 0.0]).unwrap();
        sketch.add_line(ids[2], [ids[0], ids[1]]).unwrap();
        sketch.add_defining_point(ids[3], [1.2767, -0.5]).unwrap();
        sketch.add_defining_point(ids[4], [1.2767, 0.5]).unwrap();
        sketch.add_line(ids[5], [ids[3], ids[4]]).unwrap();
        sketch.add_defining_point(ids[6], [1.7022, -0.5]).unwrap();
        sketch.add_defining_point(ids[7], [1.7022, 0.5]).unwrap();
        sketch.add_line(ids[8], [ids[6], ids[7]]).unwrap();

        let first = plan_sketch_extend(&sketch, ids[2], [0.75, 0.0], default_extend_options())
            .unwrap()
            .expect("expected first extension");
        assert!(matches!(
            first,
            SketchExtendEdit::ExtendLine {
                line,
                end: SketchLineEnd::Last,
                position
            } if line == ids[2] && (position[0] - 1.2767).abs() < 1e-6 && position[1].abs() < 1e-6
        ));
        let mut next = 20;
        sketch
            .apply_extend_edit(&first, &mut || {
                next += 1;
                Ok(SketchEntityId(next))
            })
            .unwrap();
        let second = plan_sketch_extend(&sketch, ids[2], [1.1, 0.0], default_extend_options())
            .unwrap()
            .expect("expected second extension");
        assert!(matches!(
            second,
            SketchExtendEdit::ExtendLine {
                line,
                end: SketchLineEnd::Last,
                position
            } if line == ids[2] && (position[0] - 1.7022).abs() < 1e-6 && position[1].abs() < 1e-6
        ));
    }

    #[test]
    fn isolated_line_and_closed_circle_produce_no_extend_edit() {
        let mut sketch = Sketch2D::default();
        let p0 = SketchEntityId(1);
        let p1 = SketchEntityId(2);
        let line = SketchEntityId(3);
        let center = SketchEntityId(4);
        let circle = SketchEntityId(5);
        sketch.add_defining_point(p0, [-10.0, 0.0]).unwrap();
        sketch.add_defining_point(p1, [10.0, 0.0]).unwrap();
        sketch.add_line(line, [p0, p1]).unwrap();
        assert!(
            plan_sketch_extend(&sketch, line, [9.0, 0.0], default_extend_options())
                .unwrap()
                .is_none()
        );
        sketch.add_defining_point(center, [0.0, 5.0]).unwrap();
        sketch.add_circle(circle, center, 1.0).unwrap();
        assert!(
            plan_sketch_extend(&sketch, circle, [1.0, 5.0], default_extend_options())
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn clockwise_arc_extends_forward_to_boundary_circle() {
        let mut sketch = Sketch2D::default();
        let r = 0.475055_f64;
        let a = (-188.83_f64).to_radians();
        let target = (-218.15_f64).to_radians();
        let dir = (-259.075_f64).to_radians();
        let cx = 0.5 * dir.cos();
        let cy = 0.5 * dir.sin();
        let tx = r * target.cos();
        let ty = r * target.sin();
        let boundary_r = (tx - cx).hypot(ty - cy);

        let arc_center = SketchEntityId(1);
        let arc_start = SketchEntityId(2);
        let arc_end = SketchEntityId(3);
        let arc = SketchEntityId(4);
        let circle_center = SketchEntityId(5);
        let circle = SketchEntityId(6);
        sketch.add_defining_point(arc_center, [0.0, 0.0]).unwrap();
        sketch.add_defining_point(arc_start, [r, 0.0]).unwrap();
        sketch
            .add_defining_point(arc_end, [r * a.cos(), r * a.sin()])
            .unwrap();
        sketch
            .add_arc(arc, arc_center, [arc_start, arc_end], false)
            .unwrap();
        sketch.add_defining_point(circle_center, [cx, cy]).unwrap();
        sketch
            .add_circle(circle, circle_center, boundary_r)
            .unwrap();

        let pick_angle = (-180.0_f64).to_radians();
        let edit = plan_sketch_extend(
            &sketch,
            arc,
            [r * pick_angle.cos(), r * pick_angle.sin()],
            default_extend_options(),
        )
        .unwrap()
        .expect("expected arc extend");
        match edit {
            SketchExtendEdit::ExtendArc {
                arc: id,
                replace_start,
                position,
            } => {
                assert_eq!(id, arc);
                assert!(!replace_start);
                assert!((position[0] - tx).abs() < 1e-5);
                assert!((position[1] - ty).abs() < 1e-5);
            }
            other => panic!("unexpected edit {other:?}"),
        }
    }
}
