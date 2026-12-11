// SPDX-License-Identifier: GPL-2.0-only
//! Validated parameter, sketch, feature-graph, model-state, and metadata mutations on `PartDocument`.

use super::{PartDocument, invariants, model_states, validation_err};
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

    /// Add an auto-named model parameter (`d0`, `d1`, ...) backed by `expression` and return
    /// `(id, name, value_in_working_units)`.
    pub fn add_model_parameter(
        &mut self,
        expression: &str,
    ) -> Result<(u64, String, f64), DomainError> {
        let mut ordinal = 0u64;
        while self.parameters.find(&format!("d{ordinal}")).is_some() {
            ordinal += 1;
        }
        let name = format!("d{ordinal}");
        let id = self.allocate_id()?;
        self.parameters
            .insert_expression(id, &name, oblikovati_api::types::MODEL_PARAM, expression)
            .map_err(|e| validation_err("model parameter", e))?;
        let value = self
            .parameters
            .get(id)
            .and_then(|p| p.current_value())
            .map(|q| q.value)
            .ok_or_else(|| validation_err(&name, "evaluated numeric dimension value"))?;
        let pid = ParameterId::new(id)?;
        self.on_parameters_changed(&[pid])?;
        Ok((id, name, value))
    }

    /// Update a parameter expression by name, syncing the active model state and sketches.
    pub fn set_parameter_expression(
        &mut self,
        name: &str,
        expression: &str,
    ) -> Result<ParameterId, DomainError> {
        let id = self.find_parameter_id(name)?;
        let prev = self
            .parameters
            .get(id)
            .map(|p| p.source.clone())
            .unwrap_or_default();
        self.parameters
            .set_expression(id, expression)
            .map_err(|e| validation_err("parameter expression", e))?;
        model_states::record_parameter_edit(&mut self.extras.model_states, id, &prev, expression)?;
        let pid = ParameterId::new(id)?;
        self.on_parameters_changed(&[pid])?;
        Ok(pid)
    }

    fn find_parameter_id(&self, name: &str) -> Result<u64, DomainError> {
        self.parameters
            .find(name)
            .ok_or_else(|| validation_err(format!("parameter {name:?}"), "existing parameter"))
    }

    /// Replace the document's parameter sheet after a validated wire mutation.
    pub fn replace_parameters(
        &mut self,
        sheet: oblikovati_parameters::ParameterSheet,
    ) -> Result<(), DomainError> {
        self.parameters = sheet;
        self.on_parameters_changed(&[])?;
        Ok(())
    }

    /// Replace the document's embedded material/appearance assets after a validated wire edit.
    pub fn replace_assets(&mut self, assets: oblikovati_assets::DocumentAssets) {
        self.extras.assets = assets;
        self.bump_generation();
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
        model_states::sync_changed_parameters(
            &mut self.extras.model_states,
            &self.parameters,
            &[],
        )?;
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
        let sketch_id = DocumentSketchId(self.allocate_id()?);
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
        let sketch_id = DocumentSketchId(self.allocate_id()?);
        self.sketches
            .add_on_face(sketch_id, name, face, geometry)
            .map_err(|e| validation_err("add sketch on face", e))?;
        self.solve_dirty_sketches()?;
        self.bump_generation();
        Ok(sketch_id)
    }

    /// Create a developed-coordinate wrapped sketch on a named cylindrical face (#4187, #4189).
    /// Example: `doc.add_wrapped_cylinder_sketch("Wrapped1", face_ref, 0.25, Sketch2D::default())?`.
    pub fn add_wrapped_cylinder_sketch(
        &mut self,
        name: &str,
        face: oblikovati_foundation::WorkPlaneFaceReference,
        seam_angle: f64,
        geometry: Sketch2D,
    ) -> Result<DocumentSketchId, DomainError> {
        let placement = oblikovati_sketch::WrappedCylinderPlacement::new(face, seam_angle)
            .map_err(|e| validation_err("wrapped cylinder placement", e))?;
        let sketch_id = DocumentSketchId(self.allocate_id()?);
        self.sketches
            .add_on_wrapped_cylinder(sketch_id, name, placement, geometry)
            .map_err(|e| validation_err("add wrapped cylinder sketch", e))?;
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
        self.solve_dirty_sketches()?;
        self.bump_generation();
        Ok(())
    }

    /// Replace a sketch's 2D geometry and solve it against current parameters and datums.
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

    /// Append associative `CutEdge` projection records for one sketch.
    pub(crate) fn append_sketch_cut_edge_projections(
        &mut self,
        sketch_id: DocumentSketchId,
        added: Vec<(
            FeatureId,
            u32,
            oblikovati_sketch::SketchEntityId,
            Vec<oblikovati_sketch::SketchEntityId>,
        )>,
    ) -> Result<(), DomainError> {
        self.sketches
            .append_cut_edge_projections(sketch_id, added)
            .map_err(|e| validation_err("append sketch cut edges", e))?;
        self.solve_dirty_sketches()?;
        self.bump_generation();
        Ok(())
    }

    /// Synchronize derived associative cut-edge entities in place during evaluation
    /// without marking the document dirty.
    pub(crate) fn sync_sketch_cut_edges_in_place(
        &mut self,
        sketch_id: DocumentSketchId,
        geometry: Sketch2D,
        cut_edges: Vec<(
            FeatureId,
            u32,
            oblikovati_sketch::SketchEntityId,
            Vec<oblikovati_sketch::SketchEntityId>,
        )>,
    ) -> Result<(), DomainError> {
        self.sketches
            .replace_geometry(sketch_id, geometry)
            .map_err(|e| validation_err("sync cut-edge geometry", e))?;
        self.sketches
            .replace_cut_edge_projections(sketch_id, cut_edges)
            .map_err(|e| validation_err("sync cut-edge projections", e))?;
        self.solve_dirty_sketches()?;
        self.bump_generation_derived();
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

    /// Run a transactional mutation directly over [`DocumentSketches`] with parameter and ID access.
    pub fn edit_sketches<R>(
        &mut self,
        f: impl FnOnce(
            &mut oblikovati_sketch::DocumentSketches,
            &oblikovati_parameters::ParameterSheet,
            &mut oblikovati_foundation::RecipeIdAllocator,
        ) -> Result<R, DomainError>,
    ) -> Result<R, DomainError> {
        let out = f(
            &mut self.sketches,
            &self.parameters,
            self.base.reservations_mut(),
        )?;
        self.bump_generation();
        Ok(out)
    }

    /// Re-solve all dirty 2D sketches against current parameters and datums.
    pub fn solve_sketches(&mut self) -> Result<(), DomainError> {
        self.solve_dirty_sketches()?;
        self.bump_generation();
        Ok(())
    }

    /// Append a validated feature to the real `PartFeatureGraph` and register with model states.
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
        self.extras.model_states.register_feature(id.0);
        self.refresh_feature_reads()?;
        self.bump_generation();
        Ok(id)
    }

    /// Replace an existing feature's definition after validating its read dependencies.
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
    pub fn set_suppressed(&mut self, id: FeatureId, suppressed: bool) -> Result<(), DomainError> {
        let authored = self
            .features
            .get(id)
            .map_err(|e| validation_err("set suppressed", e))?
            .suppressed();
        self.extras
            .model_states
            .set_suppressed(id.0, authored, suppressed);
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

    /// Add a new model-state member inheriting active overrides and return its stable ID.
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
    pub fn set_origin_visible(&mut self, item: OriginItem, visible: bool) {
        self.extras.origin_visibility.set(item, visible);
        self.bump_generation();
    }

    /// Assign or update a display name for a body reference key.
    pub fn set_body_name(&mut self, key: impl Into<String>, name: impl Into<String>) {
        self.extras.body_names.insert(key.into(), name.into());
        self.bump_generation();
    }

    /// Store or update a named camera view.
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
    pub fn set_preview_picture(&mut self, bytes: Option<Vec<u8>>) {
        self.extras.preview_picture = bytes;
        self.extras.preview_picture_raw = None;
        self.bump_generation();
    }

    /// Attach or replace the iPart factory definition.
    pub fn set_ipart_factory(&mut self, factory: Option<IpartFactory>) {
        self.extras.ipart_factory = factory;
        self.bump_generation();
    }

    /// Discover all bounded planar regions in `sketch_id` using real ADR-0041 Martensite extraction.
    pub fn discover_sketch_profiles(
        &self,
        sketch_id: DocumentSketchId,
        policy: crate::kernel::PrismResolutionPolicy,
    ) -> Result<Vec<crate::kernel::SketchRegionBoundary>, DomainError> {
        let mut snapshot = self.to_eval_snapshot();
        let datums = snapshot
            .effective_work_geometry()
            .evaluate_work_geometry(&snapshot.parameters)
            .map_err(|e| validation_err("evaluate datums", e))?;
        let outcome = snapshot.solve_pending_document_sketches_with_datums(
            crate::eval_source::SketchSolveLimits::default(),
            || false,
            &datums,
        );
        snapshot.sketches = outcome.candidate;
        crate::kernel::certified_sketch_regions_with_policy(&snapshot, sketch_id, policy)
            .map_err(|e| validation_err("discover_sketch_profiles", e))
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

    fn refresh_feature_reads(&mut self) -> Result<(), DomainError> {
        let mut snapshot = self.to_eval_snapshot();
        snapshot
            .refresh_prism_reads()
            .map_err(|e| validation_err("refresh feature reads", e))?;
        self.features = snapshot.work_geometry;
        Ok(())
    }
}
