// SPDX-License-Identifier: GPL-2.0-only
use super::{DocumentSnapshot, RecipeReservations};
use crate::{
    document_sketch::DocumentSketchId,
    sketch::{SketchEntityEditError, SketchExtendEdit},
};

impl DocumentSnapshot {
    /// Apply a planned curve extend edit in one sketch; reservations survive later rejection.
    /// Example: `snapshot.extend_sketch_curve(sketch, &edit, reservations)?;`.
    pub fn extend_sketch_curve(
        &mut self,
        sketch: DocumentSketchId,
        edit: &SketchExtendEdit,
        reservations: &mut RecipeReservations<'_>,
    ) -> Result<(), SketchEntityEditError> {
        let source = self
            .sketches
            .get(sketch)
            .map_err(SketchEntityEditError::Sketch)?;
        let mut geometry = source.geometry().clone();
        geometry.apply_extend_edit(edit, &mut || reservations.allocate_sketch_entity())?;
        self.sketches
            .replace_geometry(sketch, geometry)
            .map_err(SketchEntityEditError::Sketch)?;
        Ok(())
    }
}
