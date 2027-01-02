// SPDX-License-Identifier: GPL-2.0-only
//! The text with its looks. The text area can show only one look.

use super::rich_text::{GuiRichText, GuiTextRun};
use crate::GuiAccessibleRole as Role;
use crate::accessible_controls::AccessibleControls;
use crate::declarative::accessible_values::record_last_value;
use imgui::{StyleColor, Ui};

const FIELD_SHADE: [f32; 4] = [0.5, 0.5, 0.5, 0.35];

/// Show the rows of `text`. A `row_pitch` of 2 gives each row the height of two rows.
pub(super) fn formatted(ui: &Ui, text: &GuiRichText, row_pitch: f32) {
    let mut starts_line = true;
    for run in &text.runs {
        for (index, piece) in run.text.split('\n').enumerate() {
            starts_line |= index > 0;
            if piece.is_empty() {
                continue;
            }
            match std::mem::take(&mut starts_line) {
                true => lead_row(ui, row_pitch),
                false => ui.same_line_with_spacing(0., 0.),
            }
            styled_piece(ui, piece, run);
        }
    }
}

/// The letters stand at the bottom of their row, thus the additional room is above them.
fn lead_row(ui: &Ui, row_pitch: f32) {
    let [x, y] = ui.cursor_pos();
    let room = (row_pitch - 1.0) * ui.text_line_height_with_spacing();
    ui.set_cursor_pos([x, y + room.max(0.0)]);
}

fn styled_piece(ui: &Ui, piece: &str, run: &GuiTextRun) {
    let face = crate::ui_scale::sketch_content_font(ui, run.bold, run.italic);
    let _face = face.map(|face| ui.push_font(face));
    if run.field.is_some() {
        shade(ui, piece);
    }
    let color = run.color.map(|[r, g, b]| {
        let color = imgui::ImColor32::from_rgb(r, g, b).to_rgba_f32s();
        crate::widget_abi::push_style_color(ui, StyleColor::Text, color)
    });
    ui.plain_text(piece);
    let style = style_name(run.bold, run.italic);
    record_last_value(ui, Role::StaticText, piece, style, true);
    draw_lines(ui, run);
    drop(color);
}

/// The host writes the letters of a live value, thus they have a background.
fn shade(ui: &Ui, piece: &str) {
    let [x, y] = ui.cursor_screen_pos();
    let [width, height] = ui.calc_text_size(piece);
    let end = [x + width, y + height];
    crate::widget_abi::filled_rect(ui, [x, y], end, FIELD_SHADE.into());
}

/// The lines below and through the piece that was drawn last.
fn draw_lines(ui: &Ui, run: &GuiTextRun) {
    let ([left, top], [right, bottom]) = (ui.item_rect_min(), ui.item_rect_max());
    let color = ui.style_color(StyleColor::Text);
    let line = |y: f32| crate::widget_abi::line(ui, [left, y], [right, y], color);
    if run.underline {
        line(bottom - 1.);
    }
    if run.strike_through {
        line(0.5 * (top + bottom));
    }
}

/// The name of a style for a reader that cannot see the letters.
pub(crate) fn style_name(bold: bool, italic: bool) -> &'static str {
    match (bold, italic) {
        (true, true) => "bold italic",
        (true, false) => "bold",
        (false, true) => "italic",
        (false, false) => "regular",
    }
}
