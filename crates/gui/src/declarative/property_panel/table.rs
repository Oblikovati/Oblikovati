// SPDX-License-Identifier: GPL-2.0-only
//! The button and the table of a property panel (#4424).

use super::PropertyPanelEvent;
use crate::{GuiAccessibleRole as Role, accessible_controls::AccessibleControls as _};
use imgui::{TableFlags, Ui};
use oblikovati_command_core::{PanelControlSpec, PanelValue};

/// More rows than this need a scroll bar.
const VISIBLE_ROWS: usize = 12;
const COLUMN_WIDTH: f32 = 120.;

pub(super) fn draw_button_or_table(
    ui: &Ui,
    control: &mut PanelControlSpec,
    events: &mut Vec<PropertyPanelEvent>,
) {
    match control {
        PanelControlSpec::Button { id, label, enabled } => {
            let _disabled = ui.begin_disabled(!*enabled);
            let clicked = ui.button(format!("{label}##btn-{id}"));
            crate::accessibility::record_last_item(ui, Role::Button, label, *enabled);
            if clicked {
                events.push(changed(id, PanelValue::Toggle(true)));
            }
        }
        PanelControlSpec::Note { text, .. } => {
            ui.plain_text_wrapped(&*text);
        }
        PanelControlSpec::Table {
            id,
            columns,
            rows,
            row_actions,
        } => draw_table(ui, (id, columns), rows, row_actions, events),
        _ => {}
    }
}

fn changed(field: &str, value: PanelValue) -> PropertyPanelEvent {
    PropertyPanelEvent::FieldChanged {
        field_id: field.to_owned(),
        value,
    }
}

fn draw_table(
    ui: &Ui,
    (id, columns): (&str, &[String]),
    rows: &mut [(String, Vec<PanelControlSpec>)],
    actions: &[String],
    events: &mut Vec<PropertyPanelEvent>,
) {
    let flags = TableFlags::BORDERS
        | TableFlags::ROW_BG
        | TableFlags::RESIZABLE
        | TableFlags::SCROLL_X
        | TableFlags::SCROLL_Y;
    let row = ui.frame_height() + 2. * ui.clone_style().cell_padding[1];
    // The last line has the horizontal scroll bar.
    let size = [0., (rows.len().min(VISIBLE_ROWS) + 2) as f32 * row];
    let (name, count) = (format!("##tbl-{id}"), columns.len().max(1));
    let table = crate::widget_abi::begin_table_with_sizing(ui, &name, count, flags, size, 0.);
    if table.is_none() {
        return;
    }
    ui.table_setup_scroll_freeze(1, 1);
    for column in columns {
        ui.table_setup_column(column);
    }
    ui.table_headers_row();
    for (row, cells) in rows {
        ui.table_next_row();
        for (title, cell) in columns.iter().zip(cells) {
            ui.table_next_column();
            draw_cell(ui, title, cell, events);
            draw_row_menu(ui, (row, cell.id()), actions, events);
        }
    }
}

/// A cell shows its value alone. The title of the column tells what it is, thus this title is the
/// name of the cell for assistive technology.
fn draw_cell(
    ui: &Ui,
    title: &str,
    cell: &mut PanelControlSpec,
    events: &mut Vec<PropertyPanelEvent>,
) {
    ui.set_next_item_width(COLUMN_WIDTH);
    match cell {
        PanelControlSpec::TextInput { id, value, .. } => {
            let edited = ui.input_text(format!("##{id}"), value).build();
            crate::accessibility::record_last_value(ui, Role::TextInput, title, value, true);
            if edited {
                events.push(changed(id, PanelValue::Text(value.clone())));
            }
        }
        PanelControlSpec::EnumChoice {
            id,
            options,
            selected,
            ..
        } => {
            if let Some(chosen) = draw_choice_cell(ui, (id, title), options, selected) {
                events.push(changed(id, PanelValue::Choice(chosen)));
            }
        }
        _ => {}
    }
}

fn draw_choice_cell(
    ui: &Ui,
    (id, title): (&str, &str),
    options: &[String],
    selected: &str,
) -> Option<String> {
    let list = ui.begin_combo(format!("##{id}"), selected);
    if list.is_none() {
        crate::accessibility::record_last_value(ui, Role::ListItem, title, selected, true);
    }
    let _list = list?;
    draw_options(ui, options).filter(|option| option != selected)
}

/// The rows of an open list. Assistive technology reads each row, thus it can also select it.
pub(super) fn draw_options(ui: &Ui, options: &[String]) -> Option<String> {
    let mut chosen = None;
    for option in options {
        if crate::accessibility::menu_item_enabled(ui, option, true) {
            chosen = Some(option.clone());
        }
    }
    chosen
}

fn draw_row_menu(
    ui: &Ui,
    (row, cell): (&str, &str),
    actions: &[String],
    events: &mut Vec<PropertyPanelEvent>,
) {
    let menu = format!("##menu-{cell}");
    if ui.is_item_hovered() && ui.is_mouse_clicked(imgui::MouseButton::Right) {
        ui.open_popup(&menu);
    }
    let Some(_menu) = ui.begin_popup(&menu) else {
        return;
    };
    for action in actions {
        if crate::accessibility::menu_item_enabled(ui, action, true) {
            events.push(changed(row, PanelValue::Choice(action.clone())));
        }
    }
}
