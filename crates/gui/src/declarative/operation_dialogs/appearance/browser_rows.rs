// SPDX-License-Identifier: GPL-2.0-only
//! The headings and the rows of the Appearance Browser.

use super::{super::text_fit, picture};
use crate::accessible_controls::AccessibleControls;
use imgui::{MouseButton, SelectableFlags, Ui};
use oblikovati_command_core::AppearanceRow;

const THUMBNAIL: f32 = 24.;
const TEXT_LEFT: f32 = 36.;

pub(super) fn title(ui: &Ui, title: &str, known: &[&AppearanceRow], search: &str) {
    ui.separator();
    ui.plain_text(title);
    let query = search.trim();
    let state = match known.len() {
        0 if query.is_empty() => "No results".to_owned(),
        0 => not_found(ui, query),
        count => format!("({count})"),
    };
    text_fit::same_line_if_fits(ui, ui.calc_text_size(&state)[0]);
    ui.muted_text(state);
}

/// A long search gets the ellipsis, because the end of the sentence tells the result.
fn not_found(ui: &Ui, query: &str) -> String {
    let rest = ui.calc_text_size("\"\" not found")[0];
    let room = ui.content_region_avail()[0] - rest;
    format!("\"{}\" not found", text_fit::elided(ui, query, room))
}

/// What the pointer did on one row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RowPress {
    Nothing,
    Choose,
    Menu,
}

fn press_of(ui: &Ui, is_chosen: bool) -> RowPress {
    if is_chosen {
        return RowPress::Choose;
    }
    let is_menu = ui.is_item_hovered() && ui.is_mouse_clicked(MouseButton::Right);
    if is_menu {
        RowPress::Menu
    } else {
        RowPress::Nothing
    }
}

fn caption(ui: &Ui, text: &str) {
    let room = ui.content_region_avail()[0];
    ui.plain_text(text_fit::elided(ui, text, room));
}

/// One row: the picture, the name, and the facts. The choice has the name, thus its text is clear.
pub(super) fn row(ui: &Ui, item: &AppearanceRow, is_selected: bool) -> RowPress {
    let origin = ui.cursor_pos();
    let choice = ui.choice_row_config(format!("{}##row", item.name));
    let choice = choice.flags(SelectableFlags::ALLOW_DOUBLE_CLICK);
    let choice = choice.selected(is_selected).size([0., THUMBNAIL]);
    let clear = ui.push_style_color(imgui::StyleColor::Text, [0.; 4]);
    let press = press_of(ui, choice.build());
    drop(clear);
    let facts = format!("{}, {}", item.kind, item.category);
    let role = crate::GuiAccessibleRole::ListItem;
    crate::declarative::accessible_values::record_last_value(ui, role, &item.name, &facts, true);
    let next = ui.cursor_pos();
    ui.set_cursor_pos(origin);
    picture::draw(ui, &item.picture, [THUMBNAIL; 2]);
    ui.set_cursor_pos([origin[0] + TEXT_LEFT, origin[1] + 4.]);
    caption(ui, &format!("{}  ({facts})", item.name));
    ui.set_cursor_pos(next);
    press
}
