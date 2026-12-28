// SPDX-License-Identifier: GPL-2.0-only
//! Feature-graph, model-state, visibility, and metadata mutations on [`PartDocument`].

use super::{PartDocument, PartFeatureGraph, invariants, model_states, validation_err};
use crate::{
    feature::{AuthoredFeature, FeatureId, part::PartFeatureDefinition},
    ipart_factory::IpartFactory,
    origin_visibility::OriginItem,
    shape_generator::ShapeGeneratorStudy,
};
use oblikovati_foundation::{DomainError, NamedViewCamera};

impl PartDocument {
    /// Take the features of another document, with their identities. An assembly lends its work
    /// features to a part this way (#4428).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartFeatureGraph};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// part.adopt_features(PartFeatureGraph::default());
    /// assert!(part.features().features().is_empty());
    /// ```
    pub fn adopt_features(&mut self, features: PartFeatureGraph) {
        for feature in features.features() {
            self.base.reservations_mut().reserve_through(feature.id().0);
            self.extras.model_states.register_feature(feature.id().0);
        }
        self.features = features;
        self.bump_generation();
    }

    /// Append a validated feature to the real `PartFeatureGraph` and register with model states.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::{PartDocument, PartFeatureDefinition};
    /// fn add(doc: &mut PartDocument, def: PartFeatureDefinition) {
    ///     let _id = doc.append_feature("Extrusion1", def);
    /// }
    /// ```
    pub fn append_feature(
        &mut self,
        name: &str,
        def: PartFeatureDefinition,
    ) -> Result<FeatureId, DomainError> {
        self.validate_reads(&def)?;
        let id = FeatureId(self.allocate_id()?);
        let reads = def.reads();
        self.features
            .append(AuthoredFeature::new(id, name, def, reads))
            .map_err(|e| validation_err("append feature", e))?;
        self.place_at_end_of_part(id)?;
        self.extras.model_states.register_feature(id.0);
        self.refresh_feature_reads()?;
        self.bump_generation();
        Ok(id)
    }

    /// A rolled-back part gets its new feature at the marker; behind it, nothing would compute it.
    fn place_at_end_of_part(&mut self, id: FeatureId) -> Result<(), DomainError> {
        let Some(marker) = self.features.end_of_part() else {
            return Ok(());
        };
        let placed = self.features.reorder(id, marker).and_then(|_| {
            let after = Some(marker + 1);
            self.features.set_end_of_part(after)
        });
        if let Err(cause) = placed {
            let removed = self.features.remove(id);
            removed.map_err(|cause| validation_err("append feature", cause))?;
            return Err(validation_err("append feature at the end of part", cause));
        }
        Ok(())
    }

    /// Replace an existing feature's definition after validating its read dependencies.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_foundation::DatumFeatureId as FeatureId;
    /// use oblikovati_part::{PartDocument, PartFeatureDefinition};
    /// fn edit(doc: &mut PartDocument, id: FeatureId, def: PartFeatureDefinition) {
    ///     let _ = doc.replace_feature(id, def);
    /// }
    /// ```
    pub fn replace_feature(
        &mut self,
        id: FeatureId,
        definition: PartFeatureDefinition,
    ) -> Result<(), DomainError> {
        self.validate_reads(&definition)?;
        let reads = definition.reads();
        self.features
            .replace(id, definition, reads)
            .map_err(|e| validation_err("replace feature", e))?;
        self.refresh_feature_reads()?;
        self.bump_generation();
        Ok(())
    }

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
        let scalars = self.feature_owned_scalar_ids(id)?;
        invariants::require_owned_scalars_unreferenced(
            id,
            &scalars,
            &self.features,
            &self.sketches,
        )?;
        self.features
            .remove(id)
            .map_err(|e| validation_err("delete feature", e))?;
        self.extras.model_states.forget_feature(id.0);
        self.remove_owned_scalars(&scalars)?;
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

    /// Query effective suppression of `id` in the active model-state and iPart member.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_foundation::DatumFeatureId as FeatureId;
    /// use oblikovati_part::PartDocument;
    /// fn check(doc: &PartDocument, id: FeatureId) {
    ///     let _suppressed = doc.feature_suppressed(id);
    /// }
    /// ```
    pub fn feature_suppressed(&self, id: FeatureId) -> Result<bool, DomainError> {
        let authored = self
            .features
            .get(id)
            .map_err(|e| validation_err("feature suppressed", e))?
            .suppressed();
        let state = self.extras.model_states.suppressed(id.0, authored);
        Ok(self
            .extras
            .ipart_factory
            .as_ref()
            .map_or(state, |f| f.suppressed(id.0, state)))
    }

