// SPDX-License-Identifier: GPL-2.0-only
//! A shape point that the user picked on a curve stays on this curve (#4308).

use super::tool_recipe::ToolPoint;
use crate::sketch::{
    PlacedShape, PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchError,
    SketchPlacementRecipe,
};
use oblikovati_foundation::RecipeIdAllocator;
use oblikovati_parameters::ParameterSheet;
use oblikovati_solve::nonlinear::SolveOptions;

/// Relate each new point of `placed` to the curve or to the sketch point that the user picked there.
///
/// A point of the sketch keeps its own relations. An ellipse and a spline have no such relation in
/// the solver, thus a point on them only has its position.
pub(super) fn keep_on_curves(
    (shape, placed): (&SketchPlacementRecipe, &PlacedShape),
    picked: &[ToolPoint],
    sketch: &mut Sketch2D,
    parameters: &ParameterSheet,
    ids: &mut RecipeIdAllocator,
) -> Result<(), SketchError> {
    for pick in picked {
        let index = shape.points.iter().position(|at| *at == pick.at);
        let point = index.and_then(|index| placed.points.get(index));
        let relation = point.and_then(|point| relation_to_pick(sketch, *point, pick));
        if let Some(relation) = relation {
            add_unless_repeated(sketch, relation, parameters, ids)?;
        }
    }
    Ok(())
}

fn relation_to_pick(
    sketch: &Sketch2D,
    point: SketchEntityId,
    pick: &ToolPoint,
) -> Option<PlanarConstraint> {
    let on_curve = pick.curve.and_then(|curve| point_on(sketch, point, curve));
    on_curve.or_else(|| same_place(point, pick.owned))
}

/// A shape that uses the picked point as its own needs no relation.
fn same_place(point: SketchEntityId, picked: Option<SketchEntityId>) -> Option<PlanarConstraint> {
    let picked = picked.filter(|picked| *picked != point)?;
    Some(PlanarConstraint::Coincident {
        points: [picked, point],
    })
}

fn point_on(
    sketch: &Sketch2D,
    point: SketchEntityId,
    curve: SketchEntityId,
) -> Option<PlanarConstraint> {
    if sketch.line(curve).is_ok() {
        return Some(PlanarConstraint::PointOnLine { point, line: curve });
    }
    let circular = sketch.is_circular(curve);
    circular.then_some(PlanarConstraint::PointOnCircularCurve { point, curve })
}

/// Add the relation. One that says nothing new is left out, because it would over-constrain the
/// sketch; then the result is `None`.
pub(super) fn add_unless_repeated(
    sketch: &mut Sketch2D,
    relation: PlanarConstraint,
    parameters: &ParameterSheet,
    ids: &mut RecipeIdAllocator,
) -> Result<Option<SketchConstraintId>, SketchError> {
    let mut candidate = sketch.clone();
    let id = new_relation_id(ids)?;
    candidate.add_constraint(id, relation)?;
    if redundant(&candidate, parameters)? > redundant(sketch, parameters)? {
        return Ok(None);
    }
    *sketch = candidate;
    Ok(Some(id))
}

pub(super) fn new_relation_id(
    ids: &mut RecipeIdAllocator,
) -> Result<SketchConstraintId, SketchError> {
    let id = ids.allocate();
    id.map(SketchConstraintId)
        .map_err(|cause| SketchError::Definition(format!("inferred relation: {cause}")))
}

fn redundant(sketch: &Sketch2D, parameters: &ParameterSheet) -> Result<usize, SketchError> {
    let tolerance = SolveOptions::default().rank_tolerance;
    let structure = sketch.analyze(parameters, tolerance)?;
    Ok(structure.redundant_equations)
}
