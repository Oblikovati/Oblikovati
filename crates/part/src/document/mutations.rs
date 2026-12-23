// SPDX-License-Identifier: GPL-2.0-only
//! Validated parameter, sketch, feature-graph, model-state, and metadata mutations on `PartDocument`.

use super::{PartDocument, invariants, model_states, validation_err};
use crate::feature::FeatureId;
use oblikovati_foundation::{Document, DomainError, ParameterId};
use oblikovati_sketch::{DocumentSketchId, Sketch2D, SketchPlane};

impl PartDocument {
    /// Attach a named source Part document for Derived Part feature evaluation.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// fn register(doc: &mut PartDocument, base: &PartDocument) {
    ///     doc.register_derived_source("base.ipt", base);
    /// }
    /// ```
    pub fn register_derived_source(&mut self, path: impl Into<String>, source: &PartDocument) {
        self.derived_sources
            .insert(path.into(), source.to_eval_snapshot());
        self.bump_generation();
    }

    /// Add a user parameter and refresh any dependent sketches transitively.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// fn add_param(doc: &mut PartDocument) {
    ///     let _id = doc.add_user_parameter("Width", "25 mm");
    /// }
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// fn add_dim(doc: &mut PartDocument) {
    ///     let _param = doc.add_model_parameter("10 mm");
    /// }
    /// ```
    pub fn add_model_parameter(
        &mut self,
        expression: &str,
    ) -> Result<(u64, String, f64), DomainError> {
        let name = self.next_model_parameter_name();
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
        self.on_parameters_changed(&[ParameterId::new(id)?])?;
        Ok((id, name, value))
    }

    /// Register a model parameter using a pre-allocated `(id, name)` pair from sketch auto-dimensioning.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// fn sync(doc: &mut PartDocument) {
    ///     let _ = doc.register_allocated_model_parameter(42, "d42", "15 mm");
    /// }
    /// ```
    pub fn register_allocated_model_parameter(
        &mut self,
        id: u64,
        name: &str,
        expression: &str,
    ) -> Result<ParameterId, DomainError> {
        let pid = ParameterId::new(id)?;
        if self.parameters.get(id).is_none() {
            self.insert_allocated_model_parameter(id, name, expression)?;
        }
        self.on_parameters_changed(&[pid])?;
        Ok(pid)
    }

    fn insert_allocated_model_parameter(
        &mut self,
        id: u64,
        name: &str,
        expression: &str,
    ) -> Result<(), DomainError> {
        let final_name = if self.parameters.find(name).is_some() {
            self.next_model_parameter_name()
        } else {
            name.to_owned()
        };
        self.parameters
            .insert_expression(
                id,
                &final_name,
                oblikovati_api::types::MODEL_PARAM,
                expression,
            )
            .map_err(|e| validation_err("allocated model parameter", e))
    }

    pub(super) fn next_model_parameter_name(&self) -> String {
        let mut ordinal = 0u64;
        while self.parameters.find(&format!("d{ordinal}")).is_some() {
            ordinal += 1;
        }
        format!("d{ordinal}")
    }

    /// Update a parameter expression by name, syncing the active model state and sketches.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// fn resize(doc: &mut PartDocument) {
    ///     let _ = doc.set_parameter_expression("Width", "40 mm");
    /// }
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_parameters::ParameterSheet;
    /// use oblikovati_part::PartDocument;
    /// fn swap(doc: &mut PartDocument, sheet: ParameterSheet) {
    ///     let _ = doc.replace_parameters(sheet);
    /// }
    /// ```
    pub fn replace_parameters(
        &mut self,
        sheet: oblikovati_parameters::ParameterSheet,
    ) -> Result<(), DomainError> {
        self.parameters = sheet;
        self.on_parameters_changed(&[])?;
        Ok(())
    }

    /// Replace the document's embedded material/appearance assets after a validated wire edit.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_assets::DocumentAssets;
    /// use oblikovati_part::PartDocument;
    /// fn apply(doc: &mut PartDocument, assets: DocumentAssets) {
    ///     doc.replace_assets(assets);
    /// }
    /// ```
    pub fn replace_assets(&mut self, assets: oblikovati_assets::DocumentAssets) {
        self.extras.assets = assets;
        self.bump_generation();
    }

