// SPDX-License-Identifier: GPL-2.0-only
//! The pivots of the live objects, and the places that Center Pivot gives to them (#4405).
mod center;
mod request;
#[cfg(test)]
mod request_tests;
#[cfg(test)]
mod tests;

pub(crate) use request::set_object_transforms;

/// The public form: the places of the rotate pivot, of the scale pivot and of the handle.
type Places = [[f64; 3]; 3];

use crate::{
    document::{PartDocument, object_pivots::ObjectPivots},
    eval::EvaluatedPart,
    feature::FeatureId,
    features::wire_helpers::wire_err,
};
use oblikovati_foundation::DomainError;

/// The feature of a body, and the number of its output.
type Slot = (FeatureId, u32);

impl EvaluatedPart {
    /// The places in cm of the rotate pivot, the scale pivot and the handle of the body number
    /// `body`, as the body is now. An object without pivots of its own has them at its origin.
    ///
    /// # Example
    /// ```ignore
    /// let [rotate, scale, handle] = evaluated.object_pivots(&doc, 0)?;
    /// ```
    pub fn object_pivots(&self, doc: &PartDocument, body: usize) -> Result<Places, DomainError> {
        let pivots = self.slot_pivots(doc, self.slot_of(body)?);
        Ok([pivots.rotate, pivots.scale, pivots.handle])
    }

    pub(crate) fn slot_pivots(&self, doc: &PartDocument, slot: Slot) -> ObjectPivots {
        let placement = self.evaluation().body_placement(slot);
        let own = self.local_pivots(doc, slot);
        own.map(|place| placement.placed(place))
    }

    /// The pivots in the axes of the object. A feature that changed the object keeps them, thus the
    /// newest feature of the object that has pivots gives them.
    pub(crate) fn local_pivots(&self, doc: &PartDocument, slot: Slot) -> ObjectPivots {
        let features = doc.features().features().iter().rev().map(|it| it.id());
        let mut stored = features.filter_map(|id| Some((id, doc.stored_object_pivots(id)?)));
        let found = stored.find(|(id, _)| self.evaluation().body_came_from(slot, *id));
        found.map(|(_, pivots)| pivots).unwrap_or_default()
    }

    /// The body that the feature `source` made, after the features that changed it.
    pub(crate) fn slot_from(&self, source: FeatureId) -> Option<Slot> {
        let mut slots = self.evaluation().ordered_body_slots().map(|(slot, _)| slot);
        slots.find(|slot| self.evaluation().body_came_from(*slot, source))
    }

    fn slot_of(&self, body: usize) -> Result<Slot, DomainError> {
        let slots: Vec<_> = self.evaluation().ordered_body_slots().collect();
        let found = slots.get(body).map(|(slot, _)| *slot);
        let bodies = format!("one of {} bodies", slots.len());
        found.ok_or_else(|| wire_err(format!("body {body}"), bodies))
    }
}

impl PartDocument {
    /// Move pivots of the body number `body` to `place`, a place in the part in cm. `moves` tells
    /// whether the rotate pivot, the scale pivot and the handle go there. The geometry stays.
    ///
    /// # Example
    /// ```ignore
    /// doc.move_object_pivots(&evaluated, [true, false, true], (0, [1.0, 1.0, 0.0]))?;
    /// ```
    pub fn move_object_pivots(
        &mut self,
        evaluated: &EvaluatedPart,
        moves: [bool; 3],
        (body, place): (usize, [f64; 3]),
    ) -> Result<(), DomainError> {
        let mut places = evaluated.object_pivots(self, body)?;
        for (at, _) in places.iter_mut().zip(moves).filter(|(_, moves)| *moves) {
            *at = place;
        }
        self.place_object_pivots(evaluated, body, places)
    }

    /// Give the body number `body` its rotate pivot, its scale pivot and its handle, as places in
    /// the part in cm. The geometry stays.
    ///
    /// # Example
    /// ```ignore
    /// doc.place_object_pivots(&evaluated, 0, [[1.0, 1.0, 0.0]; 3])?;
    /// ```
    pub fn place_object_pivots(
        &mut self,
        evaluated: &EvaluatedPart,
        body: usize,
        [rotate, scale, handle]: Places,
    ) -> Result<(), DomainError> {
        let pivots = ObjectPivots {
            rotate,
            scale,
            handle,
        };
        if !pivots.is_finite() {
            return Err(wire_err(format!("{pivots:?}"), "finite coordinates"));
        }
        let slot = evaluated.slot_of(body)?;
        let placement = evaluated.evaluation().body_placement(slot);
        let own = pivots.map(|place| placement.unplaced(place));
        self.store_object_pivots(slot.0, own);
        Ok(())
    }
}
