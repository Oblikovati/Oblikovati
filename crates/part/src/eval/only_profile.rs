// SPDX-License-Identifier: GPL-2.0-only
//! The profile that a new feature takes without a click (#4405).

use super::evaluated::EvaluatedPart;
use crate::document::PartDocument;
use oblikovati_foundation::DomainError;

impl EvaluatedPart {
    /// The item of the closed profile when the visible sketches that no feature uses have exactly
    /// one together. With two or more the user must select, and thus there is no answer.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert_eq!(evaluated.only_profile(&part).unwrap(), None, "the part has no sketch");
    /// ```
    pub fn only_profile(&self, part: &PartDocument) -> Result<Option<String>, DomainError> {
        let mut found = None;
        for sketch in part.sketches().sketches() {
            let is_used = part
                .features()
                .sketch_consumers(sketch.id())
                .next()
                .is_some();
            if is_used || !sketch.visible() {
                continue;
            }
            let count = self.profile_count(part, sketch.id())?;
            if count > 1 || (count == 1 && found.is_some()) {
                return Ok(None);
            }
            if count == 1 {
                found = Some(format!("sketch:{}/profile/0", sketch.id().0));
            }
        }
        Ok(found)
    }
}

#[cfg(test)]
#[path = "only_profile_tests.rs"]
mod tests;
