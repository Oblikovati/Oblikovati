// SPDX-License-Identifier: GPL-2.0-only
//! Encapsulated `AssemblyDocument` aggregate root implementing `oblikovati_foundation::Document`.

mod lent_part;
mod mutations;
mod shown_view;

use crate::{
    assembly::{AssemblyOccurrenceRecipe, AssemblyRelationshipRecipe},
    assembly_joint::AssemblyJointRecipe,
    assembly_pattern::AssemblyPatternRecipe,
    document_ops::{
        default_guid, doc_err, ensure_base_guid, ensure_occurrence_ids, init_base,
        next_sketch_after,
    },
    express::SavedAssemblyView,
};
use oblikovati_assets::DocumentAssets;
use oblikovati_foundation::{
    Document, DocumentBase, DocumentGuid, DocumentId, DocumentKind, DomainError, ParameterId,
    UnitsOfMeasure,
};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::DocumentSketches;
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
///
/// # Example
/// ```
/// let m = oblikovati_assembly::identity_transform();
/// assert_eq!(m.len(), 16);
/// assert_eq!(m[0], 1.0);
/// ```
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
    pub(crate) wire_state: crate::document_ops::AssemblyWireState,
}

impl RestoredAssemblyFields {
    fn empty(base: DocumentBase, units: UnitsOfMeasure) -> Self {
        Self {
            base,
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
            express_view: None,
            occurrence_assets: BTreeMap::new(),
            preserved_package: None,
            wire_state: crate::document_ops::AssemblyWireState::default(),
        }
    }
}

#[derive(Clone, Debug, Default)]
struct StoredPackageState {
    express_view: Option<SavedAssemblyView>,
    preserved_package: Option<RawDocumentPackage>,
}

impl StoredPackageState {
    fn new(
        express_view: Option<SavedAssemblyView>,
        preserved_package: Option<RawDocumentPackage>,
    ) -> Self {
        Self {
            express_view,
            preserved_package,
        }
    }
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
    package: StoredPackageState,
    pub(crate) wire_state: crate::document_ops::AssemblyWireState,
    /// What the last solve could not satisfy; the next solve does not search it again (#4428).
    pub(crate) contradictions: crate::positioning::Contradictions,
    generation: u64,
}

impl AssemblyDocument {
    /// Construct a fresh Assembly document with default units and grounded-first option enabled.
    ///
    /// # Example
    /// ```
    /// let doc = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "Top");
    /// assert!(doc.occurrences().is_empty());
    /// ```
    pub fn new(id: DocumentId, display_name: impl Into<String>) -> Self {
        Self::with_units(id, display_name, UnitsOfMeasure::default())
    }

