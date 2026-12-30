// SPDX-License-Identifier: GPL-2.0-only
//! The part of an Auto Dimension plan that a sketch needs (#4430): an addition that says nothing
//! new over-constrains the sketch, thus the plan leaves it out.

use super::{
    AutoDimensionEntry, AutoDimensionPlan, Sketch2D, SketchConstraintId, SketchError,
    SketchGeometricConstraintCreation,
};
use crate::parameter::ParameterCollection;
use oblikovati_solve::nonlinear::SolveOptions;

/// The sketch with the additions that the plan keeps, and the equations that say nothing new.
#[derive(Clone)]
struct RankTrial {
    geometry: Sketch2D,
    parameters: ParameterCollection<u64>,
    redundant: usize,
    /// The trial never goes into a document, thus its identities count down from the largest one
    /// and stay away from those of the document.
    next_id: u64,
}

/// Leave out the additions of `plan` that repeat what the sketch or an earlier addition sets.
/// Example: `let plan = keep_independent(&sketch, &parameters, plan)?;`.
pub(super) fn keep_independent(
    geometry: &Sketch2D,
    parameters: &ParameterCollection<u64>,
    plan: AutoDimensionPlan,
) -> Result<AutoDimensionPlan, SketchError> {
    if plan.constraints.is_empty() && plan.dimensions.is_empty() {
        return Ok(plan);
    }
    let mut trial = RankTrial {
        geometry: geometry.clone(),
        parameters: parameters.clone(),
        redundant: 0,
        next_id: u64::MAX,
    };
    trial.redundant = trial.count_redundant()?;
    Ok(AutoDimensionPlan {
        constraints: trial.keep(&plan.constraints, RankTrial::add_constraint)?,
        dimensions: trial.keep(&plan.dimensions, RankTrial::add_dimension)?,
    })
}

type AddTo<T> = fn(&mut RankTrial, &T) -> Result<(), SketchError>;

impl RankTrial {
    /// Take the additions that are independent. One analysis is enough for a group without a
    /// repeated addition; only a group that has one is divided.
    fn keep<T: Clone>(&mut self, items: &[T], add: AddTo<T>) -> Result<Vec<T>, SketchError> {
        if items.is_empty() {
            return Ok(Vec::new());
        }
        let mut candidate = self.clone();
        items
            .iter()
            .try_for_each(|item| add(&mut candidate, item))?;
        if candidate.count_redundant()? <= self.redundant {
            *self = candidate;
            return Ok(items.to_vec());
        }
        if items.len() == 1 {
            return Ok(Vec::new());
        }
        let (first, second) = items.split_at(items.len() / 2);
        let mut kept = self.keep(first, add)?;
        kept.extend(self.keep(second, add)?);
        Ok(kept)
    }

    fn add_constraint(
        &mut self,
        constraint: &SketchGeometricConstraintCreation,
    ) -> Result<(), SketchError> {
        let id = SketchConstraintId(self.trial_id());
        constraint.append(&mut self.geometry, id)
    }

    fn add_dimension(&mut self, entry: &AutoDimensionEntry) -> Result<(), SketchError> {
        let (id, parameter) = (self.trial_id(), self.trial_id());
        let name = format!("auto_dimension_trial_{parameter}");
        let quantity = entry.operands.dimension();
        self.parameters
            .insert_scalar_expression(parameter, &name, &entry.expression, quantity)
            .map_err(|cause| {
                SketchError::Definition(format!("size {:?}: {cause}", entry.expression))
            })?;
        let id = SketchConstraintId(id);
        entry.operands.append(&mut self.geometry, id, parameter)
    }

    fn trial_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id -= 1;
        id
    }

    fn count_redundant(&self) -> Result<usize, SketchError> {
        let tolerance = SolveOptions::default().rank_tolerance;
        let structure = self.geometry.analyze(&self.parameters, tolerance)?;
        Ok(structure.redundant_equations)
    }
}
