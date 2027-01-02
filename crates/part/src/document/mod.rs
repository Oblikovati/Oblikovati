// SPDX-License-Identifier: GPL-2.0-only
//! Encapsulated `PartDocument` aggregate root composing `DocumentBase` with zero `pub` fields.

mod accessors;
mod construction_plane;
mod curvature_combs;
mod datum_names;
mod derived_sources;
mod feature_delete;
mod feature_mutations;
mod invariants;
mod layer_folders;
mod model_state_properties;
mod model_states;
mod mutations;
pub(crate) mod object_pivots;
pub(crate) mod old_attributes;
mod opened_file_notes;
mod sample;
mod selection_sets;
mod sketch_chain;
mod sketch_curve_points;
mod sketch_delete;
mod sketch_dimensions;
mod sketch_marks;
mod sketch_queries;
mod sketch_regions;
mod sketch_relations;
mod surfacing_state;
mod ucs_inputs;

pub(crate) use derived_sources::{DerivedSource, DerivedSources};
pub(crate) use layer_folders::LayerFolders;
pub use opened_file_notes::OpenedFileNote;
pub(crate) use selection_sets::{SelectionSet, SelectionSets};

use crate::{
    design_view::PartDesignViews,
    eval_source::{PartEvalSnapshot, SketchSolveLimits},
    feature::{FeatureSequence, part::PartFeatureDefinition, work_geometry::EvaluatedSketchFrames},
    ipart_factory::IpartFactory,
    model_state::ModelStateMembers,
    origin_visibility::OriginVisibility,
    point_cloud::PointClouds,
    shape_generator::ShapeGeneratorStudy,
};
use oblikovati_assets::DocumentAssets;
use oblikovati_foundation::{
    Document, DocumentBase, DocumentGuid, DocumentId, DocumentKind, DomainError, ParameterId,
    UnitsOfMeasure,
};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::DocumentSketches;
use oblikovati_storage::RawDocumentPackage;
use serde_yaml_ng::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// Authoritative ordered Part feature graph (real migrated `FeatureSequence`).
pub type PartFeatureGraph = FeatureSequence<PartFeatureDefinition>;

/// Persisted control-cage edits (`setLevel`, `moveVertices`, `creaseEdges`) for one Freeform feature.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct FreeformCageEdits {
    pub(crate) level: i64,
    pub(crate) vertex_offsets: BTreeMap<usize, [f64; 3]>,
    pub(crate) edge_creases: BTreeMap<[usize; 2], f64>,
}

impl FreeformCageEdits {
    pub(crate) fn has_edits(&self) -> bool {
        self.level > 0 || !self.vertex_offsets.is_empty() || !self.edge_creases.is_empty()
    }
}

