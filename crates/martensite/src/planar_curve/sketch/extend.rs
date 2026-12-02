// SPDX-License-Identifier: GPL-2.0-only
//! Geometric extend planning for 2D sketch curves using Martensite planar intersections.
use super::edit_support::{
    ANGLE_TOLERANCE, ArcFrame, LineFrame, PARAM_TOLERANCE, circle_point_at, default_edit_options,
    intersect_against_targets, normalized_angle, segment_targets, sweep_delta,
};
use super::{SketchCurveFailure, SketchIntersectionOptionsV1, SketchLineDomain, shape};
use crate::planar_curve::{PlanarConicFrame, PlanarCurveDefinition, PlanarGeometry};
use oblikovati_model::sketch::{
    OwnedSketchGeometry, Sketch2D, SketchArc2D, SketchEntityId, SketchExtendEdit, SketchLine2D,
    SketchLineEnd,
};
use std::f64::consts::TAU;

/// Default intersection tolerances for interactive sketch curve extension.
pub fn default_extend_options() -> SketchIntersectionOptionsV1 {
    default_edit_options()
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

fn plan_line_extend(
    sketch: &Sketch2D,
    line: SketchLine2D,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchExtendEdit>, SketchCurveFailure> {
    let Some(frame) = LineFrame::resolve(sketch, line)? else {
        return Ok(None);
    };
    let extend_last = frame.project(pick) >= frame.length * 0.5;
    let index = sketch.read_index();
    let support = shape::resolve(
        &index,
        line.id,
        SketchLineDomain::Support,
        options.maximum_endpoint_residual,
    )?;
    let targets = segment_targets(&index, line.id, options.maximum_endpoint_residual)?;
    let hits = intersect_against_targets(&support.definition, &targets, options)?;
    let best_t = if extend_last {
        hits.into_iter()
            .map(|p| frame.project(p))
            .filter(|t| *t > frame.length + PARAM_TOLERANCE)
            .min_by(f64::total_cmp)
    } else {
        hits.into_iter()
            .map(|p| frame.project(p))
            .filter(|t| *t < -PARAM_TOLERANCE)
            .max_by(f64::total_cmp)
    };
    let Some(t) = best_t else {
        return Ok(None);
    };
    Ok(Some(SketchExtendEdit::ExtendLine {
        line: line.id,
        end: if extend_last {
            SketchLineEnd::Last
        } else {
            SketchLineEnd::First
        },
        position: frame.point_at(t),
    }))
}

fn plan_arc_extend(
    sketch: &Sketch2D,
    arc: SketchArc2D,
    pick: [f64; 2],
    options: SketchIntersectionOptionsV1,
) -> Result<Option<SketchExtendEdit>, SketchCurveFailure> {
    let Some(frame) = ArcFrame::resolve(sketch, arc)? else {
        return Ok(None);
    };
    if frame.span >= TAU - ANGLE_TOLERANCE {
        return Ok(None);
    }
    let pick_tau = frame.tau(pick);
    let replace_start = if pick_tau <= frame.span {
        pick_tau < frame.span * 0.5
    } else {
        (TAU - pick_tau) < (pick_tau - frame.span)
    };
    let support = PlanarCurveDefinition {
        geometry: PlanarGeometry::Circle {
            frame: PlanarConicFrame {
                center: frame.center,
                axis: [1.0, 0.0],
                counterclockwise: true,
            },
            radius: frame.radius,
        },
        bounds: None,
        left_offset: 0.0,
    };
    let index = sketch.read_index();
    let targets = segment_targets(&index, arc.id, options.maximum_endpoint_residual)?;
    let hits = intersect_against_targets(&support, &targets, options)?;
    let best_delta = hits
        .into_iter()
        .map(|hit| {
            let angle = normalized_angle(frame.center, hit);
            if replace_start {
                sweep_delta(frame.start_angle, angle, !arc.counter_clockwise)
            } else {
                sweep_delta(frame.end_angle, angle, arc.counter_clockwise)
            }
        })
        .filter(|delta| *delta > ANGLE_TOLERANCE && frame.span + *delta < TAU - ANGLE_TOLERANCE)
        .min_by(f64::total_cmp);
    let Some(delta) = best_delta else {
        return Ok(None);
    };
    let new_angle = if replace_start {
        frame.start_angle - frame.sign() * delta
    } else {
        frame.end_angle + frame.sign() * delta
    };
    Ok(Some(SketchExtendEdit::ExtendArc {
        arc: arc.id,
        replace_start,
        position: circle_point_at(frame.center, frame.radius, new_angle),
    }))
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
