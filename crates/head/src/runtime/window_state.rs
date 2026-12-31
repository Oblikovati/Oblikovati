// SPDX-License-Identifier: GPL-2.0-only
//! What the status line, the title, and the menus must know about the document and the view (#4308).

use super::DesktopRuntime;
use oblikovati_foundation::convert_value;
use oblikovati_gui::GuiCommandState;
use oblikovati_viewport::{VIEWPORT_PROJECTION_MIN_NORMAL_COSINE, ViewportCamera};
use oblikovati_workspace::DocumentFiles;

/// The name of the text for the status line between the sizes of the fields.
pub(super) const STATUS_SIZES: &str = "status";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Call it after the document projection, which gives the units.
    pub(super) fn apply_window_state(&self, commands: &mut GuiCommandState) {
        let Some(document) = self.workspace.active_document() else {
            return;
        };
        commands.transaction_open = document.in_transaction();
        let edited = self.frame.edited_sketch;
        let edited = edited.filter(|sketch| sketch.document == document.id());
        commands.active_sketch = edited.map(|it| it.sketch);
        commands.active_spatial_sketch = self.edited_spatial_sketch();
        if let Some(part) = document.as_part() {
            commands.origin_visibility = part.document().origin_visibility().clone();
        }
        commands.selected_face_count = self.count_selected("face:");
        commands.selected_edge_count = self.count_selected("edge:");
        commands.viewport_zoom_percent = zoom_percent(self.current_camera.scale);
        commands.viewport_coordinates = self.sketch_coordinates(commands);
        commands.sketch_sizes = self.sketch_status_sizes();
        self.name_model_states(commands);
    }

    fn count_selected(&self, prefix: &str) -> usize {
        let items = self.selected_model_items().iter();
        items.filter(|item| item.starts_with(prefix)).count()
    }

    /// A part with one state has nothing to tell apart in its title.
    fn name_model_states(&self, commands: &mut GuiCommandState) {
        for (id, document) in self.workspace.documents() {
            let states = document
                .as_part()
                .map(|part| part.document().model_states());
            let Some(states) = states.filter(|states| states.list().len() > 1) else {
                continue;
            };
            if let Some(active) = states.active() {
                let name = active.name.clone();
                commands.document_model_states.insert(id.raw(), name);
            }
        }
    }

    /// A tool that ended has no sizes, but the preview can still have those of its last position.
    fn sketch_status_sizes(&self) -> Option<String> {
        self.active_sketch_tool()?;
        let sizes = self.frame.sketch_preview.sizes();
        sizes.get(STATUS_SIZES).cloned()
    }

    /// The position of the pointer on the plane of the open sketch, in the document units.
    fn sketch_coordinates(&self, commands: &GuiCommandState) -> Option<[f64; 2]> {
        let plane = self.known_sketch_plane()?;
        let (pixel, extent) = (self.cursor_over_model()?, self.frame.pick.extent?);
        let ray = self.current_camera.pixel_ray(pixel, extent).ok()?;
        let cosine = VIEWPORT_PROJECTION_MIN_NORMAL_COSINE;
        let point = plane
            .project_ray(ray.origin, ray.direction, cosine)
            .ok()??;
        let unit = &commands.document_units.as_ref()?.length_unit;
        let one_cm = convert_value(1., "cm", unit).ok()?;
        Some(point.map(|value| value * one_cm))
    }
}

/// 100 percent is the height of the view in a new window.
fn zoom_percent(scale: f64) -> Option<u64> {
    let percent = 100. * ViewportCamera::default().scale / scale;
    (percent.is_finite() && percent > 0.).then(|| percent.round().max(1.) as u64)
}