    /// Remove a user parameter if no feature references it.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// fn remove(doc: &mut PartDocument) {
    ///     let _ = doc.remove_parameter("Width");
    /// }
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// use oblikovati_sketch::{Sketch2D, SketchPlane};
    /// fn create(doc: &mut PartDocument) {
    ///     let _id = doc.add_sketch("Sketch1", SketchPlane::xy(), Sketch2D::default());
    /// }
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_foundation::WorkPlaneFaceReference;
    /// use oblikovati_part::PartDocument;
    /// use oblikovati_sketch::Sketch2D;
    /// fn create(doc: &mut PartDocument, face: WorkPlaneFaceReference) {
    ///     let _id = doc.add_sketch_on_face("FaceSketch", face, Sketch2D::default());
    /// }
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_foundation::WorkPlaneFaceReference;
    /// use oblikovati_part::PartDocument;
    /// use oblikovati_sketch::Sketch2D;
    /// fn create(doc: &mut PartDocument, face: WorkPlaneFaceReference) {
    ///     let _id = doc.add_wrapped_cylinder_sketch("Wrapped1", face, 0.25, Sketch2D::default());
    /// }
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_foundation::DatumFeatureId as FeatureId;
    /// use oblikovati_part::PartDocument;
    /// use oblikovati_sketch::DocumentSketchId;
    /// fn attach(doc: &mut PartDocument, sketch: DocumentSketchId, plane: FeatureId) {
    ///     let _ = doc.attach_sketch_to_work_plane(sketch, plane);
    /// }
    /// ```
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
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// use oblikovati_sketch::{DocumentSketchId, Sketch2D};
    /// fn update(doc: &mut PartDocument, sketch_id: DocumentSketchId, geom: Sketch2D) {
    ///     let _ = doc.replace_sketch_geometry(sketch_id, geom);
    /// }
    /// ```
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
}

pub(crate) type CutEdgeProjectionRecord = (
    FeatureId,
    u32,
    oblikovati_sketch::SketchEntityId,
    Vec<oblikovati_sketch::SketchEntityId>,
);

impl PartDocument {
    /// Synchronize derived associative cut-edge entities in place during evaluation.
    pub(crate) fn sync_sketch_cut_edges_in_place(
        &mut self,
        sketch_id: DocumentSketchId,
        geometry: Sketch2D,
        cut_edges: Vec<CutEdgeProjectionRecord>,
    ) -> Result<(), DomainError> {
        self.sketches
            .replace_geometry(sketch_id, geometry)
            .and_then(|()| {
                self.sketches
                    .replace_cut_edge_projections(sketch_id, cut_edges)
            })
            .map_err(|e| validation_err("sync cut-edge projections", e))?;
        self.solve_dirty_sketches()?;
        self.bump_generation_derived();
        Ok(())
    }

    /// Delete a sketch only when no feature references it.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// use oblikovati_sketch::DocumentSketchId;
    /// fn remove(doc: &mut PartDocument, sketch_id: DocumentSketchId) {
    ///     let _ = doc.delete_sketch(sketch_id);
    /// }
    /// ```
    pub fn delete_sketch(&mut self, sketch_id: DocumentSketchId) -> Result<(), DomainError> {
        invariants::require_sketch_unreferenced(sketch_id.0, &self.features)?;
        self.sketches
            .remove(sketch_id)
            .map_err(|e| validation_err("delete sketch", e))?;
        self.bump_generation();
        Ok(())
    }

    /// Execute an atomic 2D sketch collection operation while maintaining part invariants.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// fn run(doc: &mut PartDocument) {
    ///     let _ = doc.edit_sketches(|sketches, _alloc, _guid| Ok(sketches.sketches().len()));
    /// }
    /// ```
    pub fn edit_sketches<R>(
        &mut self,
        f: impl FnOnce(
            &mut oblikovati_sketch::DocumentSketches,
            &mut oblikovati_foundation::RecipeIdAllocator,
            oblikovati_foundation::DocumentGuid,
        ) -> Result<R, DomainError>,
    ) -> Result<R, DomainError> {
        self.edit_sketches_and_parameters(|sk, _params, alloc, guid| f(sk, alloc, guid))
    }

    /// Execute an atomic 2D sketch + parameter mutation before solving dirty sketches.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// fn run(doc: &mut PartDocument) {
    ///     let _ = doc.edit_sketches_and_parameters(|s, _p, _a, _g| Ok(s.sketches().len()));
    /// }
    /// ```
    pub fn edit_sketches_and_parameters<R>(
        &mut self,
        f: impl FnOnce(
            &mut oblikovati_sketch::DocumentSketches,
            &mut oblikovati_parameters::ParameterSheet,
            &mut oblikovati_foundation::RecipeIdAllocator,
            oblikovati_foundation::DocumentGuid,
        ) -> Result<R, DomainError>,
    ) -> Result<R, DomainError> {
        let guid = self.guid();
        let dimensions = self.dimension_parameters();
        let out = f(
            &mut self.sketches,
            &mut self.parameters,
            self.base.reservations_mut(),
            guid,
        )?;
        self.solve_dirty_sketches()?;
        self.refresh_feature_reads()?;
        self.remove_parameters_of_deleted_dimensions(&dimensions)?;
        self.bump_generation();
        Ok(out)
    }

    /// Run a validated mutation over the part's 3D spatial sketches with parameter and ID access.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// fn mutate(doc: &mut PartDocument) {
    ///     let _ = doc.edit_spatial_sketches(|sketches, _params, _ids| Ok(sketches.spatial_sketches().len()));
    /// }
    /// ```
    pub fn edit_spatial_sketches<R>(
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
}
