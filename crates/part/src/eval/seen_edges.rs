// SPDX-License-Identifier: GPL-2.0-only
//! Which of the edges under the cursor the user clicked (#4405).
use super::{
    evaluated::{EvaluatedPart, eval_err},
    item_pick::{EdgeHit, Sight},
};
use crate::kernel::{NamedSolid, body_queries::hex_key};
use oblikovati_foundation::DomainError;

/// The share of the pick radius that is one pixel. A click is at a whole pixel, thus two edges that
/// cross each other in the picture are both nearer to the line than this.
const PIXEL_SHARE: f64 = 1.0 / 8.0;

/// A visible edge under the cursor.
pub(super) struct SeenEdge {
    /// The distance from the view line.
    distance: f64,
    /// How far the edge is along the view line.
    reach: f64,
    /// The position of its body in the part.
    pub(super) body: usize,
    pub(super) hit: EdgeHit,
}

impl EvaluatedPart {
    pub(super) fn add_seen_edges(
        &self,
        (index, body): (usize, &NamedSolid),
        sight: &Sight<'_>,
        widest: f64,
        seen: &mut Vec<SeenEdge>,
    ) -> Result<(), DomainError> {
        let hits = body.edge_hits_on_ray(self.scope(), self.document_guid(), sight.line, widest);
        for hit in hits.map_err(|cause| eval_err("pick_edge", cause))? {
            if hit.distance <= sight.radius(hit.reach) && self.is_seen(sight, hit.point)? {
                seen.push(SeenEdge {
                    distance: hit.distance,
                    reach: hit.reach,
                    body: index,
                    hit: (format!("edge:{}", hex_key(&hit.key)), hit.point),
                });
            }
        }
        Ok(())
    }
}

/// The edge that is nearest to the view line. Of the edges that cross each other at the cursor, it
/// is the one in front, because that one hides the others there.
pub(super) fn front_edge(sight: &Sight<'_>, mut seen: Vec<SeenEdge>) -> Option<SeenEdge> {
    let nearest = smallest(seen.iter().map(|edge| edge.distance));
    seen.retain(|edge| edge.distance <= nearest + sight.radius(edge.reach) * PIXEL_SHARE);
    let front = smallest(seen.iter().map(|edge| edge.reach));
    // Two edges of one corner have the same depth, and there the distance is the only difference.
    seen.retain(|edge| edge.reach <= front + sight.radius(front));
    seen.into_iter()
        .min_by(|a, b| a.distance.total_cmp(&b.distance))
}

fn smallest(values: impl Iterator<Item = f64>) -> f64 {
    values.fold(f64::INFINITY, f64::min)
}

#[cfg(test)]
#[path = "seen_edges_tests.rs"]
mod tests;
