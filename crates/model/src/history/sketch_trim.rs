// SPDX-License-Identifier: GPL-2.0-only
use super::{DocumentSnapshot, RecipeReservations};
use crate::{
    document_sketch::DocumentSketchId,
    sketch::{SketchEntityEditError, SketchTrimEdit, SketchTrimReport},
};

impl DocumentSnapshot {
    /// Apply a planned curve trim edit in one sketch; reservations survive later rejection.
    /// Example: `snapshot.trim_sketch_curve(sketch, &edit, reservations)?;`.
    pub fn trim_sketch_curve(
        &mut self,
        sketch: DocumentSketchId,
        edit: &SketchTrimEdit,
        reservations: &mut RecipeReservations<'_>,
    ) -> Result<SketchTrimReport, SketchEntityEditError> {
        let source = self
            .sketches
            .get(sketch)
            .map_err(SketchEntityEditError::Sketch)?;
        let mut geometry = source.geometry().clone();
        let report =
            geometry.apply_trim_edit(edit, &mut || reservations.allocate_sketch_entity())?;
        self.sketches
            .replace_geometry(sketch, geometry)
            .map_err(SketchEntityEditError::Sketch)?;
        Ok(report)
    }
}
