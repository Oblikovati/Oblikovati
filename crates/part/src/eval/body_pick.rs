// SPDX-License-Identifier: GPL-2.0-only
//! Which body the user clicked: the nearest face tells it, and a curve has only its edge.

use super::{
    evaluated::{EvaluatedPart, eval_err},
    item_pick::{EdgeHit, Sight},
};
use crate::kernel::NamedSolid;
use oblikovati_foundation::DomainError;

impl EvaluatedPart {
    pub(super) fn body_item(&self, sight: &Sight<'_>) -> Result<Option<String>, DomainError> {
        let index = match self.nearest_pick(sight.part, sight.line, sight.spans)? {
            Some(pick) => {
                let is_picked = |body: &NamedSolid| {
                    let key = body.body_reference_key(self.scope(), self.document_guid());
                    key.is_ok_and(|key| key.to_vec() == pick.body_key)
                };
                self.evaluation().ordered_bodies().position(is_picked)
            }
            None => self.curve_body_at(sight)?,
        };
        Ok(index.map(|index| format!("body/{index}")))
    }

    /// The position of the nearest curve beside the faces. A click in the middle of a face with a
    /// curve on it is for the surface.
    fn curve_body_at(&self, sight: &Sight<'_>) -> Result<Option<usize>, DomainError> {
        let widest = self.widest_pick_radius(sight)?;
        let mut nearest: Option<(f64, EdgeHit)> = None;
        let mut found = None;
        for (index, body) in self.evaluation().ordered_bodies().enumerate() {
            if !self.is_shown(sight.part, body) || !self.is_curve(body)? {
                continue;
            }
            let before = nearest.as_ref().map(|(distance, _)| *distance);
            self.collect_body_edge_hits(body, sight, widest, &mut nearest)?;
            if nearest.as_ref().map(|(distance, _)| *distance) != before {
                found = Some(index);
            }
        }
        Ok(found)
    }

    fn is_curve(&self, body: &NamedSolid) -> Result<bool, DomainError> {
        let faces = body.face_reference_keys(self.scope(), self.document_guid());
        let faces = faces.map_err(|cause| eval_err("pick_body", cause))?;
        Ok(faces.is_empty())
    }
}
