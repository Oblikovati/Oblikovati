// SPDX-License-Identifier: GPL-2.0-only
//! The other Parts that the Derived Part features of a `PartDocument` read.

use super::PartDocument;
use crate::{eval_source::PartEvalSnapshot, feature::part::PartFeatureDefinition};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// The evaluation inputs of each source Part by its path in the recipe.
///
/// It is behind an `Arc` because the evaluation keeps the one of its checkpoints: the recipe of a
/// feature does not change when its source changes, so only the identity shows that (#4308).
pub(crate) type DerivedSources = BTreeMap<String, PartEvalSnapshot>;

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
        let sources = Arc::make_mut(&mut self.derived_sources);
        sources.insert(path.into(), source.to_eval_snapshot());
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
}
