// SPDX-License-Identifier: GPL-2.0-only
//! The subdivision bodies that Subdiv Check Model examines (#4405).

use crate::{PartDocument, eval::EvaluatedPart};
use std::collections::BTreeSet;

impl EvaluatedPart {
    /// The features whose subdivision bodies the view of `part` shows. With `picked` only these of
    /// them stay. The window and a request use the same bodies.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.checked_cage_forms(&part, None).is_empty());
    /// ```
    pub fn checked_cage_forms(&self, part: &PartDocument, picked: Option<&[u64]>) -> Vec<u64> {
        let mut forms = part.shown_forms();
        if forms.is_empty() {
            return forms;
        }
        let shown = self.shown_body_slots(part).into_iter();
        let shown: BTreeSet<u64> = shown.map(|(feature, _)| feature.0).collect();
        let is_wanted = |form: &u64| picked.is_none_or(|picked| picked.contains(form));
        forms.retain(|form| shown.contains(form) && is_wanted(form));
        forms
    }
}