/// Secondary Part sections owned privately by [`PartDocument`] and restored by `PartCodec`.
#[derive(Clone, Debug, Default)]
pub(crate) struct PartExtras {
    pub(crate) assets: DocumentAssets,
    pub(crate) model_states: ModelStateMembers,
    pub(crate) design_views: PartDesignViews,
    pub(crate) origin_visibility: OriginVisibility,
    /// The origin planes that do not follow the size of the model in the view.
    pub(crate) origin_fixed_sizes: BTreeSet<crate::origin_visibility::OriginItem>,
    pub(crate) point_clouds: PointClouds,
    /// `None` means the canonical defaults; a file without the section stays without it.
    pub(crate) sketch_settings: Option<oblikovati_api::types::SketchSettings>,
    pub(crate) dimension_names: oblikovati_sketch::SketchDimensionNameReservations,
    pub(crate) ipart_factory: Option<IpartFactory>,
    pub(crate) export_objects: BTreeMap<String, bool>,
    pub(crate) shape_generator: Option<ShapeGeneratorStudy>,
    pub(crate) body_names: BTreeMap<String, String>,
    pub(crate) body_visibility: BTreeMap<String, bool>,
    pub(crate) surface_visibility: BTreeMap<String, bool>,
    pub(crate) freeform_cages: BTreeMap<u64, FreeformCageEdits>,
    /// What the user must know about the opened file; a file does not keep it.
    pub(crate) opened_file_notes: Vec<OpenedFileNote>,
    pub(crate) symmetry_state: Option<oblikovati_api::wire::SymmetryState>,
    pub(crate) diagnostic_shading: Option<oblikovati_api::wire::DiagnosticShadingArgs>,
    /// The sketch curves that show a curvature comb in this session; a file does not keep them.
    pub(crate) curvature_combs: BTreeSet<oblikovati_sketch::SketchEntityId>,
    pub(crate) curvature_comb_look: oblikovati_command_core::CurvatureCombLook,
    pub(crate) collections: Vec<oblikovati_api::wire::BodyCollectionInfo>,
    pub(crate) next_collection_id: u64,
    pub(crate) layer_folders: LayerFolders,
    pub(crate) selection_sets: SelectionSets,
    /// The plane of the typed coordinates; `None` for the axes of the part.
    pub(crate) construction_plane: Option<String>,
    /// The measurements that stay with the model.
    pub(crate) locators: Vec<crate::locators::Locator>,
    /// The curves that do not show their blend points.
    pub(crate) hidden_blend_points: BTreeSet<u64>,
    /// The pivots of an object for the feature that makes it.
    pub(crate) object_pivots: BTreeMap<u64, object_pivots::ObjectPivots>,
    /// The settings of the sections that the view shows.
    pub(crate) dynamic_section: Option<oblikovati_api::wire::DynamicSectionConfig>,
    pub(crate) preview_picture: Option<Vec<u8>>,
    pub(crate) preview_picture_raw: Option<Value>,
    pub(crate) preserved_package: Option<RawDocumentPackage>,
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
    pub(super) derived_sources: Arc<DerivedSources>,
    /// The places in the bodies that the sketches read, from the last evaluation.
    pub(super) sketch_frames: EvaluatedSketchFrames,
    generation: u64,
    /// The identity of this content. A copy has the same one until one of the two changes.
    revision: Arc<()>,
}

impl PartDocument {
    /// Construct a fresh Part document with Primary model state and default design views.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert_eq!(doc.generation(), 1);
    /// ```
    pub fn new(id: DocumentId, display_name: impl Into<String>) -> Self {
        Self::with_units(id, display_name, UnitsOfMeasure::default())
    }

