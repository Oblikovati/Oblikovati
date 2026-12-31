// SPDX-License-Identifier: GPL-2.0-only
//! The mark of a feature that did not build, and the tip that gives the reason (#4405).
use crate::{GuiBrowserFeature, accessible_controls::AccessibleControls};
use imgui::Ui;

/// The side of the picture before the name of a row.
const PICTURE: f32 = 16.;
const WHITE: [f32; 4] = [1.; 4];

/// Mark the picture at `corner` when the feature has a problem. The sign has a form of its own,
/// thus it does not depend on its color.
pub(super) fn draw(ui: &Ui, feature: &GuiBrowserFeature, corner: [f32; 2]) {
    let Some(problem) = feature.problem.as_deref() else {
        return;
    };
    let top = corner[1] + (ui.text_line_height() - PICTURE) * 0.5;
    let picture = [corner[0], top];
    draw_sign(ui, picture);
    let end = picture.map(|start| start + PICTURE);
    let name = format!("Problem ({})", feature.name);
    let bounds = [picture[0], picture[1], end[0], end[1]];
    crate::declarative::accessible_values::record_annotation(&name, problem, bounds, None);
    if ui.is_item_hovered() && ui.is_mouse_hovering_rect(picture, end) {
        ui.tip_text(problem);
    }
}

/// A red triangle with an exclamation mark over the lower right part of the picture.
fn draw_sign(ui: &Ui, [left, top]: [f32; 2]) {
    let [right, bottom] = [left + PICTURE + 1., top + PICTURE + 1.];
    let middle = right - 5.5;
    let red = crate::theme::error_accent(ui);
    let draw = ui.get_window_draw_list();
    draw.add_triangle(
        [middle, bottom - 11.],
        [right, bottom],
        [right - 11., bottom],
        red,
    )
    .filled(true)
    .build();
    for line in [[bottom - 7.5, bottom - 4.], [bottom - 2.5, bottom - 1.]] {
        draw.add_line([middle, line[0]], [middle, line[1]], WHITE)
            .thickness(1.5)
            .build();
    }
}
