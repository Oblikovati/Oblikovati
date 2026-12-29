// SPDX-License-Identifier: GPL-2.0-only
//! Rows that stay complete in a narrow panel: text gets an ellipsis, and controls take a new line.

use imgui::Ui;

/// A field that is narrower than this shows no useful text.
const LEAST_FIELD: f32 = 60.;

/// The text that fits in a width; three dots show that the end is not there.
/// Example: `elided(ui, "Material Library", 60.)` gives `"Mater..."`.
pub(super) fn elided(ui: &Ui, text: &str, width: f32) -> String {
    let fits = |text: &str| ui.calc_text_size(text)[0] <= width + 0.5;
    if fits(text) {
        return text.to_owned();
    }
    let ends: Vec<usize> = text.char_indices().map(|(index, _)| index).collect();
    let short = |end: usize| format!("{}...", text[..end].trim_end());
    let count = ends.partition_point(|&end| fits(&short(end)));
    short(count.checked_sub(1).map_or(0, |last| ends[last]))
}

/// The width of a button with this text.
pub(super) fn button_width(ui: &Ui, text: &str) -> f32 {
    ui.calc_text_size(text)[0] + 2. * ui.clone_style().frame_padding[0]
}

/// The width of a field that leaves room for the control of width `next` after it.
/// Example: `field_width(ui, 210., button_width(ui, "Clear"))`.
pub(super) fn field_width(ui: &Ui, wanted: f32, next: f32) -> f32 {
    let gap = ui.clone_style().item_spacing[0];
    let room = ui.content_region_avail()[0] - next - gap;
    wanted.min(room).max(LEAST_FIELD)
}

/// Put the next control after the last one, or on a new line when it has no room there.
/// Example: `same_line_if_fits(ui, button_width(ui, "Close"))`.
pub(super) fn same_line_if_fits(ui: &Ui, width: f32) {
    ui.same_line();
    if ui.content_region_avail()[0] < width {
        ui.new_line();
    }
}

#[cfg(test)]
#[path = "text_fit_tests.rs"]
mod tests;
