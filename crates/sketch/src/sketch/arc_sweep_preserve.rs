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
    let active = prepared.active_slots();
    let mut changed = false;
    for arc in source.arcs() {
        if !has_radial_driver(source, arc.id) {
            continue;
        }
        let end_free = is_free_arc_endpoint(source, arc.id, arc.end, anchors);
        let start_free = is_free_arc_endpoint(source, arc.id, arc.start, anchors);
        let (fixed_end, free_end) = match (start_free, end_free) {
            (false, true) => (arc.start, arc.end),
            (true, false) => (arc.end, arc.start),
            _ => continue,
        };
        let (Ok(c0), Ok(f0), Ok(m0)) = (
            source.point(arc.center),
            source.point(fixed_end),
            source.point(free_end),
        ) else {
            continue;
        };
        let (Ok(c1), Ok(f1)) = (candidate.point(arc.center), candidate.point(fixed_end)) else {
            continue;
        };
        let a0 = (f0.position[1] - c0.position[1]).atan2(f0.position[0] - c0.position[0]);
        let b0 = (m0.position[1] - c0.position[1]).atan2(m0.position[0] - c0.position[0]);
        let a1 = (f1.position[1] - c1.position[1]).atan2(f1.position[0] - c1.position[0]);
        let r1 = (f1.position[0] - c1.position[0]).hypot(f1.position[1] - c1.position[1]);
        if !r1.is_finite() || r1 <= 0. {
            continue;
        }
        let b1 = a1 + (b0 - a0);
        let target = [
            c1.position[0] + r1 * b1.cos(),
            c1.position[1] + r1 * b1.sin(),
        ];
        let vars = source.point_variables(&[free_end]);
        for (axis, variable) in vars.into_iter().enumerate() {
            let Ok(column) = source.variable_column(variable) else {
                continue;
            };
            restored[column] = target[axis];
            if let Some(Some(slot)) = active.get(column) {
                numerical.values[*slot] = target[axis];
            }
        }
        changed = true;
    }
    if !changed {
        return None;
    }
    if let Ok(evaluation) = evaluate_residuals(&numerical.values, &prepared.blocks()) {
        numerical.evaluation = evaluation;
    }
    source.candidate_values(&restored).ok()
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
    if anchors.iter().any(|anchor| anchor.id == point) {
        return false;
    }
    if sketch
        .lines()
        .iter()
        .any(|line| line.endpoints.contains(&point))
        || sketch.circles().iter().any(|circle| circle.center == point)
        || sketch
            .arcs()
            .iter()
            .any(|arc| arc.id != arc_id && [arc.center, arc.start, arc.end].contains(&point))
        || sketch
            .ellipses()
            .iter()
            .any(|ellipse| ellipse.center() == point)
    {
        return false;
    }
    !sketch.constraints().iter().any(|constraint| {
        sketch
            .constraint_points(&constraint.relation)
            .is_ok_and(|points| points.contains(&point))
    })
}
