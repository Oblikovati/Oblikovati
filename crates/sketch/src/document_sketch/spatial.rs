// SPDX-License-Identifier: GPL-2.0-only
//! Spatial sketches share the document identity reservations with planar sketches.
use super::{DocumentSketchId, DocumentSketches, SketchError};
use crate::spatial_sketch::{SpatialSketch, SpatialSketchRecipe};

impl DocumentSketches {
    /// Inspect spatial sketches in creation order; example: `document.spatial_sketches()`.
    pub fn spatial_sketches(&self) -> &[SpatialSketch] {
        &self.spatial_sketches
    }

    /// Look up one spatial sketch by identity; example: `document.spatial(id)`.
    pub fn spatial(&self, id: DocumentSketchId) -> Option<&SpatialSketch> {
        self.spatial_sketches
            .iter()
            .find(|sketch| sketch.id() == id)
    }

    /// Add validated geometry with caller-reserved identities; example: `document.add_spatial(sketch)?`.
    pub fn add_spatial(&mut self, sketch: SpatialSketch) -> Result<(), SketchError> {
        if self.sketch_ids().contains(&sketch.id().0) {
            return Err(SketchError::Definition(format!(
                "document sketch ID {:?}: expected a unique identity",
                sketch.id()
            )));
        }
        let retained = self.entity_ids();
        for id in spatial_ids(&sketch) {
            if retained.contains(&id) {
                return Err(SketchError::Definition(format!(
                    "document sketch entity ID {id}: expected one owner across all document sketches"
                )));
            }
        }
        self.spatial_sketches.push(sketch);
        Ok(())
    }

    /// Replace an existing spatial sketch after checking document entity uniqueness.
    /// Example: `document.replace_spatial(updated)?`.
    pub fn replace_spatial(&mut self, sketch: SpatialSketch) -> Result<(), SketchError> {
        let index = self.spatial_index(sketch.id())?;
        let others = self.entity_ids_except_spatial(index);
        for id in spatial_ids(&sketch) {
            if others.contains(&id) {
                return Err(SketchError::Definition(format!(
                    "document sketch entity ID {id}: expected one owner across all document sketches"
                )));
            }
        }
        self.spatial_sketches[index] = sketch;
        Ok(())
    }

    fn spatial_index(&self, id: DocumentSketchId) -> Result<usize, SketchError> {
        self.spatial_sketches
            .iter()
            .position(|existing| existing.id() == id)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "spatial sketch ID {id:?}: expected an existing spatial sketch"
                ))
            })
    }

    fn entity_ids_except_spatial(&self, skip_index: usize) -> std::collections::BTreeSet<u64> {
        let planar = self.sketches.iter().flat_map(|s| {
            super::geometry_ids(s.geometry())
                .into_iter()
                .chain(s.block_instances().iter().map(|b| b.id().0))
                .chain(s.images().iter().map(|img| img.id.0))
        });
        let spatial = self
            .spatial_sketches
            .iter()
            .enumerate()
            .filter(|&(i, _)| i != skip_index)
            .flat_map(|(_, other)| spatial_ids(other));
        planar.chain(spatial).collect()
    }

    /// Toggle a spatial sketch's visibility; example: `document.set_spatial_visible(id, false)?`.
    pub fn set_spatial_visible(
        &mut self,
        id: DocumentSketchId,
        visible: bool,
    ) -> Result<(), SketchError> {
        let index = self
            .spatial_sketches
            .iter()
            .position(|sketch| sketch.id() == id)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "spatial sketch ID {id:?}: expected an existing spatial sketch"
                ))
            })?;
        let updated = self.spatial_sketches[index].clone().with_visible(visible);
        self.spatial_sketches[index] = updated;
        Ok(())
    }

    /// Remove spatial geometry while retaining document reservations; example: `document.remove_spatial(id)?`.
    pub fn remove_spatial(&mut self, id: DocumentSketchId) -> Result<SpatialSketch, SketchError> {
        let index = self
            .spatial_sketches
            .iter()
            .position(|sketch| sketch.id() == id)
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "spatial sketch ID {id:?}: expected an existing spatial sketch"
                ))
            })?;
        self.shared.remove(&id);
        Ok(self.spatial_sketches.remove(index))
    }

    /// Recompute all spatial sketch endpoints linked associatively to 2D sketches (#4190).
    /// Example: `sketches.recompute_spatial_planar_links(|p| resolve_plane(p))?`.
    pub fn recompute_spatial_planar_links(
        &mut self,
        mut resolve_plane: impl FnMut(
            &super::PlacedSketch,
        ) -> Result<crate::sketch::SketchPlane, String>,
    ) -> Result<usize, SketchError> {
        let mut updated_count = 0;
        let snapshot = self.sketches.clone();
        for spatial in &mut self.spatial_sketches {
            if recompute_one_spatial_links(spatial, &snapshot, &mut resolve_plane)? {
                updated_count += 1;
            }
        }
        Ok(updated_count)
    }

    pub(super) fn spatial_entity_ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.spatial_sketches.iter().flat_map(spatial_ids)
    }

    pub(super) fn restore_spatial_sketches(
        &mut self,
        recipes: &[SpatialSketchRecipe],
    ) -> Result<(), SketchError> {
        for recipe in recipes {
            let sketch = SpatialSketch::from_recipe(recipe).map_err(SketchError::Definition)?;
            self.add_spatial(sketch)?;
        }
        Ok(())
    }
}

fn recompute_one_spatial_links(
    spatial: &mut SpatialSketch,
    snapshot: &[super::PlacedSketch],
    resolve_plane: &mut impl FnMut(&super::PlacedSketch) -> Result<crate::sketch::SketchPlane, String>,
) -> Result<bool, SketchError> {
    if spatial.planar_point_links().is_empty() {
        return Ok(false);
    }
    *spatial = spatial
        .recompute_planar_point_links(|sk_id, pt_id| {
            resolve_linked_2d_point(snapshot, sk_id, pt_id, resolve_plane)
        })
        .map_err(SketchError::Definition)?;
    Ok(true)
}

fn resolve_linked_2d_point(
    sketches: &[super::PlacedSketch],
    source_sketch: DocumentSketchId,
    source_point: crate::sketch::SketchEntityId,
    resolve_plane: &mut impl FnMut(&super::PlacedSketch) -> Result<crate::sketch::SketchPlane, String>,
) -> Result<[f64; 3], String> {
    let placed = find_linked_sketch(sketches, source_sketch)?;
    let point = placed
        .geometry()
        .point(source_point)
        .map_err(|e| e.to_string())?;
    resolve_plane(placed)?
        .to_model(point.position)
        .map_err(|e| e.to_string())
}

fn find_linked_sketch(
    sketches: &[super::PlacedSketch],
    source_sketch: DocumentSketchId,
) -> Result<&super::PlacedSketch, String> {
    sketches
        .iter()
        .find(|sk| sk.id() == source_sketch)
        .ok_or_else(|| {
            format!(
                "planar-to-spatial link source {source_sketch:?}: expected an existing 2D sketch"
            )
        })
}

fn spatial_ids(sketch: &SpatialSketch) -> impl Iterator<Item = u64> + '_ {
    sketch
        .points()
        .iter()
        .map(|point| point.id.0)
        .chain(sketch.lines().iter().map(|line| line.id.0))
        .chain(sketch.arcs().iter().map(|arc| arc.id.0))
        .chain(sketch.helices().iter().map(|helix| helix.id.0))
        .chain(sketch.constraints().iter().map(|c| c.id.0))
        .chain(sketch.planar_point_links().iter().map(|l| l.id.0))
}
