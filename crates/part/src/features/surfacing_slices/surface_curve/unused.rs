// SPDX-License-Identifier: GPL-2.0-only
//! The curves on a surface and the appearances that nothing uses: Clean Up deletes them (#4405).
use crate::{
    document::PartDocument, feature::FeatureId,
    features::wire_lifecycle::collect_downstream_dependents,
};

impl PartDocument {
    /// The curves on a surface that no feature and no sketch reads, in the sequence of the browser.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.unused_surface_curves().is_empty());
    /// ```
    pub fn unused_surface_curves(&self) -> Vec<FeatureId> {
        let features = self.features().features().iter();
        let curves = features.filter(|it| super::curve_shape(it.definition()).is_some());
        let is_unused = |id: &FeatureId| {
            let (features, sketches) = collect_downstream_dependents(self, *id);
            features.is_empty() && sketches.is_empty()
        };
        curves.map(|it| it.id()).filter(is_unused).collect()
    }

    /// The IDs of the appearances of the document that nothing has.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.unused_appearances().is_empty());
    /// ```
    pub fn unused_appearances(&self) -> Vec<String> {
        let assets = self.assets();
        let ids = assets.appearances().ordered().map(|it| it.info().id);
        ids.filter(|id| assets.appearance_usage(id).is_unused())
            .collect()
    }

    /// What the locators follow, such as `edge:<key>` or `plane/6`, without the place on it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.locator_items().is_empty());
    /// ```
    pub fn locator_items(&self) -> Vec<String> {
        let anchors = self.extras.locators.iter().flat_map(|it| &it.anchors);
        let items = anchors.map(|anchor| {
            let text = anchor.to_string();
            text.split('@').next().unwrap_or_default().to_owned()
        });
        items.collect()
    }
}
