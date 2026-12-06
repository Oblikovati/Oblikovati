// SPDX-License-Identifier: GPL-2.0-only
//! Encapsulated `PartDocument` aggregate root composing `DocumentBase` with zero `pub` fields.

mod invariants;
mod mutations;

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

/// Bundle of decoded fields used by the private `.opd` codec to restore a [`PartDocument`].
pub(crate) struct RestoredPartFields {
    pub(crate) base: DocumentBase,
    pub(crate) parameters: ParameterSheet,
    pub(crate) sketches: DocumentSketches,
    pub(crate) features: PartFeatureGraph,
    pub(crate) assets: DocumentAssets,
    pub(crate) model_states: ModelStateMembers,
    pub(crate) design_views: PartDesignViews,
    pub(crate) origin_visibility: OriginVisibility,
    pub(crate) ipart_factory: Option<IpartFactory>,
    pub(crate) shape_generator: Option<ShapeGeneratorStudy>,
    pub(crate) named_views: NamedViews,
    pub(crate) body_names: BTreeMap<String, String>,
    pub(crate) preview_picture: Option<Vec<u8>>,
    pub(crate) preview_picture_raw: Option<Value>,
    pub(crate) attributes_raw: Option<Value>,
    pub(crate) preserved_package: Option<RawDocumentPackage>,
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
    assets: DocumentAssets,
    pub(super) model_states: ModelStateMembers,
    design_views: PartDesignViews,
    pub(super) origin_visibility: OriginVisibility,
    pub(super) ipart_factory: Option<IpartFactory>,
    shape_generator: Option<ShapeGeneratorStudy>,
    pub(super) named_views: NamedViews,
    pub(super) body_names: BTreeMap<String, String>,
    pub(super) preview_picture: Option<Vec<u8>>,
    pub(super) preview_picture_raw: Option<Value>,
    attributes_raw: Option<Value>,
    preserved_package: Option<RawDocumentPackage>,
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
        Self::from_parts(base, ParameterSheet::new(units), Default::default())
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
            assets: fields.assets,
            model_states: fields.model_states,
            design_views: fields.design_views,
            origin_visibility: fields.origin_visibility,
            ipart_factory: fields.ipart_factory,
            shape_generator: fields.shape_generator,
            named_views: fields.named_views,
            body_names: fields.body_names,
            preview_picture: fields.preview_picture,
            preview_picture_raw: fields.preview_picture_raw,
            attributes_raw: fields.attributes_raw,
            preserved_package: fields.preserved_package,
            derived_sources: BTreeMap::new(),
            generation: 1,
        }
    }

    fn from_parts(
        base: DocumentBase,
        parameters: ParameterSheet,
        sketches: DocumentSketches,
    ) -> Self {
        Self::restore(RestoredPartFields {
            base,
            parameters,
            sketches,
            features: PartFeatureGraph::default(),
            assets: DocumentAssets::default(),
            model_states: ModelStateMembers::default(),
            design_views: PartDesignViews::default(),
            origin_visibility: OriginVisibility::default(),
            ipart_factory: None,
            shape_generator: None,
            named_views: NamedViews::default(),
            body_names: BTreeMap::new(),
            preview_picture: None,
            preview_picture_raw: None,
            attributes_raw: None,
            preserved_package: None,
        })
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

    pub fn shape_generator_study(&self) -> Option<&ShapeGeneratorStudy> {
        self.shape_generator.as_ref()
    }

    pub fn named_views(&self) -> &NamedViews {
        &self.named_views
    }

    pub fn body_names(&self) -> &BTreeMap<String, String> {
        &self.body_names
    }

    pub fn preview_picture(&self) -> Option<&[u8]> {
        self.preview_picture.as_deref()
    }

    pub const fn generation(&self) -> u64 {
        self.generation
    }

    pub(crate) fn preview_picture_raw(&self) -> Option<&Value> {
        self.preview_picture_raw.as_ref()
    }

    pub(crate) fn attributes_raw(&self) -> Option<&Value> {
        self.attributes_raw.as_ref()
    }

    pub(crate) fn preserved_package(&self) -> Option<&RawDocumentPackage> {
        self.preserved_package.as_ref()
    }

    pub(crate) fn derived_sources(&self) -> &BTreeMap<String, PartEvalSnapshot> {
        &self.derived_sources
    }

    /// Transitively re-solve all pending/parameterized sketches against current parameters.
    pub(crate) fn solve_dirty_sketches(&mut self) -> Result<(), DomainError> {
        let limits = SketchSolveLimits::default();
        let (candidate, _cancelled) = self.sketches.solve_pending_with_limits(
            &self.parameters,
            limits.max_iterations,
            limits.max_trial_steps,
            limits.relative_tolerance,
            limits.rank_tolerance,
            || false,
            |_| Ok(Vec::new()),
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
            model_states: Some(self.model_states.clone()),
            ipart_factory: self.ipart_factory.clone(),
        }
    }

    pub(super) fn allocate_id(&mut self) -> Result<u64, DomainError> {
        self.base.reservations_mut().allocate().map_err(Into::into)
    }

    pub(super) fn bump_generation(&mut self) {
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

    fn on_parameters_changed(&mut self, _changed: &[ParameterId]) -> Result<(), DomainError> {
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
