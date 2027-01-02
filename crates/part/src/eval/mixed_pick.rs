// SPDX-License-Identifier: GPL-2.0-only
//! The item at the cursor for a field that takes items of more than one kind (#4405).
use super::{EvaluatedPart, item_pick::Sight};
use oblikovati_foundation::DomainError;

impl EvaluatedPart {
    /// The smallest item under the cursor: a sketch curve, then an edge, then a face.
    pub(super) fn any_item(&self, sight: &Sight<'_>) -> Result<Option<String>, DomainError> {
        if let Some(curve) = self.curve_item(sight, false) {
            return Ok(Some(curve));
        }
        match self.edge_hit(sight)? {
            Some((edge, _)) => Ok(Some(edge)),
            None => self.surface_item(sight),
        }
    }

    /// An edge is before the curve of the sketch that made it.
    pub(super) fn edge_or_curve_item(
        &self,
        sight: &Sight<'_>,
    ) -> Result<Option<String>, DomainError> {
        let edge = self.edge_hit(sight)?.map(|(edge, _)| edge);
        Ok(edge.or_else(|| self.curve_item(sight, false)))
    }

    /// The smallest boundary under the cursor: a point, then a work plane or a face.
    pub(super) fn boundary_item(&self, sight: &Sight<'_>) -> Result<Option<String>, DomainError> {
        if let Some(point) = self.point_item(sight)? {
            return Ok(Some(point));
        }
        self.surface_item(sight)
    }
}
