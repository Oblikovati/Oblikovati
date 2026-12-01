// SPDX-License-Identifier: GPL-2.0-only
//! Intermediate-stage preview geometry for multi-point sketch placement tools.
use super::*;
use oblikovati_model::sketch::{SketchCircleConstruction, SketchPlacementRecipe};

impl SketchPlacementState {
    /// Update the transient visual preview shown between the first click and the finishing stage.
    pub(crate) fn refresh_stage_preview(&mut self, construction: &dyn SketchCircleConstruction) {
        self.stage_preview = self
            .cursor_point
            .and_then(|cursor| self.stage_preview_recipe(cursor, construction));
    }

    fn stage_preview_recipe(
        &self,
        cursor: [f64; 2],
        construction: &dyn SketchCircleConstruction,
    ) -> Option<SketchPlacementRecipe> {
        if self.accepted.is_empty() || self.accepted.len() + 1 >= self.tool.point_count() {
            return None;
        }
        let steered =
            self.typed_stage_point(self.arc_end_at_sweep(self.arc_start_at_radius(cursor)));
        if self.accepted.last() == Some(&steered) {
            return None;
        }
        let (mut recipe, guide) = match (self.tool, self.accepted.as_slice()) {
            (crate::SketchPlacementTool::ThreePointRectangle, [first]) => (
                SketchPlacementRecipe::line_chain(&[*first, steered], false).ok()?,
                false,
            ),
            (crate::SketchPlacementTool::ThreePointCenterRectangle, [first]) => (
                SketchPlacementRecipe::midpoint_line(*first, steered).ok()?,
                true,
            ),
            (
                crate::SketchPlacementTool::SlotCenterToCenter
                | crate::SketchPlacementTool::SlotOverall
                | crate::SketchPlacementTool::SlotCenterPoint
                | crate::SketchPlacementTool::CenterPointArc
                | crate::SketchPlacementTool::CenterPointArcSlot { .. }
                | crate::SketchPlacementTool::SlotCenterPointArc
                | crate::SketchPlacementTool::ThreePointArc { .. }
                | crate::SketchPlacementTool::ThreePointCircle { .. }
                | crate::SketchPlacementTool::ThreePointArcSlot { .. }
                | crate::SketchPlacementTool::SlotArc { .. }
                | crate::SketchPlacementTool::Ellipse,
                [first],
            ) => (
                SketchPlacementRecipe::line_chain(&[*first, steered], false).ok()?,
                true,
            ),
            (crate::SketchPlacementTool::SlotArc { options }, [start, end]) => (
                crate::SketchPlacementTool::ThreePointArc { options }
                    .recipe(&[*start, *end], steered, construction)
                    .ok()?,
                true,
            ),
            (crate::SketchPlacementTool::SlotCenterPointArc, [center, start]) => (
                crate::SketchPlacementTool::CenterPointArc
                    .recipe(&[*center, *start], steered, construction)
                    .ok()?,
                true,
            ),
            _ => return None,
        };
        if guide {
            recipe.apply_creation_formats(true, false).ok()?;
        } else {
            recipe
                .apply_creation_formats(self.formats.construction, self.formats.centerline)
                .ok()?;
        }
        Some(recipe)
    }
}

#[cfg(test)]
#[path = "stage_preview_tests.rs"]
mod tests;
