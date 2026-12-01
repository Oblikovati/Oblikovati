// SPDX-License-Identifier: GPL-2.0-only
use super::DocumentSnapshot;
use crate::{
    document_sketch::DocumentSketchId,
    sketch::{SketchDeletionSelection, SketchEntityDeletion, SketchEntityId, SketchError},
};
use std::collections::BTreeSet;

impl DocumentSnapshot {
    /// Remove geometry and its unshared Model dimensions atomically, retaining unrelated sources.
    /// Example: `snapshot.delete_sketch_entities(sketch, &[line])?;`.
    pub fn delete_sketch_entities(
        &mut self,
        sketch: DocumentSketchId,
        entities: &[SketchEntityId],
    ) -> Result<SketchEntityDeletion, SketchError> {
        let selection = SketchDeletionSelection {
            entities: entities.to_vec(),
            ..Default::default()
        };
        self.delete_sketch_selection(sketch, &selection)
    }
    /// Apply one typed editor selection with a single document source and projection cascade.
    /// Example: `snapshot.delete_sketch_selection(sketch, &selection)?;`.
    pub fn delete_sketch_selection(
        &mut self,
        sketch: DocumentSketchId,
        selection: &SketchDeletionSelection,
    ) -> Result<SketchEntityDeletion, SketchError> {
        self.delete_sketch_selection_with_blocks(sketch, selection, &[])
    }
    /// Delete geometry and block instances in one edit; example: `snapshot.delete_sketch_selection_with_blocks(sketch, &selection, &[instance])?`.
    pub fn delete_sketch_selection_with_blocks(
        &mut self,
        sketch: DocumentSketchId,
        selection: &SketchDeletionSelection,
        blocks: &[SketchEntityId],
    ) -> Result<SketchEntityDeletion, SketchError> {
        let placed = self.sketches.get(sketch)?;
        let sources = dimension_sources(placed.geometry());
        let mut geometry = placed.geometry().clone();
        let mut report = geometry.delete_selection(selection)?;
        let bindings = placed
            .point_projections()
            .iter()
            .copied()
            .filter(|binding| !report.entities.contains(&binding.anchor))
            .collect();
        let geometry_projections = placed
            .geometry_projections()
            .iter()
            .filter(|proj| !report.entities.contains(&proj.entity))
            .cloned()
            .collect();
        let mut candidate = self.clone();
        report
            .entities
            .extend(candidate.sketches.remove_block_instances(sketch, blocks)?);
        candidate.sketches.set_point_projections(sketch, bindings)?;
        candidate
            .sketches
            .set_geometry_projections(sketch, geometry_projections)?;
        candidate.sketches.replace_geometry(sketch, geometry)?;
        candidate.remove_retired_dimension_sources(sources)?;
        *self = candidate;
        Ok(report)
    }
}

pub(super) fn dimension_sources(geometry: &crate::sketch::Sketch2D) -> BTreeSet<u64> {
    geometry
        .dimensional_constraints()
        .map(|(_, parameter)| parameter)
        .collect()
}
