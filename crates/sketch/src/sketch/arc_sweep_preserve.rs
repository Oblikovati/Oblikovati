// SPDX-License-Identifier: GPL-2.0-only
//! Keep an unconstrained arc endpoint at its prior sweep angle when a radius or diameter edit moves the arc.
use super::{PlanarConstraint, Sketch2D, SketchEntityId, SketchPoint2D, grounded};
use oblikovati_solve::{
    nonlinear::{NonlinearResult, SolveTermination},
    residual::evaluate_residuals,
};

pub(super) fn preserve_free_arc_sweeps(
    source: &Sketch2D,
    candidate: &Sketch2D,
    prepared: &grounded::GroundedSketch,
    anchors: &[SketchPoint2D],
    numerical: &mut NonlinearResult,
) -> Option<Sketch2D> {
    if numerical.termination != SolveTermination::Converged || source.arcs().is_empty() {
        return None;
    }
    let mut restored = prepared.restore(&numerical.values).ok()?;
    let ctx = (source, candidate, prepared, anchors);
    if !apply_preserved_arc_sweeps(ctx, &mut restored, numerical) {
        return None;
    }
    if let Ok(evaluation) = evaluate_residuals(&numerical.values, &prepared.blocks()) {
        numerical.evaluation = evaluation;
    }
    source.candidate_values(&restored).ok()
}

type SweepContext<'a> = (
    &'a Sketch2D,
    &'a Sketch2D,
    &'a grounded::GroundedSketch,
    &'a [SketchPoint2D],
);

fn apply_preserved_arc_sweeps(
    (source, candidate, prepared, anchors): SweepContext<'_>,
    restored: &mut [f64],
    numerical: &mut NonlinearResult,
) -> bool {
    let active = prepared.active_slots();
    let mut changed = false;
    for arc in source.arcs() {
        if let Some((free_end, target)) = preserved_arc_endpoint(source, candidate, arc, anchors) {
            write_point_target(source, free_end, target, &active, restored, numerical);
            changed = true;
        }
    }
    changed
}

fn preserved_arc_endpoint(
    source: &Sketch2D,
    candidate: &Sketch2D,
    arc: &super::SketchArc2D,
    anchors: &[SketchPoint2D],
) -> Option<(SketchEntityId, [f64; 2])> {
    if !has_radial_driver(source, arc.id) {
        return None;
    }
    let end_free = is_free_arc_endpoint(source, arc.id, arc.end, anchors);
    let start_free = is_free_arc_endpoint(source, arc.id, arc.start, anchors);
    let (fixed_end, free_end) = match (start_free, end_free) {
        (false, true) => (arc.start, arc.end),
        (true, false) => (arc.end, arc.start),
        _ => return None,
    };
    let target = rotated_arc_target(source, candidate, arc.center, fixed_end, free_end)?;
    Some((free_end, target))
}

fn rotated_arc_target(
    source: &Sketch2D,
    candidate: &Sketch2D,
    center: SketchEntityId,
    fixed_end: SketchEntityId,
    free_end: SketchEntityId,
) -> Option<[f64; 2]> {
    let (c0, f0, m0) = arc_positions(source, center, fixed_end, free_end)?;
    let (c1, f1) = (
        candidate.point(center).ok()?.position,
        candidate.point(fixed_end).ok()?.position,
    );
    let r1 = (f1[0] - c1[0]).hypot(f1[1] - c1[1]);
    if !r1.is_finite() || r1 <= 0. {
        return None;
    }
    let sweep = (m0[1] - c0[1]).atan2(m0[0] - c0[0]) - (f0[1] - c0[1]).atan2(f0[0] - c0[0]);
    let b1 = (f1[1] - c1[1]).atan2(f1[0] - c1[0]) + sweep;
    Some([c1[0] + r1 * b1.cos(), c1[1] + r1 * b1.sin()])
}

fn arc_positions(
    sketch: &Sketch2D,
    a: SketchEntityId,
    b: SketchEntityId,
    c: SketchEntityId,
) -> Option<([f64; 2], [f64; 2], [f64; 2])> {
    Some((
        sketch.point(a).ok()?.position,
        sketch.point(b).ok()?.position,
        sketch.point(c).ok()?.position,
    ))
}

fn write_point_target(
    source: &Sketch2D,
    point: SketchEntityId,
    target: [f64; 2],
    active: &[Option<usize>],
    restored: &mut [f64],
    numerical: &mut NonlinearResult,
) {
    for (axis, variable) in source.point_variables(&[point]).into_iter().enumerate() {
        let Ok(column) = source.variable_column(variable) else {
            continue;
        };
        restored[column] = target[axis];
        if let Some(Some(slot)) = active.get(column) {
            numerical.values[*slot] = target[axis];
        }
    }
}

fn has_radial_driver(sketch: &Sketch2D, arc: SketchEntityId) -> bool {
    let mut radial = false;
    for constraint in sketch.constraints() {
        match constraint.relation {
            PlanarConstraint::Radius { curve, .. } | PlanarConstraint::Diameter { curve, .. }
                if curve == arc =>
            {
                radial = true;
            }
            PlanarConstraint::ArcSweep { arc: id, .. }
            | PlanarConstraint::ArcLength { arc: id, .. }
                if id == arc =>
            {
                return false;
            }
            _ => {}
        }
    }
    radial
}

fn is_free_arc_endpoint(
    sketch: &Sketch2D,
    arc_id: SketchEntityId,
    point: SketchEntityId,
    anchors: &[SketchPoint2D],
) -> bool {
    if anchors.iter().any(|anchor| anchor.id == point)
        || is_shared_with_other_curve(sketch, arc_id, point)
    {
        return false;
    }
    !sketch.constraints().iter().any(|constraint| {
        sketch
            .constraint_points(&constraint.relation)
            .is_ok_and(|points| points.contains(&point))
    })
}

fn is_shared_with_other_curve(
    sketch: &Sketch2D,
    arc_id: SketchEntityId,
    point: SketchEntityId,
) -> bool {
    sketch.lines().iter().any(|l| l.endpoints.contains(&point))
        || sketch.circles().iter().any(|c| c.center == point)
        || sketch
            .arcs()
            .iter()
            .any(|a| a.id != arc_id && [a.center, a.start, a.end].contains(&point))
        || sketch.ellipses().iter().any(|e| e.center() == point)
}
