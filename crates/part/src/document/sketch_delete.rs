// SPDX-License-Identifier: GPL-2.0-only

//! Deletion of sketch geometry with everything that only this geometry used (#4308).

use super::{PartDocument, invariants, model_states, validation_err};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::{DocumentSketchId, Sketch2D, SketchEntityId, SketchError};
use std::collections::BTreeSet;

impl PartDocument {
    /// Delete entities of a sketch, the relations that need them, and the parameters of the
    /// deleted dimensions. Returns the number of deleted entities.
    ///
    /// A parameter stays when an expression or a feature still uses it.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// use oblikovati_sketch::{DocumentSketchId, SketchEntityId};
    /// fn delete_one(part: &mut PartDocument, sketch: DocumentSketchId) {
    ///     assert!(part.delete_sketch_entities(sketch, &[SketchEntityId(3)]).unwrap() >= 1);
    /// }
    /// ```
    pub fn delete_sketch_entities(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
    ) -> Result<usize, DomainError> {
        let mut geometry = self.sketch_geometry(sketch)?.clone();
        let before = dimension_parameters(&geometry);
        let deleted = geometry
            .delete_entities(entities)
            .map_err(SketchError::into_domain_error)?;
        let after = dimension_parameters(&geometry);
        self.replace_sketch_geometry(sketch, geometry)?;
        for parameter in before.difference(&after) {
            self.remove_unused_dimension_parameter(*parameter)?;
        }
        Ok(deleted.entities.len())
    }

    fn remove_unused_dimension_parameter(&mut self, parameter: u64) -> Result<(), DomainError> {
        let used_by_feature =
            invariants::require_parameter_unreferenced(parameter, &self.features).is_err();
        let readers = self.parameters.authored_readers(parameter);
        let used_by_expression = readers.is_ok_and(|readers| !readers.is_empty());
        if used_by_feature || used_by_expression {
            return Ok(());
        }
        self.parameters
            .remove_for_owner(parameter)
            .map_err(|cause| validation_err("deleted sketch dimension", cause))?;
        model_states::sync_changed_parameters(&mut self.extras.model_states, &self.parameters, &[])
    }
}

fn dimension_parameters(sketch: &Sketch2D) -> BTreeSet<u64> {
    let dimensions = sketch.dimension_parameters().into_iter();
    dimensions.map(|(_, _, parameter)| parameter).collect()
}
