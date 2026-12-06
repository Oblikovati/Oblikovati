// SPDX-License-Identifier: GPL-2.0-only
//! Validated parameter, sketch, feature-graph, and metadata mutations on `PartDocument`.

use super::{PartDocument, invariants, validation_err};
use crate::{
    feature::{AuthoredFeature, FeatureId, part::PartFeatureDefinition},
    ipart_factory::IpartFactory,
    origin_visibility::OriginItem,
};
use oblikovati_foundation::{Document, DomainError, NamedViewCamera, ParameterId};
use oblikovati_sketch::{DocumentSketchId, Sketch2D, SketchPlane};

impl PartDocument {
    /// Attach a named source Part document for Derived Part feature evaluation.
    pub fn register_derived_source(&mut self, path: impl Into<String>, source: &PartDocument) {
        self.derived_sources
            .insert(path.into(), source.to_eval_snapshot());
        self.bump_generation();
    }

    /// Add a user parameter and refresh any dependent sketches transitively.
    pub fn add_user_parameter(
        &mut self,
        name: &str,
        expression: &str,
    ) -> Result<ParameterId, DomainError> {
        let id = self.allocate_id()?;
        self.parameters
            .insert_expression(id, name, oblikovati_api::types::USER_PARAM, expression)
            .map_err(|e| validation_err("parameter", e))?;
        let pid = ParameterId::new(id)?;
        self.on_parameters_changed(&[pid])?;
        Ok(pid)
    }

    /// Update a parameter expression by name and transitively re-solve dependent sketches.
    pub fn set_parameter_expression(
        &mut self,
        name: &str,
        expression: &str,
    ) -> Result<ParameterId, DomainError> {
        let id = self
            .parameters
            .find(name)
            .ok_or_else(|| validation_err(format!("parameter {name:?}"), "existing parameter"))?;
        self.parameters
            .set_expression(id, expression)
            .map_err(|e| validation_err("parameter expression", e))?;
        let pid = ParameterId::new(id)?;
        self.on_parameters_changed(&[pid])?;
        Ok(pid)
    }

    /// Remove a user parameter if no feature references it.
    pub fn remove_parameter(&mut self, name: &str) -> Result<(), DomainError> {
        let id = self
            .parameters
            .find(name)
            .ok_or_else(|| validation_err(format!("parameter {name:?}"), "existing parameter"))?;
        invariants::require_parameter_unreferenced(id, &self.features)?;
        self.parameters
            .remove(id)
            .map_err(|e| validation_err("remove parameter", e))?;
        self.bump_generation();
        Ok(())
    }

    /// Create a planar 2D sketch on `plane` and return its typed ID.
    pub fn add_sketch(
        &mut self,
        name: &str,
        plane: SketchPlane,
        geometry: Sketch2D,
    ) -> Result<DocumentSketchId, DomainError> {
        let raw_id = self.allocate_id()?;
        let sketch_id = DocumentSketchId(raw_id);
        self.sketches
            .add(sketch_id, name, plane, geometry)
            .map_err(|e| validation_err("add sketch", e))?;
        self.solve_dirty_sketches()?;
        self.bump_generation();
        Ok(sketch_id)
    }

    /// Create a planar 2D sketch directly on a named planar B-Rep face (`ADR-0042`).
    pub fn add_sketch_on_face(
        &mut self,
        name: &str,
        face: oblikovati_foundation::WorkPlaneFaceReference,
        geometry: Sketch2D,
    ) -> Result<DocumentSketchId, DomainError> {
        let raw_id = self.allocate_id()?;
        let sketch_id = DocumentSketchId(raw_id);
        self.sketches
            .add_on_face(sketch_id, name, face, geometry)
            .map_err(|e| validation_err("add sketch on face", e))?;
        self.solve_dirty_sketches()?;
        self.bump_generation();
        Ok(sketch_id)
    }

    /// Attach an existing sketch to a WorkPlane feature (`ADR-0042`).
    pub fn attach_sketch_to_work_plane(
        &mut self,
        sketch_id: DocumentSketchId,
        work_plane: FeatureId,
    ) -> Result<(), DomainError> {
        self.sketches
            .attach_work_plane(sketch_id, work_plane)
            .map_err(|e| validation_err("attach sketch to work plane", e))?;
        self.bump_generation();
        Ok(())
    }

    /// Replace a sketch's 2D geometry and solve it against current parameters.
    pub fn replace_sketch_geometry(
        &mut self,
        sketch_id: DocumentSketchId,
        geometry: Sketch2D,
    ) -> Result<(), DomainError> {
        self.sketches
            .replace_geometry(sketch_id, geometry)
            .map_err(|e| validation_err("replace sketch geometry", e))?;
        self.solve_dirty_sketches()?;
        self.refresh_feature_reads()?;
        self.bump_generation();
        Ok(())
    }

    /// Delete a sketch only when no feature references it.
    pub fn delete_sketch(&mut self, sketch_id: DocumentSketchId) -> Result<(), DomainError> {
        invariants::require_sketch_unreferenced(sketch_id.0, &self.features)?;
        self.sketches
            .remove(sketch_id)
            .map_err(|e| validation_err("delete sketch", e))?;
        self.bump_generation();
        Ok(())
    }

