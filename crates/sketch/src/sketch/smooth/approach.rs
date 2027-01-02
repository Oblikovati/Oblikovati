// SPDX-License-Identifier: GPL-2.0-only
//! The way of a new Smooth relation from the drawn shape to a smooth join (#4430).
//!
//! The curvature at a join is far from linear in the fit points. One large step of the solver went
//! over all near shapes, and a fit point stopped 20 cm away. The curves lose the angle and the
//! difference of their curvatures in small shares, thus each shape is near the one before it.

use super::super::{
    Sketch2D, SketchConstraintId, SketchEntityId, SketchError, SketchPoint2D, SketchRelationId,
    constraint::PlanarConstraint, grounded::GroundedSketch, residual::PlanarEquation,
};
use crate::parameter::ParameterCollection;
use oblikovati_solve::{
    nonlinear::{SolveOptions, SolveTermination, solve_constraints_with_constants},
    residual::evaluate_residuals,
};

/// The angle that the join loses in one step, in radians.
const TURN_OF_STEP: f64 = 0.05; // tol:numeric
const MOST_STEPS: usize = 64;

impl Sketch2D {
    /// This sketch with the new Smooth relation of `curves` satisfied along small steps, or as it
    /// is when a step has no solution.
    pub(super) fn approach_smooth(
        &self,
        parameters: &ParameterCollection<u64>,
        anchors: &[SketchPoint2D],
        curves: [SketchEntityId; 2],
        options: SolveOptions,
    ) -> Result<Self, SketchError> {
        let mut prepared = super::super::grounded::prepare(self, parameters, anchors)?;
        let Some(source) = self.smooth_source(&prepared, curves) else {
            return Ok(self.clone());
        };
        let Some(values) = close_gap(&mut prepared, source, options) else {
            return Ok(self.clone());
        };
        self.candidate_values(&prepared.restore(&values)?)
    }

    /// The place of the relation in the equations.
    fn smooth_source(
        &self,
        prepared: &GroundedSketch,
        curves: [SketchEntityId; 2],
    ) -> Option<usize> {
        let id: SketchConstraintId = self.constraints().iter().find_map(|constraint| {
            (constraint.relation == PlanarConstraint::Smooth { curves }).then_some(constraint.id)
        })?;
        let origins = &prepared.origins;
        origins
            .iter()
            .position(|origin| *origin == SketchRelationId::Authored(id))
    }
}

/// The values with a smooth join, or nothing when a step has no solution.
fn close_gap(
    prepared: &mut GroundedSketch,
    source: usize,
    options: SolveOptions,
) -> Option<Vec<f64>> {
    let mut values = prepared.values.clone();
    let whole = gap_of(prepared, source, &values)?;
    let steps = ((whole[0].abs() / TURN_OF_STEP).ceil() as usize).clamp(1, MOST_STEPS);
    for step in (0..steps).rev() {
        if let PlanarEquation::Smooth { gap, .. } = prepared.equation_mut(source) {
            *gap = whole.map(|part| part * step as f64 / steps as f64);
        }
        values = solve_step(prepared, &values, options)?;
    }
    Some(values)
}

fn solve_step(
    prepared: &GroundedSketch,
    values: &[f64],
    options: SolveOptions,
) -> Option<Vec<f64>> {
    let (blocks, constants) = (prepared.blocks(), &prepared.constants);
    let solved =
        solve_constraints_with_constants(values, &blocks, constants, options, || false).ok()?;
    (solved.termination == SolveTermination::Converged).then_some(solved.values)
}

/// The angle and the difference of the curvatures at the join. A relation without a curvature has
/// one equation.
fn gap_of(prepared: &GroundedSketch, source: usize, values: &[f64]) -> Option<[f64; 2]> {
    let blocks = prepared.blocks();
    let evaluation = evaluate_residuals(values, &blocks[source..=source]).ok()?;
    let rows = evaluation.values();
    Some([*rows.first()?, rows.get(1).copied().unwrap_or(0.0)])
}
