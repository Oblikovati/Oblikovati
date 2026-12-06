// SPDX-License-Identifier: GPL-2.0-only
//! Encapsulated `PartDocument` Aggregate Root composing `DocumentBase` with zero `pub` fields.

mod invariants;

use crate::{
    design_view::PartDesignViews,
    graph::{PartFeatureGraph, PartFeatureNode, PartFeatureRecipe},
    ipart_factory::IpartFactory,
    model_state::ModelStateMembers,
    origin_visibility::{OriginItem, OriginVisibility},
};
use oblikovati_assets::DocumentAssets;
use oblikovati_foundation::{
    Document, DocumentBase, DocumentId, DocumentKind, DomainError, FeatureId, ParameterId,
    SketchId, UnitsOfMeasure,
};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::{DocumentSketchId, DocumentSketches, Sketch2D, SketchPlane};
use std::collections::{BTreeMap, BTreeSet};

/// Part Bounded Context Aggregate Root.
///
/// All fields are strictly private; every mutation enforces cross-field invariants across
/// `ParameterSheet`, `ModelStateMembers`, `DocumentSketches`, and `PartFeatureGraph` atomically.
#[derive(Clone, Debug)]
pub struct PartDocument {
    base: DocumentBase,
    parameters: ParameterSheet,
    sketches: DocumentSketches,
    features: PartFeatureGraph,
    assets: DocumentAssets,
    model_states: ModelStateMembers,
    design_views: PartDesignViews,
    origin_visibility: OriginVisibility,
    ipart_factory: Option<IpartFactory>,
    body_names: BTreeMap<String, String>,
    generation: u64,
    dirty_sketches: BTreeSet<SketchId>,
    earliest_dirty_feature: Option<usize>,
}

impl PartDocument {
    /// Construct a fresh Part document with Primary model state and default design views.
    pub fn new(id: DocumentId, display_name: impl Into<String>) -> Self {
        Self::with_units(id, display_name, UnitsOfMeasure::default())
    }

    /// Construct a fresh Part document with explicit working display units.
    pub fn with_units(
        id: DocumentId,
        display_name: impl Into<String>,
        units: UnitsOfMeasure,
    ) -> Self {
        Self {
            base: DocumentBase::new(id, display_name),
            parameters: ParameterSheet::new(units),
            sketches: DocumentSketches::default(),
            features: PartFeatureGraph::default(),
            assets: DocumentAssets::default(),
            model_states: ModelStateMembers::default(),
            design_views: PartDesignViews::default(),
            origin_visibility: OriginVisibility::default(),
            ipart_factory: None,
            body_names: BTreeMap::new(),
            generation: 1,
            dirty_sketches: BTreeSet::new(),
            earliest_dirty_feature: None,
        }
    }

