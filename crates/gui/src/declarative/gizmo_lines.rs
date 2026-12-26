// SPDX-License-Identifier: GPL-2.0-only
//! The lines and the names of the add-in gizmos over the view (#4423).

use crate::GuiFrameRequest;

const THICKNESS: f32 = 2.5;
const LABEL_GAP: f32 = 8.0;

/// The lines come in window pixels, because the host owns the camera. They are above the model
/// and below all panels.
pub(crate) fn draw_gizmo_lines(ui: &imgui::Ui, request: &GuiFrameRequest) {
    let scale = request.layout_scale();
    let list = ui.get_background_draw_list();
    for (pixels, color, label) in &request.commands.gizmo_lines {
        let place = |pixel: &[i32; 2]| [0, 1].map(|axis| pixel[axis] as f32 / scale[axis]);
        let points: Vec<[f32; 2]> = pixels.iter().map(place).collect();
        for ends in points.windows(2) {
            let line = list.add_line(ends[0], ends[1], *color);
            line.thickness(THICKNESS).build();
        }
        if let Some([x, y]) = points.first().filter(|_| !label.is_empty()) {
            let at = [x + LABEL_GAP, y + LABEL_GAP];
            list.add_text(at, *color, label);
            let [width, height] = ui.calc_text_size(label);
            let bounds = [at[0], at[1], at[0] + width, at[1] + height];
            crate::declarative::accessible_values::record_annotation(label, "", bounds, None);
        }
    }
}
