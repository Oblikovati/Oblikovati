// SPDX-License-Identifier: GPL-2.0-only
//! Copy surfaces and curves of a part to a clipboard, and paste them into a part.
use super::{KIND_OBJECT_COPY, names::CopyNames, source::ObjectSource};
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    feature::FeatureId,
    features::{wire_helpers::wire_err, wire_surfacing_refs::locate_surface_slot},
    surfacing::object_placement::ObjectPlacement,
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;
use oblikovati_foundation::{Document, DomainError};

const LABEL: &str = "copy";

impl PartDocument {
    /// A part with only copies of the objects with these reference keys, for a paste. A later change
    /// of this part does not change them. `part` is this part, evaluated.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let part = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// assert!(doc.copied_objects(&part, &["00".into()]).is_err(), "the part has no bodies");
    /// ```
    pub fn copied_objects(
        &self,
        part: &EvaluatedPart,
        body_keys: &[String],
    ) -> Result<Self, DomainError> {
        let mut copied = Self::new(self.base().id(), "Clipboard");
        let mut names = CopyNames::default();
        for body_key in body_keys {
            let selector = SurfacingEntityRef {
                reference_key: body_key.clone(),
                ..Default::default()
            };
            let source = ObjectSource::of((self, part), &selector, LABEL)?;
            let place = ObjectPlacement::default();
            let (_, definition) = source.copy(self, KIND_OBJECT_COPY, place)?;
            let name = names.first_or_next(&source_name((self, part), &selector)?);
            copied.append_feature(&name, definition)?;
        }
        Ok(copied)
    }

    /// Add the objects of `copied` at the place of their sources, each with a name of its own.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let empty = doc.clone();
    /// assert!(doc.paste_objects(&empty).unwrap().is_empty());
    /// ```
    pub fn paste_objects(&mut self, copied: &Self) -> Result<Vec<FeatureId>, DomainError> {
        let mut names = CopyNames::of(self);
        let pasted = copied.features().features().iter().map(|object| {
            let name = names.next(object.name());
            self.append_feature(&name, object.definition().clone())
        });
        pasted.collect()
    }
}

/// The name of the feature that has the selected body.
pub(super) fn source_name(
    (doc, part): (&PartDocument, &EvaluatedPart),
    selector: &SurfacingEntityRef,
) -> Result<String, DomainError> {
    let (feature, _, _) = locate_surface_slot(doc, part, selector, LABEL)?;
    let feature = doc.features().get(feature);
    let feature = feature.map_err(|cause| wire_err(LABEL, cause))?;
    Ok(feature.name().to_owned())
}
