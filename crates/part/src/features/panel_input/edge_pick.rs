// SPDX-License-Identifier: GPL-2.0-only
//! Selected edges with their places and their bodies (#4405).
use super::PanelInput;
use crate::features::wire_helpers::dto::{decode_wire_ref, resolve_body_selector};
use crate::kernel::body_queries::hex_key;
use oblikovati_foundation::DomainError;

/// The reference of the body of an edge, and the two ends of the edge in cm.
pub(crate) type EdgeSide = (String, [[f64; 3]; 2]);

impl PanelInput<'_> {
    /// The ends of each selected edge, with the body that has it.
    ///
    /// Example: `let sides = input.edge_sides("firstRun")?;`
    pub(crate) fn edge_sides(&mut self, id: &'static str) -> Result<Vec<EdgeSide>, DomainError> {
        let items = self.required_picks(id)?;
        items.iter().map(|item| self.edge_side(id, item)).collect()
    }

    fn edge_side(&self, id: &str, item: &str) -> Result<EdgeSide, DomainError> {
        let refuse = || self.refuse(id, "an edge that the part has now");
        let key = self.entity_key(id, item, "edge")?;
        let points = self.part.edge_points(&key).ok_or_else(refuse)?;
        let (Some(first), Some(last)) = (points.first(), points.last()) else {
            return Err(refuse());
        };
        let own = decode_wire_ref(&key, id)?;
        let (scope, guid) = (self.part.scope(), self.part.document_guid());
        let mut bodies = self.part.evaluation().ordered_bodies();
        let body = bodies.position(|body| body.native_edge(scope, guid, &own).is_ok());
        let body = format!("body/{}", body.ok_or_else(refuse)?);
        let body = resolve_body_selector(self.part, &body, id)?;
        Ok((hex_key(&body), [*first, *last]))
    }
}
