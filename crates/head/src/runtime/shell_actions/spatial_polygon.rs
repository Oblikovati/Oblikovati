// SPDX-License-Identifier: GPL-2.0-only
//! The control polygon of a spline in the open 3D sketch (#4430).

use crate::runtime::{DesktopRuntime, model_selection::ClickMode};
use oblikovati_foundation::SketchLocalEntityId;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Show or hide the control polygon of the spline that is selected, or that has the selected
    /// vertex.
    pub(super) fn toggle_spatial_polygon_visibility(&mut self) -> Result<(), String> {
        if self.open_spatial_sketch().is_none() {
            return Err("Polygon Visibility: expected an open 3D sketch".into());
        }
        let mut items = self.selected_model_items().iter();
        let id = items.find_map(|item| item.rsplit_once(':')?.1.parse().ok());
        if let Some(id) = id {
            let changed = self.workspace.toggle_spatial_polygon_visibility(id);
            if changed.map_err(|cause| cause.to_string())? {
                self.deselect_hidden_spline_vertices();
                self.sync_display_from_workspace()?;
            }
        }
        self.status_message = "Ready".into();
        Ok(())
    }

    /// The mark of a selected vertex stayed alone in the view after the polygon went away (#4430).
    fn deselect_hidden_spline_vertices(&mut self) {
        let items = self.selected_model_items().iter();
        let hidden = items.filter(|item| self.is_hidden_spline_vertex(item));
        let hidden: Vec<String> = hidden.cloned().collect();
        for vertex in hidden {
            self.frame.spatial_pick = None;
            self.click_model_item(vertex, ClickMode::Toggle);
        }
    }

    fn is_hidden_spline_vertex(&self, item: &str) -> bool {
        let id = item.strip_prefix("point:").and_then(|id| id.parse().ok());
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let sketches = part.map(|part| part.document().sketches().spatial_sketches());
        let mut sketches = sketches.unwrap_or_default().iter();
        let sketch = sketches.find(|sketch| sketch.editing());
        let vertex = id.map(SketchLocalEntityId).zip(sketch);
        vertex.is_some_and(|(id, sketch)| sketch.is_hidden_spline_interior_vertex(id))
    }
}