    /// Construct a fresh Part document with explicit display units.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DocumentId, UnitsOfMeasure};
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::with_units(DocumentId::new(1).unwrap(), "Part1", UnitsOfMeasure::default());
    /// assert_eq!(doc.generation(), 1);
    /// ```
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
        reserve_model_state_ids(&mut fields.base, &fields.extras.model_states);
        Self {
            base: fields.base,
            parameters: fields.parameters,
            sketches: fields.sketches,
            features: fields.features,
            extras: fields.extras,
            derived_sources: Arc::default(),
            sketch_frames: Default::default(),
            generation: 1,
            revision: Arc::default(),
        }
    }

    /// Analyze a document sketch's structural degrees of freedom with projected origin/datum anchors grounded.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// use oblikovati_sketch::DocumentSketchId;
    /// fn analyze(doc: &PartDocument, id: DocumentSketchId) {
    ///     let _ = doc.analyze_sketch_constraints(id, 1e-6);
    /// }
    /// ```
    pub fn analyze_sketch_constraints(
        &self,
        id: oblikovati_sketch::DocumentSketchId,
        rank_tolerance: f64,
    ) -> Result<oblikovati_api::wire::ConstraintStatusResult, oblikovati_sketch::SketchError> {
        let anchors = self
            .to_eval_snapshot()
            .resolve_sketch_projected_points(id)?;
        let geom = self.sketches.get(id)?.geometry();
        let s = geom.analyze_with_grounded_points(&self.parameters, &anchors, rank_tolerance)?;
        Ok(oblikovati_api::wire::ConstraintStatusResult {
            status: oblikovati_sketch::Sketch2D::constraint_status_name(s.status),
            dof: s.degrees_of_freedom as i64,
            variables: s.variables as i64,
            equations: s.equations as i64,
            redundant: s.redundant_equations as i64,
        })
    }

    pub(crate) fn preview_picture_raw(&self) -> Option<&Value> {
        self.extras.preview_picture_raw.as_ref()
    }

    pub(crate) fn preserved_package(&self) -> Option<&RawDocumentPackage> {
        self.extras.preserved_package.as_ref()
    }

    pub(crate) fn derived_sources(&self) -> &Arc<DerivedSources> {
        &self.derived_sources
    }

    /// Transitively re-solve all pending sketches with evaluated datum point projections.
    pub(crate) fn solve_dirty_sketches(&mut self) -> Result<(), DomainError> {
        let datums = self
            .features
            .evaluate_work_geometry(&self.parameters)
            .map_err(|e| validation_err("evaluate datums", e))?
            .with_sketch_frames(&self.sketch_frames);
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

    /// The document keeps the places that only the evaluation finds.
    pub(crate) fn keep_evaluated_places(&mut self, evaluated: &crate::eval::EvaluatedPart) {
        self.hold_grounded_planes(evaluated);
        self.keep_sketch_frames(evaluated.evaluation().sketch_frames());
    }

    /// A plane that is grounded now keeps the place that the evaluation found (#4432).
    fn hold_grounded_planes(&mut self, evaluated: &crate::eval::EvaluatedPart) {
        self.features
            .hold_grounded_planes(|id| evaluated.datum_plane(id).ok());
    }

    pub(crate) fn to_eval_snapshot(&self) -> PartEvalSnapshot {
        PartEvalSnapshot {
            parameters: self.parameters.clone(),
            sketches: self.sketches.clone(),
            work_geometry: self.features.clone(),
            model_states: Some(self.extras.model_states.clone()),
            ipart_factory: self.extras.ipart_factory.clone(),
            freeform_cages: self.extras.freeform_cages.clone(),
            live_inputs: Default::default(),
            sketch_frames: self.sketch_frames.clone(),
        }
    }

    pub(crate) fn model_states_mut(&mut self) -> &mut ModelStateMembers {
        &mut self.extras.model_states
    }

    pub(crate) fn point_clouds(&self) -> &PointClouds {
        &self.extras.point_clouds
    }

    pub(crate) fn point_clouds_mut(&mut self) -> &mut PointClouds {
        &mut self.extras.point_clouds
    }

    pub(crate) fn design_views_mut(&mut self) -> &mut PartDesignViews {
        &mut self.extras.design_views
    }

    pub(crate) fn project_active_model_state(&mut self) -> Result<(), DomainError> {
        model_states::project_active_parameters(&self.extras.model_states, &mut self.parameters)?;
        self.project_active_properties()?;
        self.solve_dirty_sketches()?;
        self.bump_generation();
        Ok(())
    }

    /// The grid, snap, and inference settings of this document, or the canonical defaults (#3772).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let part = oblikovati_part::PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(part.sketch_settings().infer_constraints);
    /// ```
    pub fn sketch_settings(&self) -> oblikovati_api::types::SketchSettings {
        let explicit = self.extras.sketch_settings.as_ref();
        explicit
            .cloned()
            .unwrap_or_else(oblikovati_command_core::default_sketch_settings)
    }

    /// Replace the sketch settings; they are saved with the document.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let mut part = oblikovati_part::PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let mut settings = part.sketch_settings();
    /// settings.infer_constraints = false;
    /// part.set_sketch_settings(settings);
    /// assert!(!part.sketch_settings().infer_constraints);
    /// ```
    pub fn set_sketch_settings(&mut self, settings: oblikovati_api::types::SketchSettings) {
        self.extras.sketch_settings = Some(settings);
        self.bump_generation();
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
        self.bump_generation_derived();
        self.base.mark_dirty();
    }

    pub(super) fn bump_generation_derived(&mut self) {
        self.generation = self.generation.saturating_add(1);
        self.revision = Arc::default();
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

    fn keep_reservations_of(&mut self, live: &Self) {
        self.keep_dimension_names_of(live);
    }
}

/// Seeded or restored model-state members share the document recipe namespace, so reserve them.
fn reserve_model_state_ids(base: &mut DocumentBase, members: &ModelStateMembers) {
    let highest = members.list().iter().map(|m| m.id).max().unwrap_or(0);
    base.reservations_mut().reserve_through(highest);
}

fn default_guid_for_id(id: DocumentId) -> DocumentGuid {
    let raw = id.raw();
    let low = (raw as u32).to_be_bytes();
    let tail = raw.to_be_bytes();
    DocumentGuid::from_bytes([
        low[0], low[1], low[2], low[3], 0x00, 0x00, 0x40, 0x00, 0x80, 0x00, tail[2], tail[3],
        tail[4], tail[5], tail[6], tail[7],
    ])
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
