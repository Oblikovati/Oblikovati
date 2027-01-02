// SPDX-License-Identifier: GPL-2.0-only
//! The name of a work feature, and whether the view shows it (#4430).

use super::{PartDocument, validation_err};
use crate::feature::FeatureId;
use oblikovati_foundation::DomainError;

impl PartDocument {
    /// Show the name of a work plane, a work axis, or a work point in the view, or hide it.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_foundation::DatumFeatureId as FeatureId;
    /// use oblikovati_part::PartDocument;
    /// fn show(doc: &mut PartDocument, id: FeatureId) {
    ///     let _ = doc.set_datum_name_shown(id, true);
    /// }
    /// ```
    pub fn set_datum_name_shown(&mut self, id: FeatureId, shown: bool) -> Result<(), DomainError> {
        self.features
            .set_shows_name(id, shown)
            .map_err(|cause| validation_err("name of a work feature in the view", cause))?;
        self.bump_generation();
        Ok(())
    }

    /// Refuse the name of a new feature that another feature has.
    pub(crate) fn require_new_feature_name(&self, name: &str) -> Result<(), DomainError> {
        let mut features = self.features.features().iter();
        match features.find(|feature| feature.name() == name) {
            Some(_) => Err(validation_err(
                format!("new feature name {name:?}"),
                "a name unique within the part",
            )),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
#[path = "datum_names_tests.rs"]
mod tests;
