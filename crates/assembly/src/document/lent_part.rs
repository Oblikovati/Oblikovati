// SPDX-License-Identifier: GPL-2.0-only
//! The part that has the sketches and the work features of an assembly (#4428). They are the same
//! things as in a part, thus a part borrows them, and the assembly takes them back after an edit.

use super::AssemblyDocument;
use crate::document_ops::doc_err;
use oblikovati_api::wire::ConstraintGeomRef;
use oblikovati_foundation::{DatumFeatureId, Document, DomainError};
use oblikovati_part::{
    EvaluatedPart, OriginItem, PartDocument, PartEvaluationService, PartFeatureDefinition,
    PartFeatureGraph,
};
use std::collections::BTreeSet;

impl AssemblyDocument {
    /// A part with the identity, the parameters, the sketches, and the work features of this
    /// assembly. It has no body.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let doc = oblikovati_assembly::AssemblyDocument::new(DocumentId::new(1).unwrap(), "A");
    /// assert!(doc.lend_part().unwrap().sketches().sketches().is_empty());
    /// ```
    pub fn lend_part(&self) -> Result<PartDocument, DomainError> {
        let mut part = PartDocument::new(self.base().id(), "Assembly Sketches");
        part.adopt_features(self.work_features()?);
        for item in self.origin_fixed_sizes() {
            part.set_origin_auto_resize(*item, false);
        }
        let (sketches, last_id) = (self.sketches.clone(), self.last_identity());
        part.edit_spatial_sketches(|own, _, ids| {
            *own = sketches;
            ids.reserve_through(last_id);
            Ok(())
        })?;
        // This also solves the sketches for the present values of the parameters.
        part.replace_parameters(self.parameters.clone())?;
        Ok(part)
    }

    /// Take the contents of the part of [`Self::lend_part`] back after an edit.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let mut doc = oblikovati_assembly::AssemblyDocument::new(DocumentId::new(1).unwrap(), "A");
    /// let lent = doc.lend_part().unwrap();
    /// doc.take_back(&lent).unwrap();
    /// assert!(doc.sketches().sketches().is_empty());
    /// ```
    pub fn take_back(&mut self, part: &PartDocument) -> Result<(), DomainError> {
        let features = part.features();
        let recipe = features
            .part_recipe()
            .map_err(|cause| doc_err("work features", cause.to_string()))?;
        self.wire_state.aux.work_features = (!features.features().is_empty()).then_some(recipe);
        self.wire_state.aux.origin_fixed_sizes = part.origin_fixed_sizes().clone();
        let last_id = part.base().reservations().high_water();
        self.sketches = part.sketches().clone();
        self.parameters = part.parameters().clone();
        self.next_sketch_id = last_id.saturating_add(1);
        self.base_mut().reservations_mut().reserve_through(last_id);
        self.touch();
        Ok(())
    }

    /// The origin planes and axes that keep a constant size in the view.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let doc = oblikovati_assembly::AssemblyDocument::new(DocumentId::new(1).unwrap(), "A");
    /// assert!(doc.origin_fixed_sizes().is_empty());
    /// ```
    pub fn origin_fixed_sizes(&self) -> &BTreeSet<OriginItem> {
        &self.wire_state.aux.origin_fixed_sizes
    }

    /// Tells if a relationship holds a component on a work feature of this assembly.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let doc = oblikovati_assembly::AssemblyDocument::new(DocumentId::new(1).unwrap(), "A");
    /// assert!(!doc.uses_work_features());
    /// ```
    pub fn uses_work_features(&self) -> bool {
        // Only a work feature of the assembly has a text such as "plane/4" without a component.
        let is_own = |side: &ConstraintGeomRef| side.occurrence == 0 && side.entity.contains('/');
        let state = &self.wire_state;
        let thirds = state.constraint_extras.values();
        state
            .constraints
            .iter()
            .any(|row| is_own(&row.a) || is_own(&row.b))
            || state
                .joints
                .iter()
                .any(|row| is_own(&row.a) || is_own(&row.b))
            || thirds
                .filter_map(|extras| extras.third.as_ref())
                .any(is_own)
    }

    /// The work features of this assembly with their geometry, such as `plane/4`. This copies and
    /// solves all sketches, thus a caller keeps the result.
    pub(crate) fn evaluate_work_features(&self) -> Result<EvaluatedPart, DomainError> {
        let mut part = self.lend_part()?;
        PartEvaluationService::new().evaluate(&mut part)
    }

    /// Authored User Coordinate Systems belonging to this assembly, in creation order (#4433).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let doc = oblikovati_assembly::AssemblyDocument::new(DocumentId::new(1).unwrap(), "A");
    /// assert!(doc.ucs_feature_rows().is_empty());
    /// ```
    pub fn ucs_feature_rows(&self) -> Vec<(DatumFeatureId, String, bool)> {
        let Ok(features) = self.work_features() else {
            return Vec::new();
        };
        features
            .features()
            .iter()
            .filter(|node| matches!(node.definition(), PartFeatureDefinition::Ucs(_)))
            .map(|node| (node.id(), node.name().to_owned(), node.suppressed()))
            .collect()
    }

    fn work_features(&self) -> Result<PartFeatureGraph, DomainError> {
        let Some(recipe) = &self.wire_state.aux.work_features else {
            return Ok(PartFeatureGraph::default());
        };
        PartFeatureGraph::from_part_recipe(recipe)
            .map_err(|cause| doc_err("work features", cause.to_string()))
    }

    /// The highest identity in use; a sketch, an entity, and a parameter have one list.
    fn last_identity(&self) -> u64 {
        let own = [
            self.base().reservations().high_water(),
            self.next_sketch_id.saturating_sub(1),
        ];
        let entities = self.sketches.entity_ids().into_iter();
        let used = entities.chain(self.sketches.sketch_ids()).chain(own);
        let last = used.chain(self.parameters.ids().iter().copied()).max();
        last.unwrap_or_default()
    }
}

#[cfg(test)]
#[path = "lent_part_tests.rs"]
mod tests;
