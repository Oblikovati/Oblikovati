// SPDX-License-Identifier: GPL-2.0-only
//! Deletion of a feature with the parameters that only this feature used.

use super::{PartDocument, invariants, validation_err};
use crate::{
    feature::{FeatureId, FeatureReadKey, part::PartFeatureDefinition},
    history::DocumentSnapshot,
};
use oblikovati_foundation::DomainError;

/// The same feature without the reference to `plane`; `None` when it needs the plane otherwise.
fn with_stored_plane(
    snapshot: &DocumentSnapshot,
    reader: &PartFeatureDefinition,
    plane: FeatureId,
) -> Result<Option<PartFeatureDefinition>, DomainError> {
    let PartFeatureDefinition::Surfacing(curve) = reader else {
        return Ok(None);
    };
    let stored = curve.with_stored_plane(snapshot, plane);
    let stored = stored.map_err(|cause| validation_err("store the plane", cause))?;
    Ok(stored.map(|stored| PartFeatureDefinition::Surfacing(Box::new(stored))))
}

impl PartDocument {
    /// Delete a feature if unreferenced by downstream features or sketches, cleaning owned scalars.
    /// A flat curve does not keep its plane in the part: it stores the place of the plane (#4405).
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
        self.keep_flat_curves_in_place(id)?;
        let removed = self.features.remove(id);
        removed.map_err(|e| validation_err("delete feature", e))?;
        self.extras.model_states.forget_feature(id.0);
        self.remove_owned_scalars(&scalars)?;
        self.remove_unread_parameters(&sizes)?;
        self.bump_generation();
        Ok(())
    }

    /// Store the place of the plane `id` in each flat curve that uses it. When a different feature
    /// also uses the plane, nothing changes and the removal tells its readers.
    fn keep_flat_curves_in_place(&mut self, id: FeatureId) -> Result<(), DomainError> {
        let key = FeatureReadKey::Feature(id);
        let features = self.features.features().iter();
        let readers: Vec<_> = features
            .filter(|it| it.reads().keys().contains(&key))
            .collect();
        if readers.is_empty() {
            return Ok(());
        }
        let snapshot = self.to_eval_snapshot();
        let kept = readers.into_iter().map(|reader| {
            let curve = with_stored_plane(&snapshot, reader.definition(), id)?;
            Ok(curve.map(|curve| (reader.id(), curve)))
        });
        let kept: Option<Vec<_>> = kept.collect::<Result<_, DomainError>>()?;
        let mut kept = kept.unwrap_or_default().into_iter();
        kept.try_for_each(|(reader, curve)| self.replace_feature(reader, curve))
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
