// SPDX-License-Identifier: GPL-2.0-only
//! The name that a request gives to a new work feature, and whether the view shows it (#4430).

use super::wire_index::WorkList;
use crate::{
    document::PartDocument,
    feature::{FeatureId, part::PartFeatureDefinition},
};
use oblikovati_foundation::DomainError;

/// The label of a new work feature. The default has the next number and no text in the view.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct DatumLabel<'a> {
    pub(super) name: &'a str,
    pub(super) shows_name: bool,
    /// None keeps the default, which is visible.
    pub(super) visible: Option<bool>,
}

impl DatumLabel<'_> {
    /// Add `definition` to the part. A name that is in use is refused before the part changes.
    ///
    /// # Example
    /// `let (id, name) = label.append(doc, WorkList::Points, definition)?;`
    pub(super) fn append(
        self,
        doc: &mut PartDocument,
        list: WorkList,
        definition: PartFeatureDefinition,
    ) -> Result<(FeatureId, String), DomainError> {
        let name = match self.name.trim() {
            "" => list.next_name(doc),
            name => name.to_owned(),
        };
        doc.require_new_feature_name(&name)?;
        let id = doc.append_feature(&name, definition)?;
        if self.shows_name {
            doc.set_datum_name_shown(id, true)?;
        }
        if let Some(visible) = self.visible {
            doc.set_datum_visible(id, visible)?;
        }
        Ok((id, name))
    }
}

#[cfg(test)]
#[path = "new_datum_tests.rs"]
mod tests;
