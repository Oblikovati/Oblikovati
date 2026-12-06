// SPDX-License-Identifier: GPL-2.0-only
//! Encapsulated `AssemblyDocument` aggregate root implementing `oblikovati_foundation::Document`.

use crate::{
    assembly::{AssemblyOccurrenceRecipe, AssemblyRelationshipRecipe, assign_open_occurrence_ids},
    assembly_joint::AssemblyJointRecipe,
    assembly_pattern::AssemblyPatternRecipe,
    express::SavedAssemblyView,
};
use oblikovati_assets::DocumentAssets;
use oblikovati_foundation::{
    Document, DocumentBase, DocumentGuid, DocumentId, DocumentKind, DomainError, ParameterId,
    UnitsOfMeasure,
};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::{DocumentSketchId, DocumentSketches, Sketch2D, SketchPlane};
use oblikovati_storage::RawDocumentPackage;
use std::collections::BTreeMap;

/// Per-occurrence material and visual appearance override owned by an [`AssemblyDocument`].
#[derive(Clone, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OccurrenceAssetOverride {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appearance_id: Option<String>,
}

/// Return the canonical 4x4 row-major identity occurrence transform.
pub fn identity_transform() -> Vec<f64> {
    vec![
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]
}

/// Bundle used by `AssemblyCodec` to restore a decoded [`AssemblyDocument`].
pub(crate) struct RestoredAssemblyFields {
    pub(crate) base: DocumentBase,
    pub(crate) occurrences: Vec<AssemblyOccurrenceRecipe>,
    pub(crate) occurrence_high_water: u64,
    pub(crate) ground_first_component: bool,
    pub(crate) patterns: Vec<AssemblyPatternRecipe>,
    pub(crate) relationships: Vec<AssemblyRelationshipRecipe>,
    pub(crate) joints: Vec<AssemblyJointRecipe>,
    pub(crate) parameters: ParameterSheet,
    pub(crate) sketches: DocumentSketches,
    pub(crate) next_sketch_id: u64,
    pub(crate) assets: DocumentAssets,
    pub(crate) express_view: Option<SavedAssemblyView>,
    pub(crate) occurrence_assets: BTreeMap<u64, OccurrenceAssetOverride>,
    pub(crate) preserved_package: Option<RawDocumentPackage>,
}

/// Assembly Bounded Context Aggregate Root.
///
/// All fields are private; every mutation validates occurrence invariants, assigns unique
/// monotonic `session_id`s, marks the document dirty, and increments `generation`.
#[derive(Clone, Debug)]
pub struct AssemblyDocument {
    base: DocumentBase,
    occurrences: Vec<AssemblyOccurrenceRecipe>,
    occurrence_high_water: u64,
    ground_first_component: bool,
    patterns: Vec<AssemblyPatternRecipe>,
    relationships: Vec<AssemblyRelationshipRecipe>,
    joints: Vec<AssemblyJointRecipe>,
    parameters: ParameterSheet,
    sketches: DocumentSketches,
    next_sketch_id: u64,
    assets: DocumentAssets,
    occurrence_assets: BTreeMap<u64, OccurrenceAssetOverride>,
    express_view: Option<SavedAssemblyView>,
    preserved_package: Option<RawDocumentPackage>,
    generation: u64,
}

impl AssemblyDocument {
    /// Construct a fresh Assembly document with default units and grounded-first option enabled.
    pub fn new(id: DocumentId, display_name: impl Into<String>) -> Self {
        Self::with_units(id, display_name, UnitsOfMeasure::default())
    }

    /// Construct a fresh Assembly document with explicit display units.
    pub fn with_units(id: DocumentId, name: impl Into<String>, units: UnitsOfMeasure) -> Self {
        Self {
            base: init_base(id, name),
            occurrences: Vec::new(),
            occurrence_high_water: 0,
            ground_first_component: true,
            patterns: Vec::new(),
            relationships: Vec::new(),
            joints: Vec::new(),
            parameters: ParameterSheet::new(units),
            sketches: DocumentSketches::default(),
            next_sketch_id: 1,
            assets: DocumentAssets::default(),
            occurrence_assets: BTreeMap::new(),
            express_view: None,
            preserved_package: None,
            generation: 1,
        }
    }