    /// Suppress or unsuppress an existing feature in the active model-state scope.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_foundation::DatumFeatureId as FeatureId;
    /// use oblikovati_part::PartDocument;
    /// fn toggle(doc: &mut PartDocument, id: FeatureId) {
    ///     let _ = doc.set_suppressed(id, true);
    /// }
    /// ```
    pub fn set_suppressed(&mut self, id: FeatureId, suppressed: bool) -> Result<(), DomainError> {
        let authored = self
            .features
            .get(id)
            .map_err(|e| validation_err("set suppressed", e))?
            .suppressed();
        let factory = self.extras.ipart_factory.as_mut();
        if factory.is_some_and(|table| table.set_suppressed(id.0, suppressed)) {
            // The member table has this feature, and its value is the one that the part uses.
            self.bump_generation();
            return Ok(());
        }
        self.extras
            .model_states
            .set_suppressed(id.0, authored, suppressed);
        self.bump_generation();
        Ok(())
    }

    /// Rename an existing feature's display label to a non-empty name unique within the part.
    ///
    /// # Example
    /// ```ignore
    /// use crate::{document::PartDocument, feature::FeatureId};
    /// fn rename(doc: &mut PartDocument, id: FeatureId) {
    ///     doc.rename_feature(id, "HoodOuter").expect("unique feature name");
    /// }
    /// ```
    pub fn rename_feature(&mut self, id: FeatureId, name: &str) -> Result<(), DomainError> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(validation_err(
                format!("feature {} name {name:?}", id.0),
                "a non-empty feature name",
            ));
        }
        self.require_unique_feature_name(id, trimmed)?;
        self.features
            .rename(id, trimmed)
            .map_err(|e| validation_err(format!("rename feature id {}", id.0), e))?;
        self.bump_generation();
        Ok(())
    }

    fn require_unique_feature_name(&self, id: FeatureId, name: &str) -> Result<(), DomainError> {
        let clash = self
            .features
            .features()
            .iter()
            .any(|f| f.id() != id && f.name() == name);
        if clash {
            return Err(validation_err(
                format!("feature {} name {name:?}", id.0),
                "a name unique within the part",
            ));
        }
        Ok(())
    }

    /// Move the End-of-Part rollback marker.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// fn roll_back(doc: &mut PartDocument) {
    ///     let _ = doc.set_end_of_part(Some(1));
    /// }
    /// ```
    pub fn set_end_of_part(&mut self, position: Option<usize>) -> Result<(), DomainError> {
        self.features
            .set_end_of_part(position)
            .map_err(|e| validation_err("set end of part", e))?;
        self.bump_generation();
        Ok(())
    }

    /// Reorder a feature to `new_index` while enforcing causal dependency ordering.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_foundation::DatumFeatureId as FeatureId;
    /// use oblikovati_part::PartDocument;
    /// fn move_feature(doc: &mut PartDocument, id: FeatureId) {
    ///     let _ = doc.reorder_feature(id, 0);
    /// }
    /// ```
    pub fn reorder_feature(&mut self, id: FeatureId, new_index: usize) -> Result<(), DomainError> {
        self.features
            .reorder(id, new_index)
            .map_err(|e| validation_err("reorder feature", e))?;
        self.bump_generation();
        Ok(())
    }

    /// Add a new model-state member inheriting active overrides and return its stable ID.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// fn create_state(doc: &mut PartDocument) {
    ///     let _member = doc.add_model_state("Simplified");
    /// }
    /// ```
    pub fn add_model_state(&mut self, name: &str) -> Result<u64, DomainError> {
        let id = self.allocate_id()?;
        self.extras
            .model_states
            .insert(id, name)
            .map_err(|e| validation_err("add model state", e))?;
        self.bump_generation();
        Ok(id)
    }

    /// Switch the active model-state member, projecting its parameter expressions and re-solving.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// fn activate(doc: &mut PartDocument, member_id: u64) {
    ///     let _ = doc.set_active_model_state(member_id);
    /// }
    /// ```
    pub fn set_active_model_state(&mut self, member_id: u64) -> Result<(), DomainError> {
        self.extras
            .model_states
            .activate(member_id)
            .map_err(|e| validation_err("activate model state", e))?;
        model_states::project_active_parameters(&self.extras.model_states, &mut self.parameters)?;
        self.solve_dirty_sketches()?;
        self.bump_generation();
        Ok(())
    }

    /// Toggle visibility of an Origin plane, axis, or center point.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::{OriginItem, PartDocument};
    /// fn show_xy(doc: &mut PartDocument) {
    ///     doc.set_origin_visible(OriginItem::XyPlane, true);
    /// }
    /// ```
    pub fn set_origin_visible(&mut self, item: OriginItem, visible: bool) {
        self.extras.origin_visibility.set(item, visible);
        self.bump_generation();
    }

    /// Toggle visibility of a user-authored work plane, work axis, or work point.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_foundation::DatumFeatureId as FeatureId;
    /// use oblikovati_part::PartDocument;
    /// fn hide(doc: &mut PartDocument, id: FeatureId) {
    ///     let _ = doc.set_datum_visible(id, false);
    /// }
    /// ```
    pub fn set_datum_visible(&mut self, id: FeatureId, visible: bool) -> Result<(), DomainError> {
        self.features
            .set_datum_visible(id, visible)
            .map_err(|e| validation_err("datum visibility", e))?;
        self.bump_generation();
        Ok(())
    }

    /// Assign or update a display name for a body reference key.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// fn rename(doc: &mut PartDocument) {
    ///     doc.set_body_name("body:0", "Housing");
    /// }
    /// ```
    pub fn set_body_name(&mut self, key: impl Into<String>, name: impl Into<String>) {
        self.extras.body_names.insert(key.into(), name.into());
        self.bump_generation();
    }

    /// Clear a custom display name override for a body reference key so it reverts to its default.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// fn reset(doc: &mut PartDocument) {
    ///     doc.clear_body_name("body:0");
    /// }
    /// ```
    pub fn clear_body_name(&mut self, key: &str) {
        self.extras.body_names.remove(key);
        self.bump_generation();
    }

    /// Return whether a body identified by `key` is visible (defaults to `true`).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.body_visible("body:0"));
    /// ```
    pub fn body_visible(&self, key: &str) -> bool {
        self.extras
            .body_visibility
            .get(key)
            .copied()
            .unwrap_or_else(|| self.work_surface_visible(key))
    }

    /// Set visibility of a body identified by `key` and bump document generation.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// doc.set_body_visible("body:0", false);
    /// assert!(!doc.body_visible("body:0"));
    /// ```
    pub fn set_body_visible(&mut self, key: impl Into<String>, visible: bool) {
        let k = key.into();
        self.extras.body_visibility.insert(k.clone(), visible);
        self.set_work_surface_visible(k, visible);
    }

    /// Store or update a named camera view.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_foundation::NamedViewCamera;
    /// use oblikovati_part::PartDocument;
    /// fn save_view(doc: &mut PartDocument, camera: NamedViewCamera) {
    ///     let _ = doc.set_named_view("IsoFront", camera);
    /// }
    /// ```
    pub fn set_named_view(
        &mut self,
        name: &str,
        camera: NamedViewCamera,
    ) -> Result<(), DomainError> {
        self.extras
            .named_views
            .capture(name, camera)
            .map_err(|e| validation_err("named view", e))?;
        self.bump_generation();
        Ok(())
    }

    /// Set or replace the document preview picture bytes.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// fn clear_preview(doc: &mut PartDocument) {
    ///     doc.set_preview_picture(None);
    /// }
    /// ```
    pub fn set_preview_picture(&mut self, bytes: Option<Vec<u8>>) {
        self.extras.preview_picture = bytes;
        self.extras.preview_picture_raw = None;
        self.bump_generation();
    }

    /// Attach or replace the iPart factory definition.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::{IpartFactory, PartDocument};
    /// fn attach(doc: &mut PartDocument, factory: Option<IpartFactory>) {
    ///     doc.set_ipart_factory(factory);
    /// }
    /// ```
    pub fn set_ipart_factory(&mut self, factory: Option<IpartFactory>) {
        self.extras.ipart_factory = factory;
        self.bump_generation();
    }

    pub(crate) fn set_export_objects(
        &mut self,
        statuses: std::collections::BTreeMap<String, bool>,
    ) {
        self.extras.export_objects = statuses;
        self.bump_generation();
    }

    /// Store or clear the persisted Shape Generator study attached to this part (#4424).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// fn clear_study(doc: &mut PartDocument) {
    ///     doc.set_shape_generator_study(None);
    /// }
    /// ```
    pub fn set_shape_generator_study(&mut self, study: Option<ShapeGeneratorStudy>) {
        self.extras.shape_generator = study;
        self.bump_generation();
    }

    fn validate_reads(&self, def: &PartFeatureDefinition) -> Result<(), DomainError> {
        invariants::validate_feature_reads(def, &self.features, &self.sketches, &self.parameters)
    }

    fn remove_owned_scalars(&mut self, scalars: &[u64]) -> Result<(), DomainError> {
        for &param_id in scalars {
            self.parameters
                .remove_for_owner(param_id)
                .map_err(|e| validation_err("remove owned scalar", e))?;
        }
        Ok(())
    }

    pub(super) fn refresh_feature_reads(&mut self) -> Result<(), DomainError> {
        let mut snapshot = self.to_eval_snapshot();
        snapshot
            .refresh_prism_reads()
            .map_err(|e| validation_err("refresh feature reads", e))?;
        self.features = snapshot.work_geometry;
        Ok(())
    }
}
