// SPDX-License-Identifier: GPL-2.0-only
//! The headings and the rows of the Appearance Browser.

use super::{super::text_fit, picture};
use crate::accessible_controls::AccessibleControls;
use imgui::{MouseButton, SelectableFlags, Ui};
use oblikovati_command_core::AppearanceRow;

/// The room between the picture and the name.
const GAP: f32 = 12.;

pub(super) fn title(ui: &Ui, title: &str, count: usize, search: &str) {
    ui.separator();
    ui.plain_text(title);
    let query = search.trim();
    let state = match count {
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
    // The press closes a menu that is open on another row, thus only the release finds this row.
    if ui.is_item_hovered() && ui.is_mouse_released(MouseButton::Right) {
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
pub(super) fn row(ui: &Ui, item: &AppearanceRow, (side, is_selected): (f32, bool)) -> RowPress {
    let height = side.max(ui.text_line_height());
    let origin = ui.cursor_pos();
    let facts = format!("{}, {}", item.kind, item.category);
    let press = row_choice(ui, item, &facts, (height, is_selected));
    let next = ui.cursor_pos();
    ui.set_cursor_pos(origin);
    if side > 0. {
        picture::draw(ui, &item.picture, [side; 2]);
    }
    let middle = 0.5 * (height - ui.text_line_height());
    ui.set_cursor_pos([origin[0] + side + GAP, origin[1] + middle]);
    caption(ui, &format!("{}  ({facts})", item.name));
    ui.set_cursor_pos(next);
    press
}

fn row_choice(
    ui: &Ui,
    item: &AppearanceRow,
    facts: &str,
    (height, is_selected): (f32, bool),
) -> RowPress {
    let choice = ui.choice_row_config(format!("{}##row", item.name));
    let choice = choice.flags(SelectableFlags::ALLOW_DOUBLE_CLICK);
    let choice = choice.selected(is_selected).size([0., height]);
    let clear = ui.push_style_color(imgui::StyleColor::Text, [0.; 4]);
    let press = press_of(ui, choice.build());
    drop(clear);
    let role = crate::GuiAccessibleRole::ListItem;
    crate::declarative::accessible_values::record_last_value(ui, role, &item.name, facts, true);
    press
}
