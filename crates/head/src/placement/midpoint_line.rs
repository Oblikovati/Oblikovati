// SPDX-License-Identifier: GPL-2.0-only
//! Resolve the endpoint from a midpoint line's full length and direction.
use super::*;

impl SketchPlacementState {
    #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
    pub(crate) fn midpoint_awaits_center(&self) -> bool {
        matches!(
            self.tool,
            crate::SketchPlacementTool::MidpointLine
                | crate::SketchPlacementTool::SlotCenterToCenter
        ) && self.accepted.is_empty()
    }

    pub(super) fn capture_anchor_vertex(&mut self, point: [f64; 2]) {
        if self.accepted.len() == 1
            && matches!(
                self.tool,
                crate::SketchPlacementTool::MidpointLine
                    | crate::SketchPlacementTool::SlotCenterToCenter
            )
        {
            self.midpoint_vertex = self
                .cursor_vertex
                .filter(|(at, _)| *at == point)
                .map(|(_, id)| id);
        }
    }

    pub(super) fn bind_midpoint_vertex(&self, recipe: &mut SketchPlacementRecipe) {
        if let Some(id) = self.midpoint_vertex {
            let index = match self.tool {
                crate::SketchPlacementTool::SlotCenterToCenter => 5,
                _ => 2,
            };
            recipe.picked_points.insert(index, id);
        }
    }

    pub(super) fn midpoint_line_end(&self, pointer: [f64; 2]) -> [f64; 2] {
        let Some(center) = self.accepted.first().copied() else {
            return pointer;
        };
        let delta = [pointer[0] - center[0], pointer[1] - center[1]];
        let [length, angle, _] = self.fields.typed_values();
        if length.is_none() && angle.is_none() {
            return pointer;
        }
        let direction = angle.unwrap_or_else(|| delta[1].atan2(delta[0]));
        let radius = length.map_or_else(|| delta[0].hypot(delta[1]), |value| value / 2.);
        [
            center[0] + radius * direction.cos(),
            center[1] + radius * direction.sin(),
        ]
    }
}
