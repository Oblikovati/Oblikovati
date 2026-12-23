// SPDX-License-Identifier: GPL-2.0-only
//! Occurrence, sketch, relationship, pattern, and joint mutation methods on [`AssemblyDocument`].

use super::{AssemblyDocument, OccurrenceAssetOverride, new_occurrence_recipe};
use crate::{
    assembly::{AssemblyOccurrenceRecipe, AssemblyRelationshipRecipe},
    assembly_joint::AssemblyJointRecipe,
    assembly_pattern::AssemblyPatternRecipe,
    document_ops::{doc_err, normalize_transform, require_placement},
    express::SavedAssemblyView,
};
use oblikovati_foundation::{Document, DomainError};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::{DocumentSketchId, DocumentSketches, Sketch2D, SketchPlane};

impl AssemblyDocument {
    /// Place a new component occurrence and return its assigned unique `session_id`.
    ///
    /// # Example
    /// ```
    /// let mut doc = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let id = doc.place_occurrence("Part1:1", "part1.opd", oblikovati_assembly::identity_transform()).unwrap();
    /// assert_eq!(id, 1);
    /// ```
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
        require_placement(&row)?;
        self.occurrences.push(row);
        self.occurrence_high_water = self.occurrence_high_water.max(id);
        self.express_view = None;
        self.touch();
        Ok(id)
    }

    /// Place another occurrence reusing an existing component definition reference.
    ///
    /// # Example
    /// ```
    /// let mut doc = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let a = doc.place_occurrence("P:1", "p.opd", oblikovati_assembly::identity_transform()).unwrap();
    /// let b = doc.place_by_definition(a, "P:2", oblikovati_assembly::identity_transform()).unwrap();
    /// assert_eq!(doc.find_occurrence(b).unwrap().component, "p.opd");
    /// ```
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
    ///
    /// # Example
    /// ```
    /// let mut doc = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let id = doc.place_occurrence("P:1", "p.opd", oblikovati_assembly::identity_transform()).unwrap();
    /// assert_eq!(doc.remove_occurrence(id).unwrap().session_id, id);
    /// ```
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
    ///
    /// # Example
    /// ```
    /// let mut doc = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let id = doc.place_occurrence("P:1", "old.opd", oblikovati_assembly::identity_transform()).unwrap();
    /// doc.replace_occurrence(id, "new.opd").unwrap();
    /// assert_eq!(doc.find_occurrence(id).unwrap().component, "new.opd");
    /// ```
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
    ///
    /// # Example
    /// ```
    /// let mut doc = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let id = doc.place_occurrence("P:1", "p.opd", oblikovati_assembly::identity_transform()).unwrap();
    /// doc.set_occurrence_suppressed(id, true).unwrap();
    /// assert!(doc.find_occurrence(id).unwrap().suppressed);
    /// ```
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
    ///
    /// # Example
    /// ```
    /// let mut doc = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let id = doc.place_occurrence("P:1", "p.opd", oblikovati_assembly::identity_transform()).unwrap();
    /// doc.set_occurrence_grounded(id, false).unwrap();
    /// assert!(!doc.find_occurrence(id).unwrap().grounded);
    /// ```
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
    ///
    /// # Example
    /// ```
    /// let mut doc = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let id = doc.place_occurrence("P:1", "p.opd", oblikovati_assembly::identity_transform()).unwrap();
    /// doc.set_occurrence_transform(id, oblikovati_assembly::identity_transform()).unwrap();
    /// ```
    pub fn set_occurrence_transform(
        &mut self,
        session_id: u64,
        transform: Vec<f64>,
    ) -> Result<(), DomainError> {
        let mut candidate = self.find_occurrence(session_id)?.clone();
        candidate.transform = transform;
        require_placement(&candidate)?;
        *self.find_occurrence_mut(session_id)? = candidate;
        self.express_view = None;
        self.touch();
        Ok(())
    }

    /// Set a material and/or appearance override on a specific occurrence.
    ///
    /// # Example
    /// ```
    /// let mut doc = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let id = doc.place_occurrence("P:1", "p.opd", oblikovati_assembly::identity_transform()).unwrap();
    /// let ov = oblikovati_assembly::OccurrenceAssetOverride { material_id: Some("steel".into()), appearance_id: None };
    /// doc.set_occurrence_asset_override(id, ov).unwrap();
    /// assert!(doc.occurrence_asset_override(id).is_some());
    /// ```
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
    ///
    /// # Example
    /// ```
    /// let mut doc = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// doc.set_express_view(None).unwrap();
    /// assert!(doc.express_view().is_none());
    /// ```
    pub fn set_express_view(&mut self, view: Option<SavedAssemblyView>) -> Result<(), DomainError> {
        if let Some(ref v) = view {
            v.validate_content()?;
        }
        self.express_view = view;
        self.touch();
        Ok(())
    }

    /// Add an assembly-level sketch on a datum plane.
    ///
    /// # Example
    /// ```no_run
    /// # fn demo(doc: &mut oblikovati_assembly::AssemblyDocument, plane: oblikovati_sketch::SketchPlane, sk: oblikovati_sketch::Sketch2D) {
    /// let _id = doc.add_sketch("Sketch1", plane, sk).unwrap();
    /// # }
    /// ```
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

    /// The sketches with the parameters that drive them, and the highest identity in use.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let doc = oblikovati_assembly::AssemblyDocument::new(DocumentId::new(1).unwrap(), "A");
    /// let (sketches, _parameters, _last_id) = doc.lend_sketches();
    /// assert!(sketches.sketches().is_empty());
    /// ```
    pub fn lend_sketches(&self) -> (DocumentSketches, ParameterSheet, u64) {
        let own = [
            self.base().reservations().high_water(),
            self.next_sketch_id.saturating_sub(1),
        ];
        let entities = self.sketches.entity_ids().into_iter();
        let used = entities.chain(self.sketches.sketch_ids()).chain(own);
        let last = used.chain(self.parameters.ids().iter().copied()).max();
        (
            self.sketches.clone(),
            self.parameters.clone(),
            last.unwrap_or_default(),
        )
    }

    /// Take the sketches, the parameters, and the highest identity of [`Self::lend_sketches`] back
    /// after an edit.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let mut doc = oblikovati_assembly::AssemblyDocument::new(DocumentId::new(1).unwrap(), "A");
    /// let lent = doc.lend_sketches();
    /// doc.return_sketches(lent);
    /// assert!(doc.sketches().sketches().is_empty());
    /// ```
    pub fn return_sketches(
        &mut self,
        (sketches, parameters, last_id): (DocumentSketches, ParameterSheet, u64),
    ) {
        self.sketches = sketches;
        self.parameters = parameters;
        self.next_sketch_id = last_id.saturating_add(1);
        self.base_mut().reservations_mut().reserve_through(last_id);
        self.touch();
    }

    /// Append an authored assembly relationship constraint.
    ///
    /// # Example
    /// ```no_run
    /// # fn demo(doc: &mut oblikovati_assembly::AssemblyDocument, rel: oblikovati_assembly::AssemblyRelationshipRecipe) {
    /// doc.add_relationship(rel);
    /// # }
    /// ```
    pub fn add_relationship(&mut self, relationship: AssemblyRelationshipRecipe) {
        self.relationships.push(relationship);
        self.touch();
    }

    /// Append an authored assembly occurrence pattern.
    ///
    /// # Example
    /// ```no_run
    /// # fn demo(doc: &mut oblikovati_assembly::AssemblyDocument, pat: oblikovati_assembly::AssemblyPatternRecipe) {
    /// doc.add_pattern(pat);
    /// # }
    /// ```
    pub fn add_pattern(&mut self, pattern: AssemblyPatternRecipe) {
        self.patterns.push(pattern);
        self.touch();
    }

    /// Append an authored assembly joint.
    ///
    /// # Example
    /// ```no_run
    /// # fn demo(doc: &mut oblikovati_assembly::AssemblyDocument, joint: oblikovati_assembly::AssemblyJointRecipe) {
    /// doc.add_joint(joint);
    /// # }
    /// ```
    pub fn add_joint(&mut self, joint: AssemblyJointRecipe) {
        self.joints.push(joint);
        self.touch();
    }

    /// Look up one occurrence by `session_id`.
    ///
    /// # Example
    /// ```
    /// let mut doc = oblikovati_assembly::AssemblyDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "A");
    /// let id = doc.place_occurrence("P:1", "p.opd", oblikovati_assembly::identity_transform()).unwrap();
    /// assert_eq!(doc.find_occurrence(id).unwrap().name, "P:1");
    /// ```
    pub fn find_occurrence(
        &self,
        session_id: u64,
    ) -> Result<&AssemblyOccurrenceRecipe, DomainError> {
        let idx = self.occurrence_index(session_id)?;
        Ok(&self.occurrences[idx])
    }
}
