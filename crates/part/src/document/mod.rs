// SPDX-License-Identifier: GPL-2.0-only
//! Encapsulated `PartDocument` aggregate root composing `DocumentBase` with zero `pub` fields.

mod invariants;
mod model_states;
mod mutations;
mod sample;
pub(crate) mod sketch3d_state;
mod surfacing_state;

use crate::{
    design_view::PartDesignViews,
    eval_source::{PartEvalSnapshot, SketchSolveLimits},
    feature::{FeatureSequence, part::PartFeatureDefinition},
    ipart_factory::IpartFactory,
    model_state::ModelStateMembers,
    origin_visibility::OriginVisibility,
    shape_generator::ShapeGeneratorStudy,
};
use oblikovati_assets::DocumentAssets;
use oblikovati_foundation::{
    Document, DocumentBase, DocumentGuid, DocumentId, DocumentKind, DomainError, NamedViews,
    ParameterId, UnitsOfMeasure,
};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::DocumentSketches;
use oblikovati_storage::RawDocumentPackage;
use serde_yaml_ng::Value;
use std::collections::BTreeMap;

/// Authoritative ordered Part feature graph (real migrated `FeatureSequence`).
pub type PartFeatureGraph = FeatureSequence<PartFeatureDefinition>;

/// Secondary Part sections owned privately by [`PartDocument`] and restored by `PartCodec`.
#[derive(Clone, Debug)]
pub(crate) struct PartExtras {
    pub(crate) assets: DocumentAssets,
    pub(crate) model_states: ModelStateMembers,
    pub(crate) design_views: PartDesignViews,
    pub(crate) origin_visibility: OriginVisibility,
    pub(crate) datum_visibility: BTreeMap<u64, bool>,
    pub(crate) sketch_settings: oblikovati_api::types::SketchSettings,
    pub(crate) freeform_cages: BTreeMap<u64, crate::features::wire_freeform::FreeformCageState>,
    pub(crate) ipart_factory: Option<IpartFactory>,
    pub(crate) shape_generator: Option<ShapeGeneratorStudy>,
    pub(crate) named_views: NamedViews,
    pub(crate) body_names: BTreeMap<String, String>,
    pub(crate) surface_visibility: BTreeMap<String, bool>,
    pub(crate) symmetry_state: Option<oblikovati_api::wire::SymmetryState>,
    pub(crate) diagnostic_shading: Option<oblikovati_api::wire::DiagnosticShadingArgs>,
    pub(crate) collections: Vec<oblikovati_api::wire::BodyCollectionInfo>,
    pub(crate) next_collection_id: u64,
    pub(crate) sketch3d: sketch3d_state::WireSketch3dState,
    pub(crate) preview_picture: Option<Vec<u8>>,
    pub(crate) preview_picture_raw: Option<Value>,
    pub(crate) attributes_raw: Option<Value>,
    pub(crate) preserved_package: Option<RawDocumentPackage>,
}

impl Default for PartExtras {
    fn default() -> Self {
        Self {
            assets: DocumentAssets::default(),
            model_states: ModelStateMembers::default(),
            design_views: PartDesignViews::default(),
            origin_visibility: OriginVisibility::default(),
            datum_visibility: BTreeMap::new(),
            // Use canonical sketch defaults instead of zero-valued DTO fields (#3772).
            sketch_settings: oblikovati_sketch::SketchSettingsService::default_settings(),
            freeform_cages: BTreeMap::new(),
            ipart_factory: None,
            shape_generator: None,
            named_views: NamedViews::default(),
            body_names: BTreeMap::new(),
            surface_visibility: BTreeMap::new(),
            symmetry_state: None,
            diagnostic_shading: None,
            collections: Vec::new(),
            next_collection_id: 0,
            sketch3d: sketch3d_state::WireSketch3dState::default(),
            preview_picture: None,
            preview_picture_raw: None,
            attributes_raw: None,
            preserved_package: None,
        }
    }
}

/// Bundle of decoded fields used by the private `.opd` codec to restore a [`PartDocument`].
pub(crate) struct RestoredPartFields {
    pub(crate) base: DocumentBase,
    pub(crate) parameters: ParameterSheet,
    pub(crate) sketches: DocumentSketches,
    pub(crate) features: PartFeatureGraph,
    pub(crate) extras: PartExtras,
}

