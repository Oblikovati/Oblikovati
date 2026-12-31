// SPDX-License-Identifier: GPL-2.0-only
//! The lines and the names of the add-in gizmos over the view (#4423).

use crate::{GuiFrameRequest, color_scheme_state::minimum_contrast};
use imgui::StyleColor;

const THICKNESS: f32 = 2.5;
const LABEL_GAP: f32 = 8.0;
/// The background is larger than its text by this number of pixels on each side.
const BACKING: f32 = 3.0;

/// Window pixels, a color, and a name at the first pixel.
type NamedLine = (Vec<[i32; 2]>, [f32; 4], String);

/// The lines come in window pixels, because the host owns the camera. They are above the model
/// and below all panels.
pub(crate) fn draw_gizmo_lines(ui: &imgui::Ui, request: &GuiFrameRequest) {
    let scale = request.layout_scale();
    for line in &request.commands.gizmo_lines {
        draw_line(ui, line, (scale, false));
    }
    for line in &request.commands.backed_labels {
        draw_line(ui, line, (scale, true));
    }
}

fn draw_line(
    ui: &imgui::Ui,
    (pixels, color, label): &NamedLine,
    (scale, is_backed): ([f32; 2], bool),
) {
    let list = ui.get_background_draw_list();
    let place = |pixel: &[i32; 2]| [0, 1].map(|axis| pixel[axis] as f32 / scale[axis]);
    let points: Vec<[f32; 2]> = pixels.iter().map(place).collect();
    for ends in points.windows(2) {
        let line = list.add_line(ends[0], ends[1], *color);
        line.thickness(THICKNESS).build();
    }
    if let Some([x, y]) = points.first().filter(|_| !label.is_empty()) {
        let at = [x + LABEL_GAP, y + LABEL_GAP];
        draw_label((ui, &list), (label, *color), at, is_backed);
    }
}

/// Only one draw list of the background can exist at a time, thus the caller gives it.
fn draw_label(
    (ui, list): (&imgui::Ui, &imgui::DrawListMut<'_>),
    (label, color): (&str, [f32; 4]),
    at: [f32; 2],
    is_backed: bool,
) {
    let [width, height] = ui.calc_text_size(label);
    let bounds = [at[0], at[1], at[0] + width, at[1] + height];
    if is_backed {
        let [low, high] = [[at[0] - BACKING, at[1]], [bounds[2] + BACKING, bounds[3]]];
        let theme = [StyleColor::WindowBg, StyleColor::Text].map(|item| ui.style_color(item));
        let backing = list.add_rect(low, high, backing_color(color, theme));
        backing.filled(true).rounding(BACKING).build();
    }
    list.add_text(at, color, label);
    crate::declarative::accessible_values::record_annotation(label, "", bounds, None);
}

/// The color of the `theme` on which `ink` is easier to read.
fn backing_color(ink: [f32; 4], theme: [[f32; 4]; 2]) -> [f32; 4] {
    let contrast = |[r, g, b, _]: [f32; 4]| {
        let surface = crate::color_scheme_state::luminance([r, g, b]);
        minimum_contrast([ink[0], ink[1], ink[2]], [surface; 2])
    };
    let [first, second] = theme;
    if contrast(first) >= contrast(second) {
        first
    } else {
        second
    }
}

#[cfg(test)]
#[path = "gizmo_lines_tests.rs"]
mod tests;
