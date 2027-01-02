// SPDX-License-Identifier: GPL-2.0-only
//! Where the window puts the small toolbar of the selected items (#4439), and their outlines and
//! face colors.

mod face_tint;

use super::{
    DesktopRuntime,
    locators::LOCATOR,
    object_looks::camera_icons::CAMERA,
    pick_tools::{LIGHT, is_cv},
};
use oblikovati_api::types::WIREFRAME_NO_HIDDEN_EDGES;
use oblikovati_command_core::ModelItem;
use oblikovati_foundation::DocumentId;
use oblikovati_gui::GuiCommandState;
use oblikovati_workspace::DocumentFiles;
use std::{collections::BTreeMap, sync::Arc};

pub(super) type OutlineLines = Arc<[[[f64; 3]; 2]]>;

/// Outlines of one document state. The overlay and the toolbar use the same lines, and a failure
/// is kept too, because a new try in each frame gives the same failure.
#[derive(Default)]
pub(super) struct ItemOutlines {
    state: Option<(DocumentId, u64)>,
    lines: BTreeMap<String, Result<OutlineLines, String>>,
    /// The colors in the scene do not end with the document state.
    tint: face_tint::FaceTint,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The outline of an item in model space, from the cache when the document did not change.
    pub(super) fn outline_of(&mut self, item: &str) -> Result<OutlineLines, String> {
        let document = self.workspace.active_document();
        let state = document.map(|document| (document.id(), document.generation()));
        if self.frame.outlines.state != state {
            let tint = std::mem::take(&mut self.frame.outlines.tint);
            self.frame.outlines = ItemOutlines {
                state,
                tint,
                ..ItemOutlines::default()
            };
        }
        if let Some(known) = self.frame.outlines.lines.get(item) {
            return known.clone();
        }
        let lines = self.read_outline(item).map(Arc::from);
        let known = &mut self.frame.outlines.lines;
        known.insert(item.to_owned(), lines.clone());
        lines
    }

    /// Hidden Line draws no color of a face, and the edge of the body would hide the outline.
    pub(super) fn lifts_outline(&self, item: &str) -> bool {
        let is_bare = self.workspace.display_mode() == WIREFRAME_NO_HIDDEN_EDGES;
        // A place on a surface is a cross in that surface, which would hide it (#4405).
        is_cv(item) || is_place(item) || is_bare && ModelItem::of(item).is_own_face()
    }

    /// A control vertex is a point, a light has no place in the view, and a locator draws itself.
    fn read_outline(&mut self, item: &str) -> Result<Vec<[[f64; 3]; 2]>, String> {
        if is_cv(item) {
            return Ok(vec![[self.vertex_place(item)?; 2]]);
        }
        if item.starts_with(LIGHT) || item.starts_with(LOCATOR) {
            return Ok(Vec::new());
        }
        if item.starts_with(CAMERA) {
            return Ok(self.camera_outline(item));
        }
        let lines = self.workspace.item_outline(item);
        lines.map_err(|cause| cause.to_string())
    }

    /// Read the outlines of the selected items before the window asks for their corner.
    pub(super) fn refresh_selected_outlines(&mut self) {
        for item in self.selected_model_items().to_vec() {
            // The overlay reports a failure; the toolbar only stays away.
            let _ = self.outline_of(&item);
        }
        self.refresh_face_tint();
    }

    /// The toolbar has no place while a panel takes the selected items.
    pub(super) fn apply_selection_place(&self, commands: &mut GuiCommandState) {
        let section_takes_faces = self.frame.section_view.session.is_some();
        if self.part_panel.is_active() || self.panel_takes_items() || section_takes_faces {
            return;
        }
        commands.selection_corner = self.selection_corner();
        commands.sketch_item_place = self.closed_sketch_item_place();
        let point = self.selected_face_point();
        commands.face_toolbar_anchor = point.and_then(|point| self.view_pixel(point));
    }

    /// Top left pixel of the box around the selected items.
    fn selection_corner(&self) -> Option<[i32; 2]> {
        let known = &self.frame.outlines.lines;
        let items = self.selected_model_items().iter();
        let outlines = items.filter_map(|item| known.get(item)?.as_ref().ok());
        let points = outlines.flat_map(|lines| lines.iter().flatten());
        let pixels = points.filter_map(|point| self.view_pixel(*point));
        pixels.reduce(|corner, pixel| [corner[0].min(pixel[0]), corner[1].min(pixel[1])])
    }

    pub(super) fn view_pixel(&self, point: [f64; 3]) -> Option<[i32; 2]> {
        let extent = self.frame.pick.extent.unwrap_or_default();
        let pixel = self.current_camera.model_pixel(point, extent);
        pixel.ok().flatten()
    }
}

/// The item is a place in the model, such as `1,0,2.5` in centimeters.
fn is_place(item: &str) -> bool {
    let parts: Vec<_> = item.split(',').map(|part| part.parse::<f64>()).collect();
    parts.len() == 3 && parts.iter().all(Result::is_ok)
}

#[cfg(test)]
#[path = "selection_presentation_tests.rs"]
mod tests;
