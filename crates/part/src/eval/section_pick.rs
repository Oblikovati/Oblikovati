// SPDX-License-Identifier: GPL-2.0-only
//! Clicks on the sections of a loft: a closed profile, an open sketch curve, or an edge (#4405).

use super::{
    default_part_policy,
    evaluated::EvaluatedPart,
    item_pick::{Sight, region_hit},
};
use crate::document::PartDocument;
use oblikovati_foundation::DomainError;
use oblikovati_sketch::{DocumentSketchId, SketchEntityId, SketchKernelService};

/// A section and its distance along the view line.
type Seen = (f64, String);

impl EvaluatedPart {
    /// The smallest section at the cursor: a sketch curve, then the nearer one of an edge and a
    /// profile. A curve of a closed profile stands for that profile.
    pub(super) fn section_item(&self, sight: &Sight<'_>) -> Result<Option<String>, DomainError> {
        if let Some(curve) = self.curve_item(sight, false) {
            let below = self.seen_profile(sight).ok().flatten();
            let below = below.map(|(_, profile)| profile);
            return Ok(Some(section_of(sight.part, curve, below.as_deref())));
        }
        let edge = self.edge_hit(sight)?;
        let edge = edge.map(|(edge, point)| (sight.measure(point).0, edge));
        match (edge, self.seen_profile(sight)) {
            (None, profile) => Ok(profile?.map(|(_, item)| item)),
            (Some((reach, _)), Ok(Some((front, item)))) if front < reach - sight.radius(reach) => {
                Ok(Some(item))
            }
            (Some((_, edge)), _) => Ok(Some(edge)),
        }
    }

    /// The nearest closed profile. A sketch with a free end has no certified profile, and its
    /// failure counts only when no other sketch has one at the cursor.
    fn seen_profile(&self, sight: &Sight<'_>) -> Result<Option<Seen>, DomainError> {
        let datums = self.evaluation().datum_evaluation();
        let mut failure = None;
        for sketch in self.seen_sketches(sight) {
            match region_hit(&datums, sight, &sketch) {
                Ok(Some(profile)) => return Ok(Some((sketch.reach, profile))),
                Ok(None) => {}
                Err(cause) => failure = failure.or(Some(cause)),
            }
        }
        failure.map_or(Ok(None), Err)
    }

    /// The sketch curve at the cursor, or else the edge.
    pub(super) fn edge_or_curve_item(
        &self,
        sight: &Sight<'_>,
    ) -> Result<Option<String>, DomainError> {
        match self.curve_item(sight, false) {
            Some(curve) => Ok(Some(curve)),
            None => Ok(self.edge_hit(sight)?.map(|(edge, _)| edge)),
        }
    }

    /// A work axis at the cursor, or else a line of a sketch.
    pub(super) fn axis_or_line_item(&self, sight: &Sight<'_>) -> Option<String> {
        let axis = self.axis_item(sight);
        axis.or_else(|| self.curve_item(sight, true))
    }

    pub(super) fn curve_item(&self, sight: &Sight<'_>, lines_only: bool) -> Option<String> {
        self.seen_sketches(sight).into_iter().find_map(|sketch| {
            let radius = sight.radius(sketch.reach);
            let (geometry, at) = (sketch.geometry, sketch.at);
            let found = SketchKernelService::pick_nearest_of(geometry, at, radius, true)?;
            let usable = !lines_only || geometry.line(found.entity).is_ok();
            usable.then(|| format!("sketch:{}/entity/{}", sketch.id.0, found.entity.0))
        })
    }
}

/// The closed profile that the curve `item` is a part of, or the curve itself when it is open.
/// Two profiles can share a curve, and then `below`, the profile at the cursor, is first.
pub(super) fn section_of(part: &PartDocument, item: String, below: Option<&str>) -> String {
    let Some((sketch, curve)) = curve_ids(&item) else {
        return item;
    };
    let Ok(regions) = part.discover_sketch_profiles(sketch, default_part_policy()) else {
        return item;
    };
    let has_curve = |at: &usize| {
        let region = regions[*at].selection();
        let mut own = region.outer.iter().chain(region.holes.iter().flatten());
        own.any(|own| own.curve == curve)
    };
    let text = |at: usize| format!("sketch:{}/profile/{at}", sketch.0);
    let owners: Vec<_> = (0..regions.len()).filter(has_curve).map(text).collect();
    let at_cursor = owners.iter().find(|owner| Some(owner.as_str()) == below);
    at_cursor.or(owners.first()).cloned().unwrap_or(item)
}

fn curve_ids(item: &str) -> Option<(DocumentSketchId, SketchEntityId)> {
    let (sketch, curve) = item.strip_prefix("sketch:")?.split_once("/entity/")?;
    let ids = (sketch.parse().ok()?, curve.parse().ok()?);
    Some((DocumentSketchId(ids.0), SketchEntityId(ids.1)))
}

#[cfg(test)]
#[path = "section_pick_tests.rs"]
mod tests;
