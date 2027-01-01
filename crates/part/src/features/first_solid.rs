// SPDX-License-Identifier: GPL-2.0-only
//! The operation that a panel starts with: the first material of a part is a new solid, and later
//! material joins it (#4405).
use super::{PartFeatureSlice, field::NEW_SOLID};
use crate::eval::EvaluatedPart;

const JOIN: &str = "Join";

impl PartFeatureSlice {
    /// The operation that the panel of `command` starts with in this part, or nothing when the
    /// command makes no material. Join needs a solid, thus it is not the first choice without one.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService, PartFeatureSlice};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let part = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// let operation = PartFeatureSlice::first_operation("Modify.ThickenOffset", &part);
    /// assert_eq!(operation, Some("New Solid"));
    /// ```
    #[must_use]
    pub fn first_operation(command: &str, part: &EvaluatedPart) -> Option<&'static str> {
        let makes_material = [
            super::extrude::COMMAND,
            super::thicken_offset::COMMAND,
            "Create.Revolve",
            "Create.Sweep",
        ];
        let operation = if part.has_solid() { JOIN } else { NEW_SOLID };
        makes_material.contains(&command).then_some(operation)
    }

    /// The operation after Apply when the panel stays open. The panel that made the first solid
    /// then joins the next material to it. With more solids, New Solid is a choice of the user.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService, PartFeatureSlice};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let part = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// assert_eq!(PartFeatureSlice::next_operation("Create.Extrude", &part), None);
    /// ```
    #[must_use]
    pub fn next_operation(command: &str, part: &EvaluatedPart) -> Option<&'static str> {
        let bodies = part.evaluation().ordered_bodies();
        let is_first = bodies.filter(|body| !body.is_surface()).count() == 1;
        Self::first_operation(command, part).filter(|_| is_first)
    }
}

#[cfg(test)]
#[path = "first_solid_tests.rs"]
mod tests;