    /// Internal constructor used by the private `.opd` codec after validating all restored sections.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn restore(
        base: DocumentBase,
        parameters: ParameterSheet,
        sketches: DocumentSketches,
        features: PartFeatureGraph,
        assets: DocumentAssets,
        model_states: ModelStateMembers,
        design_views: PartDesignViews,
        origin_visibility: OriginVisibility,
        body_names: BTreeMap<String, String>,
    ) -> Self {
        let earliest_dirty_feature = (!features.is_empty()).then_some(0);
        Self {
            base,
            parameters,
            sketches,
            features,
            assets,
            model_states,
            design_views,
            origin_visibility,
            ipart_factory: None,
            body_names,
            generation: 1,
            dirty_sketches: BTreeSet::new(),
            earliest_dirty_feature,
        }
    }

    pub fn parameters(&self) -> &ParameterSheet {
        &self.parameters
    }

    pub fn sketches(&self) -> &DocumentSketches {
        &self.sketches
    }

    pub fn features(&self) -> &PartFeatureGraph {
        &self.features
    }

    pub fn assets(&self) -> &DocumentAssets {
        &self.assets
    }

    pub fn model_states(&self) -> &ModelStateMembers {
        &self.model_states
    }

    pub fn design_views(&self) -> &PartDesignViews {
        &self.design_views
    }

    pub fn origin_visibility(&self) -> &OriginVisibility {
        &self.origin_visibility
    }

    pub fn ipart_factory(&self) -> Option<&IpartFactory> {
        self.ipart_factory.as_ref()
    }

    pub fn body_names(&self) -> &BTreeMap<String, String> {
        &self.body_names
    }

    pub const fn generation(&self) -> u64 {
        self.generation
    }

    pub fn dirty_sketches(&self) -> &BTreeSet<SketchId> {
        &self.dirty_sketches
    }

    pub const fn earliest_dirty_feature(&self) -> Option<usize> {
        self.earliest_dirty_feature
    }

    /// Insert a named user parameter and propagate parameter-change invariants atomically.
    pub fn add_user_parameter(
        &mut self,
        name: &str,
        expression: &str,
    ) -> Result<ParameterId, DomainError> {
        let raw = self.allocate_id()?;
        self.parameters
            .insert_expression(raw, name, oblikovati_api::types::USER_PARAM, expression)
            .map_err(|e| validation("ParameterSheet", &e.to_string()))?;
        let pid = ParameterId::new(raw)?;
        self.on_parameters_changed(&[pid])?;
        Ok(pid)
    }

    /// Edit a parameter expression and propagate model-state, sketch, and feature invalidation.
    pub fn set_parameter_expression(
        &mut self,
        id: ParameterId,
        expression: &str,
    ) -> Result<(), DomainError> {
        self.parameters
            .set_expression(id.raw(), expression)
            .map_err(|e| validation("ParameterSheet", &e.to_string()))?;
        self.on_parameters_changed(&[id])
    }

    /// Add a planar sketch on an explicit plane and mark it for evaluation.
    pub fn add_sketch(
        &mut self,
        name: &str,
        plane: SketchPlane,
        geometry: Sketch2D,
    ) -> Result<SketchId, DomainError> {
        let raw = self.allocate_id()?;
        self.sketches
            .add(DocumentSketchId(raw), name, plane, geometry)
            .map_err(|e| validation("DocumentSketches", &e.to_string()))?;
        let sid = SketchId::new(raw)?;
        self.dirty_sketches.insert(sid);
        self.bump_generation();
        Ok(sid)
    }

    /// Replace a sketch's geometry and invalidate the earliest dependent feature atomically.
    pub fn replace_sketch_geometry(
        &mut self,
        id: SketchId,
        geometry: Sketch2D,
    ) -> Result<(), DomainError> {
        let dsid = DocumentSketchId(id.raw());
        self.sketches
            .replace_geometry(dsid, geometry)
            .map_err(|e| validation("DocumentSketches", &e.to_string()))?;
        self.dirty_sketches.insert(id);
        if let Some(idx) = invariants::earliest_for_sketch(&self.features, dsid) {
            self.mark_dirty_from(idx);
        }
        self.bump_generation();
        Ok(())
    }

    /// Delete an unreferenced sketch; fails closed when any Part feature reads it.
    pub fn delete_sketch(&mut self, id: SketchId) -> Result<(), DomainError> {
        if self.features.references_sketch(id) {
            return Err(validation(
                "delete_sketch",
                &format!("sketch {id} is still referenced by a Part feature"),
            ));
        }
        self.sketches
            .remove(DocumentSketchId(id.raw()))
            .map_err(|e| validation("DocumentSketches", &e.to_string()))?;
        self.dirty_sketches.remove(&id);
        self.bump_generation();
        Ok(())
    }

    /// Append a new feature to `PartFeatureGraph`, registering it with `ModelStateMembers`.
    pub fn add_feature(
        &mut self,
        name: impl Into<String>,
        recipe: PartFeatureRecipe,
    ) -> Result<FeatureId, DomainError> {
        let raw = self.allocate_id()?;
        let id = FeatureId::new(raw)?;
        let idx = self
            .features
            .add_feature(PartFeatureNode::new(id, name, recipe))?;
        self.model_states.register_feature(raw);
        self.mark_dirty_from(idx);
        self.bump_generation();
        Ok(id)
    }

    /// Edit an existing feature's recipe in place and mark dirty strictly from that feature index.
    pub fn edit_feature(
        &mut self,
        id: FeatureId,
        recipe: PartFeatureRecipe,
    ) -> Result<usize, DomainError> {
        let idx = self.features.edit_feature(id, recipe)?;
        self.mark_dirty_from(idx);
        self.bump_generation();
        Ok(idx)
    }

    /// Delete an unused Part feature or datum (`delete_feature`), syncing `ModelStateMembers`.
    pub fn delete_feature(&mut self, id: FeatureId) -> Result<PartFeatureNode, DomainError> {
        let (idx, removed) = self.features.delete_feature(id)?;
        self.model_states.forget_feature(id.raw());
        self.mark_dirty_from(idx);
        self.bump_generation();
        Ok(removed)
    }

    /// Suppress or unsuppress a feature, keeping `PartFeatureGraph` and `ModelStateMembers` synced.
    pub fn set_feature_suppressed(
        &mut self,
        id: FeatureId,
        suppressed: bool,
    ) -> Result<usize, DomainError> {
        let authored = self
            .features
            .get(id)
            .ok_or_else(|| validation(&format!("{id}"), "existing feature"))?
            .suppressed();
        let idx = self.features.set_suppressed(id, suppressed)?;
        self.model_states
            .set_suppressed(id.raw(), authored, suppressed);
        self.mark_dirty_from(idx);
        self.bump_generation();
        Ok(idx)
    }

    /// Move End-of-Part cutoff and mark dirty from the earliest changed boundary.
    pub fn set_end_of_part(&mut self, cutoff: Option<usize>) -> Result<(), DomainError> {
        let dirty_idx = self.features.set_end_of_part(cutoff)?;
        self.mark_dirty_from(dirty_idx);
        self.bump_generation();
        Ok(())
    }

    /// Reorder a feature if DAG ordering remains acyclic.
    pub fn reorder_feature(
        &mut self,
        id: FeatureId,
        target_index: usize,
    ) -> Result<(), DomainError> {
        let dirty_idx = self.features.reorder_feature(id, target_index)?;
        self.mark_dirty_from(dirty_idx);
        self.bump_generation();
        Ok(())
    }

    /// Insert a named Model State member.
    pub fn add_model_state(&mut self, name: &str) -> Result<u64, DomainError> {
        let raw = self.allocate_id()?;
        self.model_states
            .insert(raw, name)
            .map_err(|e| validation("ModelStateMembers", &e))?;
        self.bump_generation();
        Ok(raw)
    }

    /// Activate a Model State member and apply its parameter & suppression overrides atomically.
    pub fn activate_model_state(&mut self, member_id: u64) -> Result<(), DomainError> {
        self.model_states
            .activate(member_id)
            .map_err(|e| validation("ModelStateMembers", &e))?;
        let (dirty_sketches, earliest) = invariants::apply_active_model_state(
            &self.model_states,
            &mut self.parameters,
            &mut self.features,
            &self.sketches,
        )?;
        self.dirty_sketches.extend(dirty_sketches);
        if let Some(idx) = earliest {
            self.mark_dirty_from(idx);
        }
        self.bump_generation();
        Ok(())
    }

    /// Set a human-readable body name keyed by semantic body reference string.
    pub fn set_body_name(&mut self, key: impl Into<String>, name: impl Into<String>) {
        self.body_names.insert(key.into(), name.into());
        self.bump_generation();
    }

    /// Toggle visibility of one canonical origin datum item.
    pub fn set_origin_visibility(&mut self, item: OriginItem, visible: bool) -> bool {
        let changed = self.origin_visibility.set(item, visible);
        if changed {
            self.bump_generation();
        }
        changed
    }

    /// Controlled mutable access to Part design views, marking document state dirty.
    pub fn update_design_views(
        &mut self,
        mutate: impl FnOnce(&mut PartDesignViews) -> Result<(), DomainError>,
    ) -> Result<(), DomainError> {
        mutate(&mut self.design_views)?;
        self.bump_generation();
        Ok(())
    }

    /// Controlled mutable access to document materials/appearances, marking document state dirty.
    pub fn update_assets(
        &mut self,
        mutate: impl FnOnce(&mut DocumentAssets) -> Result<(), DomainError>,
    ) -> Result<(), DomainError> {
        mutate(&mut self.assets)?;
        self.bump_generation();
        Ok(())
    }

    /// Clear incremental dirty flags after a full evaluation adopts this generation.
    pub fn clear_dirty_tracking(&mut self) {
        self.dirty_sketches.clear();
        self.earliest_dirty_feature = None;
    }

    fn allocate_id(&mut self) -> Result<u64, DomainError> {
        self.base
            .reservations_mut()
            .allocate()
            .map_err(|e| validation("RecipeIdAllocator", &e.to_string()))
    }

    fn mark_dirty_from(&mut self, idx: usize) {
        self.earliest_dirty_feature = Some(
            self.earliest_dirty_feature
                .map_or(idx, |existing| existing.min(idx)),
        );
    }

    fn bump_generation(&mut self) {
        self.generation = self.generation.saturating_add(1);
        self.base.mark_dirty();
    }
}

impl Document for PartDocument {
    fn kind(&self) -> DocumentKind {
        DocumentKind::Part
    }

    fn base(&self) -> &DocumentBase {
        &self.base
    }

    fn base_mut(&mut self) -> &mut DocumentBase {
        &mut self.base
    }

    fn on_parameters_changed(&mut self, changed: &[ParameterId]) -> Result<(), DomainError> {
        if changed.is_empty() {
            return Ok(());
        }
        invariants::sync_model_state_parameters(&mut self.model_states, &self.parameters, changed)?;
        let sketches = invariants::affected_sketches(&self.sketches, changed);
        let earliest = self.features.earliest_dependent_index(changed, &sketches);
        self.dirty_sketches.extend(sketches);
        if let Some(idx) = earliest {
            self.mark_dirty_from(idx);
        }
        self.bump_generation();
        Ok(())
    }
}

fn validation(subject: &str, expected: &str) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected: expected.into(),
    }
}