/// Part Bounded Context Aggregate Root.
///
/// All fields are private; every mutation enforces cross-field invariants across
/// `ParameterSheet`, `ModelStateMembers`, `DocumentSketches`, and `PartFeatureGraph`.
#[derive(Clone, Debug)]
pub struct PartDocument {
    base: DocumentBase,
    pub(super) parameters: ParameterSheet,
    pub(super) sketches: DocumentSketches,
    pub(super) features: PartFeatureGraph,
    pub(super) extras: PartExtras,
    pub(super) derived_sources: BTreeMap<String, PartEvalSnapshot>,
    generation: u64,
}

impl PartDocument {
    /// Construct a fresh Part document with Primary model state and default design views.
    pub fn new(id: DocumentId, display_name: impl Into<String>) -> Self {
        Self::with_units(id, display_name, UnitsOfMeasure::default())
    }

    /// Construct a fresh Part document with explicit display units.
    pub fn with_units(id: DocumentId, name: impl Into<String>, units: UnitsOfMeasure) -> Self {
        let mut base = DocumentBase::new(id, name);
        base.set_guid(default_guid_for_id(id));
        Self::restore(RestoredPartFields {
            base,
            parameters: ParameterSheet::new(units),
            sketches: DocumentSketches::default(),
            features: PartFeatureGraph::default(),
            extras: PartExtras::default(),
        })
    }

    pub(crate) fn restore(mut fields: RestoredPartFields) -> Self {
        if fields.base.guid().is_none() {
            let id = fields.base.id();
            fields.base.set_guid(default_guid_for_id(id));
        }
        Self {
            base: fields.base,
            parameters: fields.parameters,
            sketches: fields.sketches,
            features: fields.features,
            extras: fields.extras,
            derived_sources: BTreeMap::new(),
            generation: 1,
        }
    }

    pub fn guid(&self) -> DocumentGuid {
        self.base
            .guid()
            .unwrap_or_else(|| default_guid_for_id(self.base.id()))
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
        &self.extras.assets
    }

    pub fn model_states(&self) -> &ModelStateMembers {
        &self.extras.model_states
    }

    pub fn design_views(&self) -> &PartDesignViews {
        &self.extras.design_views
    }

    pub fn origin_visibility(&self) -> &OriginVisibility {
        &self.extras.origin_visibility
    }

    /// Analyze a document sketch's structural degrees of freedom with projected origin/datum anchors grounded.
    pub fn analyze_sketch_constraints(
        &self,
        id: oblikovati_sketch::DocumentSketchId,
        rank_tolerance: f64,
    ) -> Result<oblikovati_api::wire::ConstraintStatusResult, oblikovati_sketch::SketchError> {
        let snap = self.to_eval_snapshot();
        let anchors = snap.resolve_sketch_projected_points(id)?;
        let placed = self.sketches.get(id)?;
        let structure = placed.geometry().analyze_with_grounded_points(
            &self.parameters,
            &anchors,
            rank_tolerance,
        )?;
        let dof = structure.degrees_of_freedom as i64;
        Ok(oblikovati_api::wire::ConstraintStatusResult {
            status: if dof == 0 {
                "fullyConstrained"
            } else {
                "underConstrained"
            }
            .into(),
            dof,
            variables: structure.variables as i64,
            equations: structure.equations as i64,
            redundant: structure.redundant_equations as i64,
        })
    }

    pub fn ipart_factory(&self) -> Option<&IpartFactory> {
        self.extras.ipart_factory.as_ref()
    }

    pub fn shape_generator_study(&self) -> Option<&ShapeGeneratorStudy> {
        self.extras.shape_generator.as_ref()
    }

    pub fn named_views(&self) -> &NamedViews {
        &self.extras.named_views
    }

    pub fn body_names(&self) -> &BTreeMap<String, String> {
        &self.extras.body_names
    }

    pub fn preview_picture(&self) -> Option<&[u8]> {
        self.extras.preview_picture.as_deref()
    }

    pub const fn generation(&self) -> u64 {
        self.generation
    }

    pub(crate) fn preview_picture_raw(&self) -> Option<&Value> {
        self.extras.preview_picture_raw.as_ref()
    }

    pub(crate) fn attributes_raw(&self) -> Option<&Value> {
        self.extras.attributes_raw.as_ref()
    }

    pub(crate) fn preserved_package(&self) -> Option<&RawDocumentPackage> {
        self.extras.preserved_package.as_ref()
    }

    pub(crate) fn derived_sources(&self) -> &BTreeMap<String, PartEvalSnapshot> {
        &self.derived_sources
    }

