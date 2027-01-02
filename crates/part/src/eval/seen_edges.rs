// SPDX-License-Identifier: GPL-2.0-only
//! Which of the edges under the cursor the user clicked (#4405).
use super::{
    evaluated::{EvaluatedPart, eval_err},
    item_pick::Sight,
};
use crate::kernel::{NamedEdgeHit, NamedSolid};
use oblikovati_foundation::DomainError;

/// The share of the pick radius that is one pixel. A click is at a whole pixel, thus two edges that
/// cross each other in the picture are both nearer to the line than this.
const PIXEL_SHARE: f64 = 1.0 / 8.0;

/// An edge under the cursor, which can be behind a surface.
pub(super) struct NearEdge {
    /// The position of its body in the part.
    pub(super) body: usize,
    pub(super) hit: NamedEdgeHit,
}

impl EvaluatedPart {
    pub(super) fn edges_near(
        &self,
        index: usize,
        body: &NamedSolid,
        sight: &Sight<'_>,
    ) -> Result<impl Iterator<Item = NearEdge> + use<>, DomainError> {
        let (scope, document) = (self.scope(), self.document_guid());
        let hits = body.edge_hits_in_cone(scope, document, sight.line, sight.aperture);
        let hits = hits.map_err(|cause| eval_err("pick_edge", cause))?;
        Ok(hits
            .into_iter()
            .map(move |hit| NearEdge { body: index, hit }))
    }

    /// The visible edge that is nearest to the view line. Of the edges that cross each other at the
    /// cursor, it is the one in front, because that one hides the others there.
    pub(super) fn front_edge<'a>(
        &self,
        sight: &Sight<'_>,
        near: &'a [NearEdge],
    ) -> Result<Option<&'a NearEdge>, DomainError> {
        let Some(nearest) = self.first_seen(sight, near.iter().collect(), by_distance)? else {
            return Ok(None);
        };
        let pixel = |reach| sight.radius(reach) * PIXEL_SHARE;
        let crosses =
            |edge: &&NearEdge| edge.hit.distance <= nearest.hit.distance + pixel(edge.hit.reach);
        let mut crossing: Vec<_> = near.iter().filter(crosses).collect();
        let front = self.first_seen(sight, crossing.clone(), |edge| edge.hit.reach)?;
        let front = front.map_or(nearest.hit.reach, |edge| edge.hit.reach);
        // Two edges of one corner have the same depth, and there only the distance is different.
        crossing.retain(|edge| edge.hit.reach <= front + sight.radius(front));
        self.first_seen(sight, crossing, by_distance)
    }

    /// The first edge in the order of `rank` that no surface hides. A mesh has many edges at the
    /// cursor, and a look for a surface in front of each of them is slow.
    fn first_seen<'a>(
        &self,
        sight: &Sight<'_>,
        mut edges: Vec<&'a NearEdge>,
        rank: fn(&NearEdge) -> f64,
    ) -> Result<Option<&'a NearEdge>, DomainError> {
        edges.sort_by(|a, b| rank(a).total_cmp(&rank(b)));
        for edge in edges {
            if self.is_seen(sight, edge.hit.point)? {
                return Ok(Some(edge));
            }
        }
        Ok(None)
    }
}

const fn by_distance(edge: &NearEdge) -> f64 {
    edge.hit.distance
}

#[cfg(test)]
#[path = "seen_edges_tests.rs"]
mod tests;
