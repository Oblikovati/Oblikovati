// SPDX-License-Identifier: GPL-2.0-only
//! Which continuity a boundary of a patch can have: an edge continues its surface, and a free curve
//! continues only the mirror image of the patch (#4405).
use super::BoundaryLoopEdge;
use crate::{features::wire_helpers::wire_err, surfacing::ContinuityOrder};
use oblikovati_foundation::DomainError;

/// The continuity with the mirror image, or `None` for a continuity with a surface.
pub(in crate::features) fn implied(order: ContinuityOrder) -> Option<ContinuityOrder> {
    use ContinuityOrder::{ImpliedCurvature, ImpliedTangent};
    matches!(order, ImpliedTangent | ImpliedCurvature).then_some(order)
}

/// Refuse a continuity that has no effect at its boundary.
pub(super) fn require_effect(edges: &[BoundaryLoopEdge]) -> Result<(), DomainError> {
    for (index, edge) in edges.iter().enumerate() {
        let is_implied = implied(edge.continuity).is_some();
        let expected = match (edge.adjacent.is_some(), is_implied) {
            (true, true) => "g0, g1, g2, or g3 at the edge of a surface",
            (false, false) if edge.continuity != ContinuityOrder::G0Position => {
                "g0, impliedTangent, or impliedCurvature at a free curve"
            }
            _ => continue,
        };
        let subject = format!(
            "boundaryPatch.boundaryContinuities[{index}] {:?}",
            edge.continuity
        );
        return Err(wire_err(subject, expected));
    }
    Ok(())
}
