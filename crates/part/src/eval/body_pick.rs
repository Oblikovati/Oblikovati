// SPDX-License-Identifier: GPL-2.0-only
//! Which body the user clicked: the nearest face tells it, and a curve has only its edge.

use super::{
    evaluated::{EvaluatedPart, eval_err},
    item_pick::{NearestEdge, Sight},
};
use crate::kernel::NamedSolid;
use oblikovati_foundation::DomainError;

impl EvaluatedPart {
    pub(super) fn body_item(&self, sight: &Sight<'_>) -> Result<Option<String>, DomainError> {
        let front = self.nearest_pick(sight.part, sight.line, sight.spans)?;
        let limit = front.as_ref().map(|pick| pick.hit.distance);
        let curve = self.curve_body_at(sight)?;
        let curve = curve.filter(|(_, at)| is_in_front(sight, *at, limit));
        let curve = curve.map(|(index, _)| index);
        let index = match front.filter(|_| curve.is_none()) {
            Some(pick) => {
                let is_picked = |body: &NamedSolid| {
                    let key = body.body_reference_key(self.scope(), self.document_guid());
                    key.is_ok_and(|key| key.to_vec() == pick.body_key)
                };
                self.evaluation().ordered_bodies().position(is_picked)
            }
            None => curve,
        };
        Ok(index.map(|index| format!("body/{index}")))
    }

    /// The position of the nearest visible curve, and the place on it at the cursor.
    fn curve_body_at(&self, sight: &Sight<'_>) -> Result<Option<(usize, [f64; 3])>, DomainError> {
        let widest = self.widest_pick_radius(sight)?;
        let mut nearest: Option<NearestEdge> = None;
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
        Ok(found.zip(nearest.map(|(_, (_, at))| at)))
    }

    fn is_curve(&self, body: &NamedSolid) -> Result<bool, DomainError> {
        let faces = body.face_reference_keys(self.scope(), self.document_guid());
        let faces = faces.map_err(|cause| eval_err("pick_body", cause))?;
        Ok(faces.is_empty())
    }
}

/// True when the place on a curve is beside the faces or in front of the face at `face_reach`. A
/// click in the middle of a face with a curve on it is for the surface.
fn is_in_front(sight: &Sight<'_>, at: [f64; 3], face_reach: Option<f64>) -> bool {
    let reach = sight.measure(at).0;
    face_reach.is_none_or(|face| reach + sight.radius(reach) < face)
}
