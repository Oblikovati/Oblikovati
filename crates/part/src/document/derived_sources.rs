// SPDX-License-Identifier: GPL-2.0-only
//! The other Parts that the Derived Part features of a `PartDocument` read.

use super::PartDocument;
use crate::{eval_source::PartEvalSnapshot, feature::part::PartFeatureDefinition};
use oblikovati_foundation::{DatumFeatureId, DocumentGuid};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// The source Parts by their path in the recipe.
///
/// It is behind an `Arc` because the evaluation keeps the one of its checkpoints: the recipe of a
/// feature does not change when its source changes, so only the identity shows that (#4308).
pub(crate) type DerivedSources = BTreeMap<String, DerivedSource>;

/// What the evaluation of a source Part needs.
#[derive(Clone, Debug)]
pub(crate) struct DerivedSource {
    /// The reference keys in the features of the source have this identity. With another one, each
    /// feature that selects a body, a face, or an edge fails (#4424).
    pub(crate) document: DocumentGuid,
    pub(crate) snapshot: PartEvalSnapshot,
    /// The reference keys of the solids that the source does not export.
    pub(crate) withheld: BTreeSet<String>,
    /// The sources of the source, because it can be a derived part too.
    pub(crate) sources: Arc<DerivedSources>,
}

impl PartDocument {
    /// Attach a named source Part document for Derived Part feature evaluation.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::PartDocument;
    /// fn register(doc: &mut PartDocument, base: &PartDocument) {
    ///     doc.register_derived_source("base.ipt", base);
    /// }
    /// ```
    pub fn register_derived_source(&mut self, path: impl Into<String>, source: &PartDocument) {
        let loaded = DerivedSource {
            document: source.guid(),
            snapshot: source.to_eval_snapshot(),
            withheld: source.withheld_solids(),
            sources: Arc::clone(&source.derived_sources),
        };
        let path = path.into();
        self.note_replaced_forms_of(&path, source);
        Arc::make_mut(&mut self.derived_sources).insert(path, loaded);
        self.bump_generation();
    }

    /// The path of the source file of each Derived Part feature, without duplicates.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(part.derived_source_paths().is_empty());
    /// ```
    pub fn derived_source_paths(&self) -> Vec<String> {
        let features = self.features().features().iter();
        let paths = features.filter_map(|feature| match feature.definition() {
            PartFeatureDefinition::DerivedPart(derived) => Some(derived.source_path().to_owned()),
            _ => None,
        });
        paths.collect::<BTreeSet<_>>().into_iter().collect()
    }

    /// The Derived Part features that keep a link, each with the path of its source file.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(part.derived_links().is_empty());
    /// ```
    pub fn derived_links(&self) -> BTreeMap<DatumFeatureId, String> {
        let features = self.features().features().iter();
        let links = features.filter_map(|feature| match feature.definition() {
            PartFeatureDefinition::DerivedPart(derived) if derived.linked() => {
                Some((feature.id(), derived.source_path().to_owned()))
            }
            _ => None,
        });
        links.collect()
    }
}
