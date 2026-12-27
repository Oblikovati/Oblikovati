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
        candidate.dispatch_extend_edit(*edit, reserve)?;
        candidate.finalize_edit_candidate(self)
    }

    fn dispatch_extend_edit(
        &mut self,
        edit: SketchExtendEdit,
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<(), SketchEntityEditError> {
        match edit {
            SketchExtendEdit::ExtendLine {
                line,
                end,
                position,
            } => {
                self.replace_line_endpoint(line, end, position, reserve)?;
                Ok(())
            }
            SketchExtendEdit::ExtendArc {
                arc,
                replace_start,
                position,
            } => self.apply_extend_arc(arc, replace_start, position, reserve),
        }
    }

    fn apply_extend_arc(
        &mut self,
        arc: SketchEntityId,
        replace_start: bool,
        position: [f64; 2],
        reserve: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<(), SketchEntityEditError> {
        self.arc(arc).map_err(SketchEntityEditError::Sketch)?;
        require_position(position).map_err(SketchEntityEditError::Sketch)?;
        let point_id = self.reserve_edit_identities(1, reserve)?[0];
        self.add_defining_point(point_id, position)
            .map_err(SketchEntityEditError::Sketch)?;
        self.rewire_arc_endpoint(arc, replace_start, point_id)
            .map_err(SketchEntityEditError::Sketch)
    }
}

#[cfg(test)]
#[path = "extend_tests.rs"]
mod tests;
