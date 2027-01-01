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

/// Refuse an implied continuity at the edge of a surface. A free curve takes "g1" to "g3" as a
/// position: the contract always accepted them there, and clients send them.
pub(super) fn require_free_curves(edges: &[BoundaryLoopEdge]) -> Result<(), DomainError> {
    let is_wrong =
        |edge: &BoundaryLoopEdge| edge.adjacent.is_some() && implied(edge.continuity).is_some();
    let Some(index) = edges.iter().position(is_wrong) else {
        return Ok(());
    };
    let order = edges[index].continuity;
    let subject = format!("boundaryPatch.boundaryContinuities[{index}] {order:?}");
    Err(wire_err(
        subject,
        "g0, g1, g2, or g3 at the edge of a surface",
    ))
}