    /// Transitively re-solve all pending sketches with evaluated datum point projections.
    pub(crate) fn solve_dirty_sketches(&mut self) -> Result<(), DomainError> {
        let datums = self
            .features
            .evaluate_work_geometry(&self.parameters)
            .map_err(|e| validation_err("evaluate datums", e))?;
        let limits = SketchSolveLimits::default();
        let (candidate, _) = self.sketches.solve_pending_with_limits(
            &self.parameters,
            limits.max_iterations,
            limits.max_trial_steps,
            limits.relative_tolerance,
            limits.rank_tolerance,
            || false,
            |placed| crate::sketch_projection::project_placed_points_with_datums(placed, &datums),
        );
        self.sketches = candidate;
        Ok(())
    }

    pub(crate) fn adopt_solved_sketches(&mut self, solved: DocumentSketches) {
        if !self.sketches.same_evaluated_state(&solved) {
            self.sketches = solved;
        }
    }

    pub(crate) fn to_eval_snapshot(&self) -> PartEvalSnapshot {
        PartEvalSnapshot {
            parameters: self.parameters.clone(),
            sketches: self.sketches.clone(),
            work_geometry: self.features.clone(),
            model_states: Some(self.extras.model_states.clone()),
            ipart_factory: self.extras.ipart_factory.clone(),
        }
    }

    pub(crate) fn model_states_mut(&mut self) -> &mut ModelStateMembers {
        &mut self.extras.model_states
    }

    pub(crate) fn design_views_mut(&mut self) -> &mut PartDesignViews {
        &mut self.extras.design_views
    }

    pub(crate) fn project_active_model_state(&mut self) -> Result<(), DomainError> {
        model_states::project_active_parameters(&self.extras.model_states, &mut self.parameters)?;
        self.solve_dirty_sketches()?;
        self.bump_generation();
        Ok(())
    }

    pub(crate) fn rename_feature(
        &mut self,
        id: crate::feature::FeatureId,
        name: &str,
    ) -> Result<(), DomainError> {
        self.features
            .rename(id, name)
            .map_err(|e| validation_err("rename feature", e))?;
        self.bump_generation();
        Ok(())
    }

    pub(crate) fn set_datum_visible(&mut self, id: u64, visible: bool) {
        self.extras.datum_visibility.insert(id, visible);
        self.bump_generation();
    }

    pub fn sketch_settings(&self) -> &oblikovati_api::types::SketchSettings {
        &self.extras.sketch_settings
    }

    pub fn set_sketch_settings(&mut self, settings: oblikovati_api::types::SketchSettings) {
        self.extras.sketch_settings = settings;
        self.bump_generation();
    }

    pub(crate) fn freeform_cages(
        &self,
    ) -> &BTreeMap<u64, crate::features::wire_freeform::FreeformCageState> {
        &self.extras.freeform_cages
    }

    pub(crate) fn freeform_cages_mut(
        &mut self,
    ) -> &mut BTreeMap<u64, crate::features::wire_freeform::FreeformCageState> {
        self.bump_generation();
        &mut self.extras.freeform_cages
    }

    pub(crate) fn allocate_id_wire(&mut self) -> Result<u64, DomainError> {
        self.allocate_id()
    }

    pub(crate) fn mark_mutated(&mut self) {
        self.bump_generation();
    }

    pub(super) fn allocate_id(&mut self) -> Result<u64, DomainError> {
        self.base.reservations_mut().allocate().map_err(Into::into)
    }

    pub(super) fn bump_generation(&mut self) {
        self.generation = self.generation.saturating_add(1);
        self.base.mark_dirty();
    }

    pub(super) fn bump_generation_derived(&mut self) {
        self.generation = self.generation.saturating_add(1);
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
        model_states::sync_changed_parameters(
            &mut self.extras.model_states,
            &self.parameters,
            changed,
        )?;
        self.solve_dirty_sketches()?;
        self.bump_generation();
        Ok(())
    }
}

fn default_guid_for_id(id: DocumentId) -> DocumentGuid {
    let raw = id.raw();
    let hex = format!("{:08x}-0000-4000-8000-{:012x}", raw as u32, raw);
    hex.parse().expect("formatted document guid is valid")
}

pub(super) fn validation_err(
    subject: impl Into<String>,
    detail: impl std::fmt::Display,
) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected: detail.to_string(),
    }
}
