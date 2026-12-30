// SPDX-License-Identifier: GPL-2.0-only
//! Deletion of a feature with the parameters that only this feature used.

use super::{PartDocument, invariants, validation_err};
use crate::feature::FeatureId;
use oblikovati_foundation::DomainError;

impl PartDocument {
    /// Delete a feature if unreferenced by downstream features or sketches, cleaning owned scalars.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_foundation::DatumFeatureId as FeatureId;
    /// use oblikovati_part::PartDocument;
    /// fn remove(doc: &mut PartDocument, id: FeatureId) {
    ///     let _ = doc.delete_feature(id);
    /// }
    /// ```
    pub fn delete_feature(&mut self, id: FeatureId) -> Result<(), DomainError> {
        invariants::require_feature_unreferenced_by_sketches(id, &self.sketches)?;
        self.delete_unused_members(id)?;
        let scalars = self.feature_owned_scalar_ids(id)?;
        invariants::require_owned_scalars_unreferenced(
            id,
            &scalars,
            &self.features,
            &self.sketches,
        )?;
        let sizes = self.size_parameters(id);
        self.features
            .remove(id)
            .map_err(|e| validation_err("delete feature", e))?;
        self.extras.model_states.forget_feature(id.0);
        self.remove_owned_scalars(&scalars)?;
        self.remove_unread_parameters(&sizes)?;
        self.bump_generation();
        Ok(())
    }

    fn feature_owned_scalar_ids(&self, id: FeatureId) -> Result<Vec<u64>, DomainError> {
        let feature = self
            .features
            .get(id)
            .map_err(|e| validation_err("delete feature", e))?;
        Ok(feature
            .owned_scalars()
            .iter()
            .map(|b| b.parameter)
            .collect())
    }

    fn remove_owned_scalars(&mut self, scalars: &[u64]) -> Result<(), DomainError> {
        for &param_id in scalars {
            self.parameters
                .remove_for_owner(param_id)
                .map_err(|e| validation_err("remove owned scalar", e))?;
        }
        Ok(())
    }
}
