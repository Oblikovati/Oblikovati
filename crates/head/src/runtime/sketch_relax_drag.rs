// SPDX-License-Identifier: GPL-2.0-only
//! The mouse drags the selected geometry of the open sketch while Relax Mode is on (#4430).
//!
//! Without Relax Mode a drag of an entity changes nothing: `sketch/mirror` 12 and
//! `sketch/spline-control-vertex` 18 record it.

use super::{DesktopRuntime, sketch_marks::DRAG_START_PIXELS, sketch_preview::render_plane};
use oblikovati_api::wire::PlanSketchMoveResult;
use oblikovati_command_core::SketchOverlaySampler;
use oblikovati_workspace::DocumentFiles;
use std::sync::Arc;

/// The held entities, and their displacement with the size of the pointer in centimeters.
type HeldGeometry = (Vec<u64>, ([f64; 2], f64));

/// The pointer is far enough from the press for a drag.
pub(super) fn is_drag(press: [i32; 2], position: [i32; 2]) -> bool {
    (0..2).any(|axis| (position[axis] - press[axis]).abs() >= DRAG_START_PIXELS)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The geometry that the pointer moves at `position`. Escape clears the selection, thus it
    /// also ends the drag.
    fn held_geometry(&mut self, position: [i32; 2]) -> Option<HeldGeometry> {
        let press = self.frame.sketch_input.entity_press?;
        if !is_drag(press, position) || !self.workspace.sketch_relax_mode_is_on() {
            return None;
        }
        let entities = self.workspace.selected_sketch_entities();
        let (from, _) = self.sketch_position(press).ok()?;
        let (to, reach) = self.sketch_position(position).ok()?;
        let by = [to[0] - from[0], to[1] - from[1]];
        (!entities.is_empty()).then_some((entities, (by, reach)))
    }

    /// The strokes of the held geometry at the pointer.
    pub(super) fn held_geometry_strokes(&mut self) -> Option<Arc<dyn SketchOverlaySampler>> {
        let position = self.sketch_cursor()?;
        let (entities, by) = self.held_geometry(position)?;
        let plane = render_plane(self.edited_sketch_plane().ok()?);
        self.workspace.preview_sketch_drag(&entities, by, plane)
    }

    /// Leave the held geometry at `position`. False when the pointer holds none.
    pub(super) fn drop_held_geometry(&mut self, position: [i32; 2]) -> bool {
        let Some((entities, by)) = self.held_geometry(position) else {
            return false;
        };
        let dropped = self.workspace.drag_sketch_entities(&entities, by);
        self.workspace.clear_selection();
        let told = match dropped {
            Ok(changes) => self
                .sync_display_from_workspace()
                .map(|_| relaxed_text(&changes)),
            Err(cause) => Err(cause.to_string()),
        };
        self.status_message = told.unwrap_or_else(|cause| cause);
        self.frame.scene_dirty = true;
        true
    }
}

/// The user must see which relations are gone and which dimensions have a new value.
fn relaxed_text(changes: &PlanSketchMoveResult) -> String {
    let removed = changes.geometric.iter().flatten();
    let removed: Vec<_> = removed.map(|relation| relation.kind.as_str()).collect();
    let sizes = changes.dimensions.iter().flatten();
    let sizes: Vec<_> = sizes.map(|size| size.after_expression.as_str()).collect();
    let mut text = "Moved the geometry".to_owned();
    if !removed.is_empty() {
        text += &format!("; removed {}", removed.join(", "));
    }
    if !sizes.is_empty() {
        text += &format!("; new dimension values {}", sizes.join(", "));
    }
    text
}
