// SPDX-License-Identifier: GPL-2.0-only
//! The curves that do not show their blend points. The document keeps them (#4405).

use super::{BlendCurves, refused};
use crate::document::PartDocument;
use oblikovati_foundation::DomainError;
use std::collections::BTreeSet;

impl PartDocument {
    /// Hide the blend points of the curve `feature`, or show them when they are hidden. The result is
    /// true when they show.
    ///
    /// # Example
    /// `let is_shown = part.toggle_blend_points(7)?;`
    pub fn toggle_blend_points(&mut self, feature: u64) -> Result<bool, DomainError> {
        if self.blend_points(feature)?.is_none() {
            let cause = format!("expected a curve through points, got the feature {feature}");
            return Err(refused(&cause));
        }
        let hidden = &mut self.extras.hidden_blend_points;
        let is_shown = hidden.remove(&feature);
        if !is_shown {
            hidden.insert(feature);
        }
        self.bump_generation();
        Ok(is_shown)
    }

    /// The curves among `shown` that show their blend points.
    ///
    /// # Example
    /// `let curves = part.shown_blend_curves(&[7, 9].into())?;`
    pub fn shown_blend_curves(&self, shown: &BTreeSet<u64>) -> Result<BlendCurves, DomainError> {
        let hidden = &self.extras.hidden_blend_points;
        self.blend_curves(&shown.difference(hidden).copied().collect())
    }

    /// The hidden ones for the file, without the curves that the user deleted.
    pub(crate) fn saved_hidden_blend_points(&self) -> BTreeSet<u64> {
        let hidden = &self.extras.hidden_blend_points;
        let features = self.features().features().iter().map(|it| it.id().0);
        features.filter(|id| hidden.contains(id)).collect()
    }
}

#[cfg(test)]
#[path = "hidden_tests.rs"]
mod tests;