    /// Append a validated feature to the real `PartFeatureGraph`.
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
        self.refresh_feature_reads()?;
        self.bump_generation();
        Ok(id)
    }

    fn validate_reads(&self, def: &PartFeatureDefinition) -> Result<(), DomainError> {
        invariants::validate_feature_reads(def, &self.features, &self.sketches, &self.parameters)
    }

    /// Replace an existing feature's definition after validating its read dependencies.
    pub fn replace_feature(
        &mut self,
        id: FeatureId,
        definition: PartFeatureDefinition,
    ) -> Result<(), DomainError> {
        invariants::validate_feature_reads(
            &definition,
            &self.features,
            &self.sketches,
            &self.parameters,
        )?;
        let reads = definition.reads();
        self.features
            .replace(id, definition, reads)
            .map_err(|e| validation_err("replace feature", e))?;
        self.refresh_feature_reads()?;
        self.bump_generation();
        Ok(())
    }

    /// Delete a feature if no downstream feature reads it (ubiquitous Part API).
    pub fn delete_feature(&mut self, id: FeatureId) -> Result<(), DomainError> {
        self.features
            .remove(id)
            .map_err(|e| validation_err("delete feature", e))?;
        self.bump_generation();
        Ok(())
    }

    /// Suppress or unsuppress an existing feature.
    pub fn set_suppressed(&mut self, id: FeatureId, suppressed: bool) -> Result<(), DomainError> {
        self.features
            .set_suppressed(id, suppressed)
            .map_err(|e| validation_err("set suppressed", e))?;
        self.bump_generation();
        Ok(())
    }

    /// Move the End-of-Part rollback marker.
    pub fn set_end_of_part(&mut self, position: Option<usize>) -> Result<(), DomainError> {
        self.features
            .set_end_of_part(position)
            .map_err(|e| validation_err("set end of part", e))?;
        self.bump_generation();
        Ok(())
    }

    /// Reorder a feature to `new_index` while enforcing causal dependency ordering.
    pub fn reorder_feature(&mut self, id: FeatureId, new_index: usize) -> Result<(), DomainError> {
        self.features
            .reorder(id, new_index)
            .map_err(|e| validation_err("reorder feature", e))?;
        self.bump_generation();
        Ok(())
    }

    /// Toggle visibility of an Origin plane, axis, or center point.
    pub fn set_origin_visible(&mut self, item: OriginItem, visible: bool) {
        self.origin_visibility.set(item, visible);
        self.bump_generation();
    }

    /// Assign or update a display name for a body reference key.
    pub fn set_body_name(&mut self, key: impl Into<String>, name: impl Into<String>) {
        self.body_names.insert(key.into(), name.into());
        self.bump_generation();
    }

    /// Store or update a named camera view.
    pub fn set_named_view(
        &mut self,
        name: &str,
        camera: NamedViewCamera,
    ) -> Result<(), DomainError> {
        self.named_views
            .capture(name, camera)
            .map_err(|e| validation_err("named view", e))?;
        self.bump_generation();
        Ok(())
    }

    /// Set or replace the document preview picture bytes.
    pub fn set_preview_picture(&mut self, bytes: Option<Vec<u8>>) {
        self.preview_picture = bytes;
        self.preview_picture_raw = None;
        self.bump_generation();
    }

    /// Attach or replace the iPart factory definition.
    pub fn set_ipart_factory(&mut self, factory: Option<IpartFactory>) {
        self.ipart_factory = factory;
        self.bump_generation();
    }

    /// Switch the active model state member.
    pub fn set_active_model_state(&mut self, member_id: u64) -> Result<(), DomainError> {
        self.model_states
            .activate(member_id)
            .map_err(|e| validation_err("activate model state", e))?;
        self.bump_generation();
        Ok(())
    }

    /// Discover all bounded planar regions in `sketch_id` using real ADR-0041 Martensite extraction.
    pub fn discover_sketch_profiles(
        &self,
        sketch_id: DocumentSketchId,
        policy: crate::kernel::PrismResolutionPolicy,
    ) -> Result<Vec<crate::kernel::SketchRegionBoundary>, DomainError> {
        let mut snapshot = self.to_eval_snapshot();
        let limits = crate::eval_source::SketchSolveLimits::default();
        let (solved, _) = snapshot.sketches.solve_pending_with_limits(
            &snapshot.parameters,
            limits.max_iterations,
            limits.max_trial_steps,
            limits.relative_tolerance,
            limits.rank_tolerance,
            || false,
            |_| Ok(Vec::new()),
        );
        snapshot.sketches = solved;
        crate::kernel::certified_sketch_regions_with_policy(&snapshot, sketch_id, policy)
            .map_err(|e| validation_err("discover_sketch_profiles", e))
    }

    fn refresh_feature_reads(&mut self) -> Result<(), DomainError> {
        let mut snapshot = self.to_eval_snapshot();
        snapshot
            .refresh_prism_reads()
            .map_err(|e| validation_err("refresh feature reads", e))?;
        self.features = snapshot.work_geometry;
        Ok(())
    }
}
