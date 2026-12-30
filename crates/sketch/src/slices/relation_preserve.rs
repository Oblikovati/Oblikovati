// SPDX-License-Identifier: GPL-2.0-only
//! Size- and anchor-preserving solve helpers for newly added 2D sketch constraints.

use crate::sketch::{
    LineRelation, PlanarConstraint, Sketch2D, SketchEntityId, SketchError,
    SketchGeometricConstraintCreation as Creation, SketchPoint2D,
};
use oblikovati_parameters::ParameterSheet;
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};

/// Solve with the current sizes as a preference; `None` when the relation has no preference.
pub(super) fn keep_sizes(
    sketch: &Sketch2D,
    creation: &Creation,
    parameters: &ParameterSheet,
    anchors: &[SketchPoint2D],
) -> Result<Option<Sketch2D>, SketchError> {
    let opts = SolveOptions::default();
    match creation {
        Creation::CircularTangent { curves } => {
            sketch.solve_preserving_circle_radii(parameters, anchors, *curves, opts)
        }
        Creation::Relation(rel) => keep_relation_sizes(sketch, rel, parameters, anchors, opts),
        _ => Ok(None),
    }
}

fn keep_relation_sizes(
    sketch: &Sketch2D,
    rel: &PlanarConstraint,
    params: &ParameterSheet,
    anchors: &[SketchPoint2D],
    opts: SolveOptions,
) -> Result<Option<Sketch2D>, SketchError> {
    use PlanarConstraint as C;
    match rel {
        C::EqualRadius { curves } => {
            sketch.solve_preserving_equal_radius(params, anchors, *curves, opts)
        }
        C::Smooth { curves } => sketch.solve_preserving_smooth(params, anchors, *curves, opts),
        _ => keep_alignment_place(sketch, rel, params, anchors),
    }
}

fn keep_alignment_place(
    sketch: &Sketch2D,
    rel: &PlanarConstraint,
    params: &ParameterSheet,
    anchors: &[SketchPoint2D],
) -> Result<Option<Sketch2D>, SketchError> {
    match rel {
        PlanarConstraint::Lines {
            lines: [_, moved],
            relation: LineRelation::Collinear,
        } => keep_line_place(sketch, *moved, params, anchors),
        PlanarConstraint::Horizontal { points } | PlanarConstraint::Vertical { points } => {
            keep_point_place(sketch, points[1], params, anchors)
        }
        PlanarConstraint::Concentric { curves } => {
            keep_second_curve_place(sketch, *curves, params, anchors)
        }
        _ => Ok(None),
    }
}

/// Keep the anchor point (second picked point) stationary when aligning a point pair.
fn keep_point_place(
    sketch: &Sketch2D,
    point: SketchEntityId,
    parameters: &ParameterSheet,
    anchors: &[SketchPoint2D],
) -> Result<Option<Sketch2D>, SketchError> {
    let mut grounded = anchors.to_vec();
    let target = *sketch.point(point)?;
    if !grounded.iter().any(|p| p.id == point) {
        grounded.push(target);
    }
    let opts = SolveOptions::default();
    let Ok(outcome) = sketch.solve_with_grounded_points(parameters, &grounded, opts, || false)
    else {
        return Ok(None);
    };
    let converged = outcome.numerical().termination == SolveTermination::Converged;
    Ok(converged.then(|| outcome.into_candidate()))
}

/// The first curve moves as one piece to the center of the second one, as the user expects from
/// the order of the clicks (concentric-06). The places are preferences, thus a first curve that
/// cannot move lets the second one move.
fn keep_second_curve_place(
    sketch: &Sketch2D,
    [first, second]: [SketchEntityId; 2],
    parameters: &ParameterSheet,
    anchors: &[SketchPoint2D],
) -> Result<Option<Sketch2D>, SketchError> {
    let (mut moved, kept) = (points_of(sketch, first)?, points_of(sketch, second)?);
    let (from, to) = (moved[0].position, kept[0].position);
    for point in &mut moved {
        point.position = [0, 1].map(|axis| point.position[axis] + to[axis] - from[axis]);
    }
    let targets: Vec<_> = kept.into_iter().chain(moved).collect();
    let opts = SolveOptions::default();
    let solved = sketch.solve_with_point_preferences(parameters, anchors, &targets, opts, || false);
    let Ok((outcome, _)) = solved else {
        return Ok(None);
    };
    let converged = outcome.numerical().termination == SolveTermination::Converged;
    Ok(converged.then(|| outcome.into_candidate()))
}

/// The points that hold the curve `id` in its place, its center first.
fn points_of(sketch: &Sketch2D, id: SketchEntityId) -> Result<Vec<SketchPoint2D>, SketchError> {
    let ids = match (sketch.circle(id), sketch.arc(id)) {
        (Ok(circle), _) => vec![circle.center],
        (_, Ok(arc)) => vec![arc.center, arc.start, arc.end],
        _ => vec![sketch.ellipse(id)?.center()],
    };
    ids.into_iter()
        .map(|id| sketch.point(id).copied())
        .collect()
}

/// A collinear line slides as little as possible.
fn keep_line_place(
    sketch: &Sketch2D,
    line: SketchEntityId,
    parameters: &ParameterSheet,
    anchors: &[SketchPoint2D],
) -> Result<Option<Sketch2D>, SketchError> {
    let [first, last] = sketch.line(line)?.endpoints;
    let ends = [*sketch.point(first)?, *sketch.point(last)?];
    let opts = SolveOptions::default();
    let Ok((outcome, _)) =
        sketch.solve_with_point_preferences(parameters, anchors, &ends, opts, || false)
    else {
        return Ok(None);
    };
    let converged = outcome.numerical().termination == SolveTermination::Converged;
    Ok(converged.then(|| outcome.into_candidate()))
}
