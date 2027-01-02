// SPDX-License-Identifier: GPL-2.0-only

//! Deletion of sketch geometry with everything that only this geometry used (#4308).

use super::{
    PartDocument, invariants, model_states, sketch_curve_points::CurvePoints, validation_err,
};
use crate::feature::{AuthoredFeature, FeatureId, FeatureReadKey, part::PartFeatureDefinition};
use oblikovati_foundation::{DomainError, SketchConstraintId};
use oblikovati_sketch::{DocumentSketchId, SketchEntityId, SketchError};
use std::collections::BTreeSet;

impl PartDocument {
    /// Delete entities and relations of a sketch, the relations that need them, and the parameters
    /// of the deleted dimensions. Returns the number of deleted entities.
    ///
    /// A parameter stays when an expression or a feature still uses it.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// use oblikovati_sketch::{DocumentSketchId, SketchEntityId};
    /// fn delete_one(part: &mut PartDocument, sketch: DocumentSketchId) {
    ///     assert!(part.delete_sketch_items(sketch, &[SketchEntityId(3)], &[]).unwrap() >= 1);
    /// }
    /// ```
    pub fn delete_sketch_items(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
        relations: &[SketchConstraintId],
    ) -> Result<usize, DomainError> {
        let mut geometry = self.sketch_geometry(sketch)?.clone();
        let deleted = geometry
            .delete_items(entities, relations)
            .map_err(SketchError::into_domain_error)?;
        let before = self.dimension_parameters();
        self.replace_sketch_geometry(sketch, geometry)?;
        self.remove_unread_parameters(&before)?;
        Ok(deleted.entities.len())
    }

    /// Solve the sketches after an edit. The parameters of deleted `dimensions` go away, and the
    /// `points` on deleted curves become free.
    pub(super) fn finish_sketch_parameter_edit(
        &mut self,
        (dimensions, points): (BTreeSet<u64>, CurvePoints),
    ) -> Result<(), DomainError> {
        self.free_points_without_curve(points)?;
        self.solve_dirty_sketches()?;
        self.refresh_feature_reads()?;
        self.remove_unread_parameters(&dimensions)?;
        self.bump_generation();
        Ok(())
    }

    /// The parameters of all sketch dimensions.
    pub(super) fn dimension_parameters(&self) -> BTreeSet<u64> {
        let sketches = self.sketches.sketches().iter();
        let dimensions = sketches.flat_map(|placed| placed.geometry().dimension_parameters());
        dimensions.map(|(_, parameter)| parameter).collect()
    }

    /// The model parameters that a feature made for its own sizes.
    ///
    /// A parameter belongs to the oldest feature that reads it; a sketch dimension has its own.
    pub(crate) fn size_parameters(&self, feature: FeatureId) -> BTreeSet<u64> {
        let Ok(owner) = self.features.get(feature) else {
            return BTreeSet::new();
        };
        let mut sizes = parameters_read_by(owner);
        sizes.retain(|id| self.is_model_parameter(*id));
        let older = self.features.features().iter();
        for other in older.filter(|other| other.id() < feature) {
            sizes.retain(|id| {
                !other
                    .reads()
                    .keys()
                    .contains(&FeatureReadKey::Parameter(*id))
            });
        }
        &sizes - &self.dimension_parameters()
    }

    fn is_model_parameter(&self, id: u64) -> bool {
        let state = self.parameters.get(id);
        state.is_some_and(|state| state.kind == oblikovati_api::types::MODEL_PARAM)
    }

    /// Remove each parameter in `before` that no sketch, feature, or expression uses now.
    /// The newest one goes first, because its expression can read an older one.
    pub(crate) fn remove_unread_parameters(
        &mut self,
        before: &BTreeSet<u64>,
    ) -> Result<(), DomainError> {
        let mut used = self.dimension_parameters();
        let sketches = self.sketches.sketches().iter();
        used.extend(sketches.flat_map(|placed| placed.geometry().parameter_dependencies()));
        for parameter in before.iter().rev().filter(|id| !used.contains(id)) {
            self.remove_unread_parameter(*parameter)?;
        }
        Ok(())
    }

    fn remove_unread_parameter(&mut self, parameter: u64) -> Result<(), DomainError> {
        if self.parameters.get(parameter).is_none() {
            return Ok(());
        }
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

fn parameters_read_by(feature: &AuthoredFeature<PartFeatureDefinition>) -> BTreeSet<u64> {
    let keys = feature.reads().keys().iter();
    let parameters = keys.filter_map(|key| match key {
        FeatureReadKey::Parameter(id) => Some(*id),
        _ => None,
    });
    parameters.collect()
}
