// SPDX-License-Identifier: GPL-2.0-only
//! Atomically replace source geometry with its block definition and instance.
use super::DocumentSnapshot;
use crate::{
    document_sketch::{DocumentSketchId, SketchBlockInstance},
    sketch::{SketchEntityId, SketchError},
};

/// Options for creating a sketch block from selected sketch entities.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SketchBlockCreationOptions {
    pub insertion_point: Option<[f64; 2]>,
    pub description: String,
    pub insertion_point_visible: bool,
    pub allow_empty_name: bool,
}

impl DocumentSnapshot {
    /// Group selected geometry in place; example: `snapshot.create_sketch_block(sketch, "Rib", &[line], instance_id)?`.
    pub fn create_sketch_block(
        &mut self,
        sketch: DocumentSketchId,
        name: &str,
        selected: &[SketchEntityId],
        instance_id: SketchEntityId,
    ) -> Result<usize, SketchError> {
        self.create_sketch_block_with_options(
            sketch,
            name,
            selected,
            instance_id,
            &SketchBlockCreationOptions::default(),
        )
    }

    /// Group selected geometry with optional insertion point, description, and visibility.
    pub fn create_sketch_block_with_options(
        &mut self,
        sketch: DocumentSketchId,
        name: &str,
        selected: &[SketchEntityId],
        instance_id: SketchEntityId,
        options: &SketchBlockCreationOptions,
    ) -> Result<usize, SketchError> {
        if self.work_geometry.sketch_consumers(sketch).next().is_some() {
            return Err(SketchError::Definition(format!(
                "block selection {selected:?} in sketch {sketch:?}: expected a sketch without consuming features until block profiles can be replayed"
            )));
        }
        let mut candidate = self.clone();
        let index = candidate.extract_block(sketch, name, selected, instance_id, options)?;
        *self = candidate;
        Ok(index)
    }

    fn extract_block(
        &mut self,
        sketch: DocumentSketchId,
        name: &str,
        selected: &[SketchEntityId],
        instance_id: SketchEntityId,
        options: &SketchBlockCreationOptions,
    ) -> Result<usize, SketchError> {
        let placed = self.sketches.get(sketch)?;
        let sources = placed
            .geometry()
            .dimensional_constraints()
            .map(|(_, id)| id)
            .collect();
        let mut geometry = placed.geometry().clone();
        let (mut captured, _) = geometry.extract_block_geometry(selected)?;
        let owned = captured.owned_entity_ids();
        let position = if let Some([ix, iy]) = options.insertion_point {
            if !ix.is_finite() || !iy.is_finite() {
                return Err(SketchError::Definition(format!(
                    "block insertion point [{ix}, {iy}]: expected finite coordinates"
                )));
            }
            if ix != 0.0 || iy != 0.0 {
                let ids: Vec<_> = captured.entity_ids().to_vec();
                captured.translate_entities(&ids, [-ix, -iy])?;
            }
            [ix, iy]
        } else {
            [0., 0.]
        };
        let bindings = placed
            .point_projections()
            .iter()
            .copied()
            .filter(|binding| !owned.contains(&binding.anchor))
            .collect();
        let index = if options.allow_empty_name {
            self.sketches.define_block_geometry_with_metadata(
                name,
                options.description.clone(),
                options.insertion_point_visible,
                captured,
                true,
            )?
        } else {
            self.sketches.define_block_geometry_with_metadata(
                name,
                options.description.clone(),
                options.insertion_point_visible,
                captured,
                false,
            )?
        };
        self.sketches.set_point_projections(sketch, bindings)?;
        self.sketches.replace_geometry(sketch, geometry)?;
        self.remove_retired_dimension_sources(sources)?;
        let instance = SketchBlockInstance::new(instance_id, name, position, 0., 1.)?;
        self.sketches.insert_block_instance(sketch, instance)?;
        Ok(index)
    }
}
