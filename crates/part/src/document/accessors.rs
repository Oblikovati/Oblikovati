// SPDX-License-Identifier: GPL-2.0-only
//! Read-only accessors on [`PartDocument`].

use super::{PartDocument, PartFeatureGraph, default_guid_for_id};
use crate::{
    design_view::PartDesignViews, ipart_factory::IpartFactory, model_state::ModelStateMembers,
    origin_visibility::OriginVisibility, shape_generator::ShapeGeneratorStudy,
};
use oblikovati_assets::DocumentAssets;
use oblikovati_foundation::{DocumentGuid, NamedViews};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::DocumentSketches;
use std::collections::BTreeMap;

impl PartDocument {
    /// Return the persistent GUID identifying this part document.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(!doc.guid().to_string().is_empty());
    /// ```
    pub fn guid(&self) -> DocumentGuid {
        self.base
            .guid()
            .unwrap_or_else(|| default_guid_for_id(self.base.id()))
    }

    /// Borrow the part's parameter sheet (user and model parameters plus display units).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.parameters().units().working_scale() > 0.0);
    /// ```
    pub fn parameters(&self) -> &ParameterSheet {
        &self.parameters
    }

    /// Borrow the collection of 2D and 3D sketches authored on this part.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.sketches().sketches().is_empty());
    /// ```
    pub fn sketches(&self) -> &DocumentSketches {
        &self.sketches
    }

    /// Borrow the ordered parametric feature history graph.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.features().features().is_empty());
    /// ```
    pub fn features(&self) -> &PartFeatureGraph {
        &self.features
    }

    /// Borrow the material and appearance asset library owned by this part.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let _assets = doc.assets();
    /// ```
    pub fn assets(&self) -> &DocumentAssets {
        &self.extras.assets
    }

    /// Borrow the model-state member table owned by this part.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let _states = doc.model_states();
    /// ```
    pub fn model_states(&self) -> &ModelStateMembers {
        &self.extras.model_states
    }

    /// Borrow the part's design-view representation table.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let _views = doc.design_views();
    /// ```
    pub fn design_views(&self) -> &PartDesignViews {
        &self.extras.design_views
    }

    /// Update or clear the active design view's persisted section view.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.set_active_section_view(None).is_ok());
    /// ```
    pub fn set_active_section_view(
        &mut self,
        section: Option<crate::PartDesignViewSection>,
    ) -> Result<(), oblikovati_foundation::DomainError> {
        self.extras
            .design_views
            .set_active_section_view(section)
            .map_err(|expected| oblikovati_foundation::DomainError::Validation {
                subject: "part.design_views.section_view".into(),
                expected,
            })
    }

    /// Borrow origin plane, axis, and center-point visibility settings.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let _origin = doc.origin_visibility();
    /// ```
    pub fn origin_visibility(&self) -> &OriginVisibility {
        &self.extras.origin_visibility
    }

    /// The origin planes and axes that keep a constant size in the view; each other one follows the model.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.origin_fixed_sizes().is_empty());
    /// ```
    pub fn origin_fixed_sizes(&self) -> &std::collections::BTreeSet<crate::OriginItem> {
        &self.extras.origin_fixed_sizes
    }

    /// Borrow the authored iPart factory table if this document is an iPart factory.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.ipart_factory().is_none());
    /// ```
    pub fn ipart_factory(&self) -> Option<&IpartFactory> {
        self.extras.ipart_factory.as_ref()
    }

    /// Borrow the active shape-generator study if present.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.shape_generator_study().is_none());
    /// ```
    pub fn shape_generator_study(&self) -> Option<&ShapeGeneratorStudy> {
        self.extras.shape_generator.as_ref()
    }

    /// Borrow the saved named camera views on this part.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let _views = doc.named_views();
    /// ```
    pub fn named_views(&self) -> &NamedViews {
        &self.base.metadata().named_views
    }

    /// Borrow the map of reference-key hex strings to custom body display names.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.body_names().is_empty());
    /// ```
    pub fn body_names(&self) -> &BTreeMap<String, String> {
        &self.extras.body_names
    }

    /// Borrow the embedded thumbnail PNG bytes if present.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.preview_picture().is_none());
    /// ```
    pub fn preview_picture(&self) -> Option<&[u8]> {
        self.extras.preview_picture.as_deref()
    }

    /// Return the monotonically increasing mutation generation counter for this part.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.generation() >= 1);
    /// ```
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    /// The identity of the content. Two copies that changed apart can have one generation.
    pub(crate) const fn revision(&self) -> &std::sync::Arc<()> {
        &self.revision
    }
}
