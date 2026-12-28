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
