// SPDX-License-Identifier: GPL-2.0-only
//! The window that the user drags around entities of the open sketch (#4429).

use crate::{GuiFrameRequest, declarative::sheet_canvas::dashes};
use imgui::StyleColor;

const FILL_ALPHA: f32 = 0.12;
/// Length of a dash and of the space after it, in points.
const DASH: [f32; 2] = [6., 4.];

/// A drag from a free place of the sketch, in window pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiSelectionWindow {
    /// The place of the press and the place of the pointer.
    pub corners: [[i32; 2]; 2],
    /// The window takes also the entities that cross its border.
    pub crossing: bool,
}

/// The window is above the model and below all panels. Its border tells which entities it takes:
/// a full line only complete ones, a broken line also those that cross it.
pub(crate) fn draw(ui: &imgui::Ui, request: &GuiFrameRequest) {
    draw_lasso(ui, request);
    let Some(window) = request.commands.selection_window else {
        return;
    };
    let scale = request.layout_scale();
    let [from, to] = window.corners.map(|corner| in_points(corner, scale));
    let low = [from[0].min(to[0]), from[1].min(to[1])];
    let high = [from[0].max(to[0]), from[1].max(to[1])];
    let bounds = [low[0], low[1], high[0], high[1]];
    let name = match window.crossing {
        true => "Crossing Window",
        false => "Selection Window",
    };
    crate::declarative::accessible_values::record_annotation(name, "", bounds, None);
    draw_window(ui, [low, high], window.crossing);
}

fn in_points(pixel: [i32; 2], scale: [f32; 2]) -> [f32; 2] {
    [0, 1].map(|axis| pixel[axis] as f32 / scale[axis])
}

/// The line that the pointer drew, and a broken line from its end to its start.
fn draw_lasso(ui: &imgui::Ui, request: &GuiFrameRequest) {
    let scale = request.layout_scale();
    let line = request.commands.selection_lasso.iter();
    let line: Vec<_> = line.map(|pixel| in_points(*pixel, scale)).collect();
    let [Some(first), Some(last)] = [line.first(), line.last()] else {
        return;
    };
    let color = ui.style_color(StyleColor::CheckMark);
    let list = ui.get_background_draw_list();
    for ends in line.windows(2) {
        list.add_line(ends[0], ends[1], color).build();
    }
    for [start, end] in dashes(&[*last, *first], DASH) {
        list.add_line(start, end, color).build();
    }
}

fn draw_window(ui: &imgui::Ui, [low, high]: [[f32; 2]; 2], crossing: bool) {
    let [red, green, blue, alpha] = ui.style_color(StyleColor::CheckMark);
    let border = [red, green, blue, alpha];
    let list = ui.get_background_draw_list();
    let fill = [red, green, blue, FILL_ALPHA];
    list.add_rect(low, high, fill).filled(true).build();
    if !crossing {
        list.add_rect(low, high, border).build();
        return;
    }
    let corners = [low, [high[0], low[1]], high, [low[0], high[1]], low];
    for [start, end] in dashes(&corners, DASH) {
        list.add_line(start, end, border).build();
    }
}