    pub(crate) fn restore(mut fields: RestoredAssemblyFields) -> Result<Self, DomainError> {
        ensure_base_guid(&mut fields.base);
        ensure_occurrence_ids(&mut fields.occurrences, &mut fields.occurrence_high_water)?;
        let next_sk = next_sketch_after(&fields.sketches, fields.next_sketch_id);
        Ok(Self::from_validated_fields(fields, next_sk))
    }

    fn from_validated_fields(f: RestoredAssemblyFields, next_sketch_id: u64) -> Self {
        Self {
            base: f.base,
            occurrences: f.occurrences,
            occurrence_high_water: f.occurrence_high_water,
            ground_first_component: f.ground_first_component,
            patterns: f.patterns,
            relationships: f.relationships,
            joints: f.joints,
            parameters: f.parameters,
            sketches: f.sketches,
            next_sketch_id,
            assets: f.assets,
            occurrence_assets: f.occurrence_assets,
            express_view: f.express_view,
            preserved_package: f.preserved_package,
            generation: 1,
        }
    }

    pub const fn generation(&self) -> u64 {
        self.generation
    }

    pub fn guid(&self) -> DocumentGuid {
        self.base
            .guid()
            .unwrap_or_else(|| default_guid(self.base.id()))
    }

    pub fn occurrences(&self) -> &[AssemblyOccurrenceRecipe] {
        &self.occurrences
    }

    pub const fn occurrence_high_water(&self) -> u64 {
        self.occurrence_high_water
    }

    pub const fn ground_first_component(&self) -> bool {
        self.ground_first_component
    }

    pub fn set_ground_first_component(&mut self, value: bool) {
        self.ground_first_component = value;
        self.touch();
    }

    pub fn patterns(&self) -> &[AssemblyPatternRecipe] {
        &self.patterns
    }

    pub fn relationships(&self) -> &[AssemblyRelationshipRecipe] {
        &self.relationships
    }

    pub fn joints(&self) -> &[AssemblyJointRecipe] {
        &self.joints
    }

    pub fn parameters(&self) -> &ParameterSheet {
        &self.parameters
    }

    pub fn parameters_mut(&mut self) -> &mut ParameterSheet {
        self.touch();
        &mut self.parameters
    }

    pub fn sketches(&self) -> &DocumentSketches {
        &self.sketches
    }

    pub(crate) const fn next_sketch_id(&self) -> u64 {
        self.next_sketch_id
    }

    pub fn assets(&self) -> &DocumentAssets {
        &self.assets
    }

    pub fn assets_mut(&mut self) -> &mut DocumentAssets {
        self.touch();
        &mut self.assets
    }

    pub fn express_view(&self) -> Option<&SavedAssemblyView> {
        self.express_view.as_ref()
    }

    pub(crate) fn preserved_package(&self) -> Option<&RawDocumentPackage> {
        self.preserved_package.as_ref()
    }

    pub fn occurrence_asset_override(&self, session_id: u64) -> Option<&OccurrenceAssetOverride> {
        self.occurrence_assets.get(&session_id)
    }

    pub fn occurrence_asset_overrides(&self) -> &BTreeMap<u64, OccurrenceAssetOverride> {
        &self.occurrence_assets
    }

    /// Place a new component occurrence and return its assigned unique `session_id`.
    pub fn place_occurrence(
        &mut self,
        name: impl Into<String>,
        component: impl Into<String>,
        transform: Vec<f64>,
    ) -> Result<u64, DomainError> {
        let grounded = self.ground_first_component && self.occurrences.is_empty();
        let matrix = normalize_transform(transform);
        let id = self.next_occurrence_id();
        let row = new_occurrence_recipe(id, name.into(), component.into(), matrix, grounded);
        row.validate().map_err(|e| doc_err("occurrence", e))?;
        self.occurrences.push(row);
        self.occurrence_high_water = self.occurrence_high_water.max(id);
        self.express_view = None;
        self.touch();
        Ok(id)
    }

