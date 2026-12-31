// SPDX-License-Identifier: GPL-2.0-only
//! What the open sketch tells about the item below the pointer while no command takes the clicks
//! (#4430).

use super::DesktopRuntime;
use oblikovati_api::types::SketchEntityKind;
use oblikovati_gui::GuiSketchPickCue;
use oblikovati_workspace::DocumentFiles;

/// A place on the sketch, and the distance around it that a click reaches.
type Aperture = ([f64; 2], f64);

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// A point is small, thus a cue names it before the click. A selection has its own cue.
    pub(super) fn cue_of_pointed_point(
        &self,
        pixel: Option<[i32; 2]>,
        place: Option<Aperture>,
    ) -> Option<GuiSketchPickCue> {
        let kind = self.idle_item_at(place?)?;
        if !super::sketch_pick_cue::is_point(&kind) || self.has_selected_sketch_items() {
            return None;
        }
        Some(GuiSketchPickCue {
            pixel: pixel?,
            candidates: vec![format!("1. Point ({})", self.open_sketch_name())],
            active: 0,
            list_open: false,
        })
    }

    fn has_selected_sketch_items(&self) -> bool {
        let workspace = &self.workspace;
        !workspace.selected_sketch_entities().is_empty()
            || !workspace.selected_sketch_constraints().is_empty()
            || !workspace.selected_spline_parts().is_empty()
            || !workspace.selected_sketch_blocks().is_empty()
            || !workspace.selected_open_images().is_empty()
    }

    fn idle_item_at(&self, (point, radius): Aperture) -> Option<SketchEntityKind> {
        if self.active_sketch_tool().is_some() || self.frame.sketch_move.is_some() {
            return None;
        }
        let near = self.workspace.sketch_entities_near(point, radius);
        near.into_iter().next().map(|(_, kind)| kind)
    }
}
