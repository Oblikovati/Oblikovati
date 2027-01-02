// SPDX-License-Identifier: GPL-2.0-only
//! Close Loop: the ends of the selected curves that are at one place become one corner (#4430).

use super::{
    SketchToolKind, SketchToolSlice, curve_picks::add_unless_repeated,
    tool_modify::SketchModification, tool_recipe::SketchToolRecipe,
};
use crate::sketch::{PlanarConstraint, Sketch2D, SketchEntityId, SketchError};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeMap;

impl SketchModification<'_> {
    /// Relate the ends that touch. A gap stays: the command never moves geometry, because only the
    /// user knows which of the two ends is at the correct place.
    pub(super) fn close_loop(&mut self) -> Result<Vec<SketchEntityId>, DomainError> {
        let curves = self.ids();
        let closed = curves.iter().find(|id| !self.sketch.is_open_curve(**id));
        if let Some(id) = closed {
            let expected = format!("open curves for the loop, got entity {}", id.0);
            return Err(self.recipe.refused(&expected));
        }
        for points in self.sketch.loose_corners(&curves) {
            let relation = PlanarConstraint::Coincident { points };
            add_unless_repeated(self.sketch, relation, self.sheet, self.ids)
                .map_err(SketchError::into_domain_error)?;
        }
        Ok(curves)
    }
}

impl SketchToolSlice {
    /// True when the ends of the selected curves are already joined, or have a gap: Close Loop has
    /// then no work, and must not make a step of Undo.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchToolKind, SketchToolSlice};
    /// let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    /// let line = SketchToolSlice::new(SketchToolKind::Line);
    /// assert!(!line.leaves_loop(&Default::default(), &Sketch2D::default(), &sheet));
    /// ```
    pub fn leaves_loop(
        &self,
        values: &BTreeMap<String, PanelValue>,
        sketch: &Sketch2D,
        parameters: &ParameterSheet,
    ) -> bool {
        if self.kind() != SketchToolKind::CloseLoop {
            return false;
        }
        let recipe = SketchToolRecipe::from_values(self.kind(), values);
        let picked = recipe.resolve_entities(parameters).unwrap_or_default();
        let curves: Vec<SketchEntityId> = picked.iter().map(|entity| entity.id).collect();
        let is_open = curves.iter().all(|id| sketch.is_open_curve(*id));
        is_open && !curves.is_empty() && sketch.loose_corners(&curves).is_empty()
    }
}

#[cfg(test)]
#[path = "tool_close_loop_tests.rs"]
mod tests;
