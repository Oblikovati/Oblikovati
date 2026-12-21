// SPDX-License-Identifier: GPL-2.0-only
//! Work-plane normal flip, construction-surface metadata, and symmetry modeling state on
//! [`PartDocument`] (#4248, #4249).

use super::PartDocument;
use crate::feature::FeatureId;
use oblikovati_api::wire::SymmetryState;
use oblikovati_foundation::DomainError;

impl PartDocument {
    /// Flip the authored normal direction of a placed work plane and bump document generation.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::{PartDocument, feature::FeatureId};
    /// fn flip(doc: &mut PartDocument, id: FeatureId) {
    ///     let _ = doc.flip_work_plane_normal(id);
    /// }
    /// ```
    pub fn flip_work_plane_normal(&mut self, id: FeatureId) -> Result<(), DomainError> {
        self.features
            .flip_plane_normal(id)
            .map_err(|e| DomainError::Validation {
                subject: format!("work plane {}", id.0),
                expected: e.to_string(),
            })?;
        self.bump_generation();
        Ok(())
    }

    /// Look up the authored display name override for a body/work-surface reference key.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.body_name("deadbeef").is_none());
    /// ```
    pub fn body_name(&self, key: &str) -> Option<&str> {
        self.extras.body_names.get(key).map(String::as_str)
    }

    /// Return whether a work surface identified by `key` is visible (defaults to `true`).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.work_surface_visible("srf0"));
    /// ```
    pub fn work_surface_visible(&self, key: &str) -> bool {
        self.extras
            .surface_visibility
            .get(key)
            .copied()
            .unwrap_or(true)
    }

    /// Set visibility of a work surface identified by `key` and bump document generation.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// doc.set_work_surface_visible("srf0", false);
    /// assert!(!doc.work_surface_visible("srf0"));
    /// ```
    pub fn set_work_surface_visible(&mut self, key: impl Into<String>, visible: bool) {
        self.extras.surface_visibility.insert(key.into(), visible);
        self.bump_generation();
    }

    /// Read the active Work-Plane-bound symmetric modeling state (defaulting to disabled XZ G1).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(!doc.symmetry_state().enabled);
    /// ```
    pub fn symmetry_state(&self) -> SymmetryState {
        self.extras
            .symmetry_state
            .clone()
            .unwrap_or_else(default_symmetry_state)
    }

    /// Update the active Work-Plane-bound symmetric modeling state and bump document generation.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let mut state = doc.symmetry_state();
    /// state.enabled = true;
    /// doc.set_symmetry_state(state);
    /// assert!(doc.symmetry_state().enabled);
    /// ```
    pub fn set_symmetry_state(&mut self, state: SymmetryState) {
        self.extras.symmetry_state = Some(state);
        self.bump_generation();
    }

    /// Read the active diagnostic shading configuration (defaults to `"off"`).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert_eq!(doc.diagnostic_shading().mode, "off");
    /// ```
    pub fn diagnostic_shading(&self) -> oblikovati_api::wire::DiagnosticShadingArgs {
        self.extras.diagnostic_shading.clone().unwrap_or_else(|| {
            oblikovati_api::wire::DiagnosticShadingArgs {
                mode: "off".into(),
                ..Default::default()
            }
        })
    }

    /// Update the active diagnostic shading configuration and bump document generation.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let mut cfg = doc.diagnostic_shading();
    /// cfg.mode = "zebra".into();
    /// doc.set_diagnostic_shading(cfg);
    /// assert_eq!(doc.diagnostic_shading().mode, "zebra");
    /// ```
    pub fn set_diagnostic_shading(&mut self, args: oblikovati_api::wire::DiagnosticShadingArgs) {
        self.extras.diagnostic_shading = Some(args);
        self.bump_generation();
    }

    /// Read all Model Browser body collections / studio layers on this part.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.collections().is_empty());
    /// ```
    pub fn collections(&self) -> &[oblikovati_api::wire::BodyCollectionInfo] {
        &self.extras.collections
    }

    /// Allocate the next unique collection id (`c1`, `c2`, ...).
    pub(crate) fn allocate_collection_id(&mut self) -> String {
        self.extras.next_collection_id += 1;
        format!("c{}", self.extras.next_collection_id)
    }

    /// Mutably borrow the Model Browser collections list and bump document generation.
    pub(crate) fn mutate_collections<R>(
        &mut self,
        f: impl FnOnce(&mut Vec<oblikovati_api::wire::BodyCollectionInfo>) -> R,
    ) -> R {
        let out = f(&mut self.extras.collections);
        self.bump_generation();
        out
    }

    /// Return whether a solid or surface body identified by `key` is visible (defaults to `true`).
    pub(crate) fn body_visible(&self, key: &str) -> bool {
        self.extras
            .body_visibility
            .get(key)
            .copied()
            .unwrap_or(true)
    }

    /// Set visibility of a solid or surface body identified by `key` and bump document generation.
    pub(crate) fn set_body_visible(&mut self, key: impl Into<String>, visible: bool) {
        let k = key.into();
        self.extras.body_visibility.insert(k.clone(), visible);
        self.extras.surface_visibility.insert(k, visible);
        self.bump_generation();
    }

    /// Look up persisted control-cage edits for a Freeform feature ID.
    pub(crate) fn freeform_cage(&self, feature_id: u64) -> Option<&super::FreeformCageEdits> {
        self.extras.freeform_cages.get(&feature_id)
    }

    /// Mutate persisted control-cage edits for a Freeform feature ID and bump document generation.
    pub(crate) fn mutate_freeform_cage<R>(
        &mut self,
        feature_id: u64,
        f: impl FnOnce(&mut super::FreeformCageEdits) -> R,
    ) -> R {
        let out = f(self.extras.freeform_cages.entry(feature_id).or_default());
        self.bump_generation();
        out
    }
}

fn default_symmetry_state() -> SymmetryState {
    SymmetryState {
        enabled: false,
        work_plane_ref: "origin/plane/xz".into(),
        target_body_keys: None,
        collection_id: String::new(),
        centerline_continuity: "g1".into(),
        show_zebra: false,
    }
}
