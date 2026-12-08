// SPDX-License-Identifier: GPL-2.0-only
//! Atomic 2D sketch curve extend mutations validated through the sketch recipe.
use super::{Sketch2D, SketchEntityEditError, SketchEntityId, SketchLineEnd, require_position};
use crate::identity::RecipeIdError;

/// A planned curve extend operation expressed in sketch coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SketchExtendEdit {
    ExtendLine {
        line: SketchEntityId,
        end: SketchLineEnd,
        position: [f64; 2],
    },
    ExtendArc {
        arc: SketchEntityId,
        replace_start: bool,
        position: [f64; 2],
    },
}

impl Sketch2D {
    /// Apply a planned extend edit atomically and prune orphaned defining points.
    /// Example: `sketch.apply_extend_edit(&edit, &mut reserve)?;`.
    pub fn apply_extend_edit(
        &mut self,
        edit: &SketchExtendEdit,
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<(), SketchEntityEditError> {
        let mut candidate = self.clone();
        match *edit {
            SketchExtendEdit::ExtendLine {
                line,
                end,
                position,
            } => {
                candidate.replace_line_endpoint(line, end, position, reserve)?;
            }
            SketchExtendEdit::ExtendArc {
                arc,
                replace_start,
                position,
            } => {
                candidate.arc(arc).map_err(SketchEntityEditError::Sketch)?;
                require_position(position).map_err(SketchEntityEditError::Sketch)?;
                let point_id = candidate.reserve_edit_identities(1, reserve)?[0];
                candidate
                    .add_defining_point(point_id, position)
                    .map_err(SketchEntityEditError::Sketch)?;
                candidate
                    .rewire_arc_endpoint(arc, replace_start, point_id)
                    .map_err(SketchEntityEditError::Sketch)?;
            }
        }
        candidate
            .prune_orphan_defining_points()
            .map_err(SketchEntityEditError::Sketch)?;
        let validated =
            Self::from_recipe(&candidate.recipe()).map_err(SketchEntityEditError::Sketch)?;
        *self = validated;
        Ok(())
    }
}

#[cfg(test)]
#[path = "extend_tests.rs"]
mod tests;