    /// Place another occurrence reusing an existing component definition reference.
    pub fn place_by_definition(
        &mut self,
        source_session_id: u64,
        name: impl Into<String>,
        transform: Vec<f64>,
    ) -> Result<u64, DomainError> {
        let component = self.find_occurrence(source_session_id)?.component.clone();
        self.place_occurrence(name, component, transform)
    }

    /// Remove an occurrence and its asset override by `session_id`.
    pub fn remove_occurrence(
        &mut self,
        session_id: u64,
    ) -> Result<AssemblyOccurrenceRecipe, DomainError> {
        let idx = self.occurrence_index(session_id)?;
        let removed = self.occurrences.remove(idx);
        self.occurrence_assets.remove(&session_id);
        self.express_view = None;
        self.touch();
        Ok(removed)
    }

    /// Replace the referenced component path of an existing occurrence.
    pub fn replace_occurrence(
        &mut self,
        session_id: u64,
        new_component: impl Into<String>,
    ) -> Result<(), DomainError> {
        let comp = new_component.into();
        if comp.is_empty() {
            return Err(doc_err("component", "non-empty component reference"));
        }
        self.find_occurrence_mut(session_id)?.component = comp;
        self.express_view = None;
        self.touch();
        Ok(())
    }

    /// Toggle suppression on an occurrence.
    pub fn set_occurrence_suppressed(
        &mut self,
        session_id: u64,
        suppressed: bool,
    ) -> Result<(), DomainError> {
        self.find_occurrence_mut(session_id)?.suppressed = suppressed;
        self.touch();
        Ok(())
    }

    /// Toggle grounded flag on an occurrence.
    pub fn set_occurrence_grounded(
        &mut self,
        session_id: u64,
        grounded: bool,
    ) -> Result<(), DomainError> {
        self.find_occurrence_mut(session_id)?.grounded = grounded;
        self.touch();
        Ok(())
    }

    /// Update the 4x4 row-major transform of an occurrence.
    pub fn set_occurrence_transform(
        &mut self,
        session_id: u64,
        transform: Vec<f64>,
    ) -> Result<(), DomainError> {
        let mut candidate = self.find_occurrence(session_id)?.clone();
        candidate.transform = transform;
        candidate.validate().map_err(|e| doc_err("transform", e))?;
        *self.find_occurrence_mut(session_id)? = candidate;
        self.express_view = None;
        self.touch();
        Ok(())
    }

    /// Set a material and/or appearance override on a specific occurrence.
    pub fn set_occurrence_asset_override(
        &mut self,
        session_id: u64,
        override_spec: OccurrenceAssetOverride,
    ) -> Result<(), DomainError> {
        let _ = self.occurrence_index(session_id)?;
        if override_spec.material_id.is_none() && override_spec.appearance_id.is_none() {
            self.occurrence_assets.remove(&session_id);
        } else {
            self.occurrence_assets.insert(session_id, override_spec);
        }
        self.touch();
        Ok(())
    }

    /// Attach a validated cached Express view to this document.
    pub fn set_express_view(&mut self, view: Option<SavedAssemblyView>) -> Result<(), DomainError> {
        if let Some(ref v) = view {
            v.validate_content()?;
        }
        self.express_view = view;
        self.touch();
        Ok(())
    }

    /// Add an assembly-level sketch on a datum plane.
    pub fn add_sketch(
        &mut self,
        name: impl Into<String>,
        plane: SketchPlane,
        sketch: Sketch2D,
    ) -> Result<DocumentSketchId, DomainError> {
        let id = DocumentSketchId(self.next_sketch_id);
        let name = name.into();
        self.sketches
            .add(id, &name, plane, sketch)
            .map_err(|e| doc_err("sketch", e))?;
        self.next_sketch_id += 1;
        self.touch();
        Ok(id)
    }

    /// Append an authored assembly relationship constraint.
    pub fn add_relationship(&mut self, relationship: AssemblyRelationshipRecipe) {
        self.relationships.push(relationship);
        self.touch();
    }

