// SPDX-License-Identifier: GPL-2.0-only
//! Associative planar (`2D Sketch`) to spatial (`3D Sketch`) endpoint links (#4190).
use super::SpatialSketch;
use crate::{document_sketch::DocumentSketchId, sketch::SketchEntityId};
use std::collections::BTreeSet;

/// Associative link binding one 3D sketch point to an authored 2D sketch point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchPlanarPointLink {
    pub id: SketchEntityId,
    pub spatial_point: SketchEntityId,
    pub source_sketch: DocumentSketchId,
    pub source_point: SketchEntityId,
}

impl SpatialSketchPlanarPointLink {
    /// Validate link identities and verify `spatial_point` exists in the owning 3D sketch.
    /// Example: `link.validate(&point_ids)?`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.validate(/* ... */);
    /// ```
    pub fn validate(&self, point_ids: &BTreeSet<SketchEntityId>) -> Result<(), String> {
        if self.id.0 == 0 || self.source_sketch.0 == 0 || self.source_point.0 == 0 {
            return Err(format!(
                "planar-to-spatial link {self:?}: expected nonzero link, source sketch, and source point IDs"
            ));
        }
        if !point_ids.contains(&self.spatial_point) {
            return Err(format!(
                "planar-to-spatial link {:?}: spatial point {:?} not found in sketch",
                self.id, self.spatial_point
            ));
        }
        Ok(())
    }
}

impl SpatialSketch {
    /// Return all associative planar-to-spatial endpoint links in this 3D sketch.
    /// Example: `sketch.planar_point_links()`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.planar_point_links(/* ... */);
    /// ```
    pub fn planar_point_links(&self) -> &[SpatialSketchPlanarPointLink] {
        &self.planar_point_links
    }

    /// Return distinct parent 2D sketch identities referenced by planar links or 2D projections.
    /// Example: `sketch.linked_planar_sketches()`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.linked_planar_sketches(/* ... */);
    /// ```
    pub fn linked_planar_sketches(&self) -> Vec<DocumentSketchId> {
        let ids: BTreeSet<u64> = self
            .planar_point_links
            .iter()
            .map(|link| link.source_sketch.0)
            .chain(self.projected_from_2d.iter().map(|p| p.source_sketch.0))
            .collect();
        ids.into_iter().map(DocumentSketchId).collect()
    }

    /// Replace all planar-to-spatial endpoint links after validating uniqueness and point ownership.
    /// Example: `sketch.with_planar_point_links(vec![link])?`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.with_planar_point_links(/* ... */);
    /// ```
    pub fn with_planar_point_links(
        mut self,
        links: Vec<SpatialSketchPlanarPointLink>,
    ) -> Result<Self, String> {
        self.set_validated_planar_point_links(links)?;
        Ok(self)
    }

    /// Remove one planar-to-spatial endpoint link by link identity.
    /// Example: `sketch.without_planar_point_link(link_id)?`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.without_planar_point_link(/* ... */);
    /// ```
    pub fn without_planar_point_link(mut self, id: SketchEntityId) -> Result<Self, String> {
        let before = self.planar_point_links.len();
        self.planar_point_links.retain(|entry| entry.id != id);
        if self.planar_point_links.len() == before {
            return Err(format!(
                "planar-to-spatial link {id:?}: expected an existing link in sketch {:?}",
                self.id
            ));
        }
        Ok(self)
    }

    /// Recompute linked 3D endpoint coordinates from their parent 2D sketch points.
    /// Example: `sketch.recompute_planar_point_links(|sk, pt| resolve_3d(sk, pt))?`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.recompute_planar_point_links(/* ... */);
    /// ```
    pub fn recompute_planar_point_links(
        &self,
        mut resolve_point: impl FnMut(DocumentSketchId, SketchEntityId) -> Result<[f64; 3], String>,
    ) -> Result<Self, String> {
        if self.planar_point_links.is_empty() {
            return Ok(self.clone());
        }
        let mut updated = self.clone();
        for link in &self.planar_point_links {
            let target = resolve_point(link.source_sketch, link.source_point)?;
            updated = updated.with_moved_point(link.spatial_point, target)?;
        }
        Ok(updated)
    }

    pub(super) fn set_validated_planar_point_links(
        &mut self,
        links: Vec<SpatialSketchPlanarPointLink>,
    ) -> Result<(), String> {
        let point_ids: BTreeSet<SketchEntityId> = self.points.iter().map(|pt| pt.id).collect();
        let mut seen_ids = BTreeSet::new();
        let mut seen_points = BTreeSet::new();
        for link in &links {
            link.validate(&point_ids)?;
            check_unique_link(&mut seen_ids, &mut seen_points, link)?;
        }
        self.planar_point_links = links;
        Ok(())
    }
}

fn check_unique_link(
    seen_ids: &mut BTreeSet<SketchEntityId>,
    seen_points: &mut BTreeSet<SketchEntityId>,
    link: &SpatialSketchPlanarPointLink,
) -> Result<(), String> {
    if !seen_ids.insert(link.id) {
        return Err(format!(
            "planar-to-spatial link {:?}: duplicate link identity",
            link.id
        ));
    }
    if !seen_points.insert(link.spatial_point) {
        return Err(format!(
            "planar-to-spatial link {:?}: spatial point {:?} already linked",
            link.id, link.spatial_point
        ));
    }
    Ok(())
}

#[cfg(test)]
#[path = "spatial_sketch_planar_link_tests.rs"]
mod tests;
