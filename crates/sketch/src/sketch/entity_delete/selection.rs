// SPDX-License-Identifier: GPL-2.0-only
use super::{Sketch2D, SketchEntityDeletion, SketchEntityId, SketchError};
use crate::sketch::SketchConstraintId;
use std::collections::BTreeSet;

/// Typed editor intent; relation categories are checked against the seed, before any removal.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SketchDeletionSelection {
    pub entities: Vec<SketchEntityId>,
    pub dimensions: Vec<SketchConstraintId>,
    pub geometric_constraints: Vec<SketchConstraintId>,
}
impl Sketch2D {
    /// Remove one mixed selection atomically, retiring each relation once in authored order.
    /// Example: `let retired = sketch.delete_selection(&selection)?;`.
    pub fn delete_selection(
        &mut self,
        selected: &SketchDeletionSelection,
    ) -> Result<SketchEntityDeletion, SketchError> {
        let mut retired = self.validate_selected_relations(selected)?;
        let mut candidate = self.clone();
        for &id in &retired {
            candidate.remove_authored_relation(id, selected.dimensions.contains(&id))?;
        }
        let mut report = candidate.delete_entities(&selected.entities)?;
        retired.extend(report.constraints.iter().map(|row| row.id));
        report.constraints = self.collect_retired_constraints(&retired);
        *self = candidate;
        Ok(report)
    }

    fn collect_retired_constraints(
        &self,
        retired: &BTreeSet<SketchConstraintId>,
    ) -> Vec<super::SketchConstraint> {
        self.constraints
            .iter()
            .filter(|row| retired.contains(&row.id))
            .cloned()
            .collect()
    }
    /// Remove entities and relations of any category as one change.
    ///
    /// # Example
    /// ```
    /// let mut sketch = oblikovati_sketch::Sketch2D::default();
    /// assert!(sketch.delete_items(&[], &[]).unwrap().entities.is_empty());
    /// ```
    pub fn delete_items(
        &mut self,
        entities: &[SketchEntityId],
        relations: &[SketchConstraintId],
    ) -> Result<SketchEntityDeletion, SketchError> {
        let (dimensions, geometric_constraints) = relations
            .iter()
            .partition(|id| self.dimension_source(**id).is_ok());
        self.delete_selection(&SketchDeletionSelection {
            entities: entities.to_vec(),
            dimensions,
            geometric_constraints,
        })
    }
    fn validate_selected_relations(
        &self,
        selected: &SketchDeletionSelection,
    ) -> Result<BTreeSet<SketchConstraintId>, SketchError> {
        selected
            .entities
            .iter()
            .try_for_each(|&id| self.entity_kind(id).map(|_| ()))?;
        selected
            .dimensions
            .iter()
            .try_for_each(|&id| self.dimension_source(id).map(|_| ()))?;
        let geos = &selected.geometric_constraints;
        geos.iter()
            .try_for_each(|&id| self.geometric_constraint_index(id).map(|_| ()))?;
        let removed: BTreeSet<_> = geos.iter().copied().collect();
        self.require_corner_connectivity_after_removing(&removed, &selected.entities)?;
        Ok(selected.dimensions.iter().chain(geos).copied().collect())
    }
}