    /// Construct a fresh Assembly document with explicit display units.
    ///
    /// # Example
    /// ```
    /// let u = oblikovati_foundation::UnitsOfMeasure::default();
    /// let doc = oblikovati_assembly::AssemblyDocument::with_units(oblikovati_foundation::DocumentId::new(2).unwrap(), "Sub", u);
    /// assert_eq!(doc.generation(), 1);
    /// ```
    pub fn with_units(id: DocumentId, name: impl Into<String>, units: UnitsOfMeasure) -> Self {
        Self::from_validated_fields(RestoredAssemblyFields::empty(init_base(id, name), units), 1)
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
            package: StoredPackageState::new(f.express_view, f.preserved_package),
            wire_state: f.wire_state,
            contradictions: Default::default(),
            generation: 1,
        }
    }

    /// Return the monotonic mutation counter incremented on every document edit.
    ///
    /// # Example
    /// ```
    /// let d = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "G");
    /// assert_eq!(d.generation(), 1);
    /// ```
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    /// Return the stable persistent [`DocumentGuid`] for this assembly.
    ///
    /// # Example
    /// ```
    /// let d = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(3).unwrap(), "Id");
    /// assert!(!d.guid().to_string().is_empty());
    /// ```
    pub fn guid(&self) -> DocumentGuid {
        self.base
            .guid()
            .unwrap_or_else(|| default_guid(self.base.id()))
    }

    /// Return the ordered slice of placed component occurrences.
    ///
    /// # Example
    /// ```
    /// let d = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "O");
    /// assert_eq!(d.occurrences().len(), 0);
    /// ```
    pub fn occurrences(&self) -> &[AssemblyOccurrenceRecipe] {
        &self.occurrences
    }

    /// Return the highest occurrence `session_id` ever allocated in this assembly.
    ///
    /// # Example
    /// ```
    /// let d = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "H");
    /// assert_eq!(d.occurrence_high_water(), 0);
    /// ```
    pub const fn occurrence_high_water(&self) -> u64 {
        self.occurrence_high_water
    }

    /// Report whether the first placed component is automatically grounded at origin.
    ///
    /// # Example
    /// ```
    /// let d = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "F");
    /// assert!(d.ground_first_component());
    /// ```
    pub const fn ground_first_component(&self) -> bool {
        self.ground_first_component
    }

    /// Configure whether placing the first occurrence grounds it automatically.
    ///
    /// # Example
    /// ```
    /// let mut d = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "F");
    /// d.set_ground_first_component(false);
    /// assert!(!d.ground_first_component());
    /// ```
    pub fn set_ground_first_component(&mut self, value: bool) {
        self.ground_first_component = value;
        let options = &mut self.wire_state.options;
        options.place_and_ground_first_component_at_origin = value;
        self.touch();
    }

    /// The patterns of an old file; the codec keeps them.
    pub(crate) fn patterns(&self) -> &[AssemblyPatternRecipe] {
        &self.patterns
    }

    /// The constraints of an old file; the codec keeps them.
    pub(crate) fn relationships(&self) -> &[AssemblyRelationshipRecipe] {
        &self.relationships
    }

    /// The joints of an old file; the codec keeps them.
    pub(crate) fn joints(&self) -> &[AssemblyJointRecipe] {
        &self.joints
    }

    /// Return an immutable reference to the assembly parameter sheet.
    ///
    /// # Example
    /// ```
    /// let d = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "Pm");
    /// let _sheet = d.parameters();
    /// ```
    pub fn parameters(&self) -> &ParameterSheet {
        &self.parameters
    }

    /// Return a mutable reference to the assembly parameter sheet and mark the document dirty.
    ///
    /// # Example
    /// ```
    /// let mut d = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "Pm");
    /// let _sheet = d.parameters_mut();
    /// assert_eq!(d.generation(), 2);
    /// ```
    pub fn parameters_mut(&mut self) -> &mut ParameterSheet {
        self.touch();
        &mut self.parameters
    }

    /// Return the collection of assembly-level 2D sketches.
    ///
    /// # Example
    /// ```
    /// let d = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "Sk");
    /// assert!(d.sketches().sketches().is_empty());
    /// ```
    pub fn sketches(&self) -> &DocumentSketches {
        &self.sketches
    }

    pub(crate) const fn next_sketch_id(&self) -> u64 {
        self.next_sketch_id
    }

    /// Return an immutable reference to the document material and appearance assets.
    ///
    /// # Example
    /// ```
    /// let d = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "As");
    /// let _assets = d.assets();
    /// ```
    pub fn assets(&self) -> &DocumentAssets {
        &self.assets
    }

    /// Return a mutable reference to the document assets and mark the document dirty.
    ///
    /// # Example
    /// ```
    /// let mut d = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "As");
    /// let _assets = d.assets_mut();
    /// assert_eq!(d.generation(), 2);
    /// ```
    pub fn assets_mut(&mut self) -> &mut DocumentAssets {
        self.touch();
        &mut self.assets
    }

    /// Return the cached Express-mode display view, if present and still valid.
    ///
    /// # Example
    /// ```
    /// let d = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "Ex");
    /// assert!(d.express_view().is_none());
    /// ```
    pub fn express_view(&self) -> Option<&SavedAssemblyView> {
        self.package.express_view.as_ref()
    }

    pub(crate) fn preserved_package(&self) -> Option<&RawDocumentPackage> {
        self.package.preserved_package.as_ref()
    }

    /// Return the per-occurrence material/appearance override for `session_id`, if set.
    ///
    /// # Example
    /// ```
    /// let d = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "Ov");
    /// assert!(d.occurrence_asset_override(1).is_none());
    /// ```
    pub fn occurrence_asset_override(&self, session_id: u64) -> Option<&OccurrenceAssetOverride> {
        self.occurrence_assets.get(&session_id)
    }

    /// Return the map of all per-occurrence material/appearance overrides keyed by `session_id`.
    ///
    /// # Example
    /// ```
    /// let d = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "Ov");
    /// assert!(d.occurrence_asset_overrides().is_empty());
    /// ```
    pub fn occurrence_asset_overrides(&self) -> &BTreeMap<u64, OccurrenceAssetOverride> {
        &self.occurrence_assets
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

    pub(crate) fn touch_public(&mut self) {
        self.touch();
    }

    pub(crate) fn allocate_occurrence_id(&mut self) -> u64 {
        let id = self.next_occurrence_id();
        self.occurrence_high_water = self.occurrence_high_water.max(id);
        id
    }

    pub(crate) fn push_occurrence_recipe(
        &mut self,
        recipe: AssemblyOccurrenceRecipe,
    ) -> Result<(), DomainError> {
        crate::document_ops::require_placement(&recipe)?;
        self.occurrences.push(recipe);
        self.touch();
        Ok(())
    }

    pub(crate) fn with_occurrence_mut<R>(
        &mut self,
        session_id: u64,
        f: impl FnOnce(&mut AssemblyOccurrenceRecipe) -> R,
    ) -> Result<R, DomainError> {
        let row = self.find_occurrence_mut(session_id)?;
        Ok(f(row))
    }
    pub(crate) fn occurrences_and_wire_mut(
        &mut self,
    ) -> (
        &mut Vec<AssemblyOccurrenceRecipe>,
        &mut crate::document_ops::AssemblyWireState,
    ) {
        (&mut self.occurrences, &mut self.wire_state)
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