    /// Append an authored assembly occurrence pattern.
    pub fn add_pattern(&mut self, pattern: AssemblyPatternRecipe) {
        self.patterns.push(pattern);
        self.touch();
    }

    /// Append an authored assembly joint.
    pub fn add_joint(&mut self, joint: AssemblyJointRecipe) {
        self.joints.push(joint);
        self.touch();
    }

    /// Look up one occurrence by `session_id`.
    pub fn find_occurrence(
        &self,
        session_id: u64,
    ) -> Result<&AssemblyOccurrenceRecipe, DomainError> {
        let idx = self.occurrence_index(session_id)?;
        Ok(&self.occurrences[idx])
    }

    fn find_occurrence_mut(
        &mut self,
        session_id: u64,
    ) -> Result<&mut AssemblyOccurrenceRecipe, DomainError> {
        let idx = self.occurrence_index(session_id)?;
        Ok(&mut self.occurrences[idx])
    }

    fn occurrence_index(&self, session_id: u64) -> Result<usize, DomainError> {
        self.occurrences
            .iter()
            .position(|row| row.session_id == session_id)
            .ok_or_else(|| doc_err("occurrence", format!("existing session_id {session_id}")))
    }

    fn next_occurrence_id(&self) -> u64 {
        let max_existing = self
            .occurrences
            .iter()
            .map(|r| r.session_id)
            .max()
            .unwrap_or(0);
        self.occurrence_high_water.max(max_existing) + 1
    }

    fn touch(&mut self) {
        self.generation += 1;
        self.base.mark_dirty();
    }
}

impl Document for AssemblyDocument {
    fn kind(&self) -> DocumentKind {
        DocumentKind::Assembly
    }

    fn base(&self) -> &DocumentBase {
        &self.base
    }

    fn base_mut(&mut self) -> &mut DocumentBase {
        &mut self.base
    }

    fn on_parameters_changed(&mut self, changed: &[ParameterId]) -> Result<(), DomainError> {
        if !changed.is_empty() {
            self.touch();
        }
        Ok(())
    }
}

fn new_occurrence_recipe(
    session_id: u64,
    name: String,
    component: String,
    transform: Vec<f64>,
    grounded: bool,
) -> AssemblyOccurrenceRecipe {
    AssemblyOccurrenceRecipe {
        session_id,
        name,
        component,
        transform,
        grounded,
        ..AssemblyOccurrenceRecipe::default()
    }
}

fn next_sketch_after(sketches: &DocumentSketches, floor: u64) -> u64 {
    let max_existing = sketches.sketch_ids().into_iter().max().unwrap_or(0);
    floor.max(max_existing + 1)
}

fn ensure_base_guid(base: &mut DocumentBase) {
    if base.guid().is_none() {
        let id = base.id();
        base.set_guid(default_guid(id));
    }
}

fn ensure_occurrence_ids(
    occurrences: &mut [AssemblyOccurrenceRecipe],
    high_water: &mut u64,
) -> Result<(), DomainError> {
    if occurrences.iter().any(|row| row.session_id == 0) {
        assign_open_occurrence_ids(occurrences).map_err(|e| doc_err("occurrenceIds", e))?;
    }
    let max_id = occurrences.iter().map(|r| r.session_id).max().unwrap_or(0);
    *high_water = (*high_water).max(max_id);
    Ok(())
}

fn init_base(id: DocumentId, name: impl Into<String>) -> DocumentBase {
    let mut base = DocumentBase::new(id, name);
    base.set_guid(default_guid(id));
    base
}

fn normalize_transform(transform: Vec<f64>) -> Vec<f64> {
    if transform.is_empty() {
        identity_transform()
    } else {
        transform
    }
}

fn default_guid(id: DocumentId) -> DocumentGuid {
    let mut bytes = [0u8; 16];
    bytes[..3].copy_from_slice(b"ASM");
    bytes[8..].copy_from_slice(&id.raw().to_be_bytes());
    DocumentGuid::from_bytes(bytes)
}

fn doc_err(subject: &str, detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: format!("assembly.{subject}"),
        expected: detail.to_string(),
    }
}
