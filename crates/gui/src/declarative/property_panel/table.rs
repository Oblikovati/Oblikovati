// SPDX-License-Identifier: GPL-2.0-only
//! The button and the table of a property panel (#4424).

use super::PropertyPanelEvent;
use crate::accessible_controls::AccessibleControls as _;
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
            if ui.push_button(format!("{label}##btn-{id}")) {
                events.push(PropertyPanelEvent::changed(id, PanelValue::Toggle(true)));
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
    draw_rows(ui, columns, rows, actions, events);
}

fn draw_rows(
    ui: &Ui,
    columns: &[String],
    rows: &mut [(String, Vec<PanelControlSpec>)],
    actions: &[String],
    events: &mut Vec<PropertyPanelEvent>,
) {
    for (row, cells) in rows {
        ui.table_next_row();
        for (title, cell) in columns.iter().zip(cells) {
            ui.table_next_column();
            if let PanelControlSpec::Note { id, text } = &*cell {
                draw_note_cell(ui, (row, id), text, actions, events);
            } else {
                draw_cell(ui, title, cell, events);
            }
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
            draw_text_cell(ui, (id, title), value, events);
        }
        PanelControlSpec::EnumChoice {
            id,
            options,
            selected,
            ..
        } => {
            if let Some(chosen) = draw_choice_cell(ui, (id, title), options, selected) {
                events.push(PropertyPanelEvent::changed(id, PanelValue::Choice(chosen)));
            }
        }
        _ => {}
    }
}

fn draw_text_cell(
    ui: &Ui,
    (id, title): (&str, &str),
    value: &mut String,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let edited = ui.input_text(format!("##{id}"), value).build();
    ui.tell_field(title, value);
    if edited {
        let text = PanelValue::Text(value.clone());
        events.push(PropertyPanelEvent::changed(id, text));
    }
}

/// A row of notes is a list entry: a click does the first action of the row.
fn draw_note_cell(
    ui: &Ui,
    (row, id): (&str, &str),
    text: &str,
    actions: &[String],
    events: &mut Vec<PropertyPanelEvent>,
) {
    let is_clicked = ui.choice_row(format!("{text}##{id}"));
    if let Some(action) = actions.first().filter(|_| is_clicked) {
        events.push(PropertyPanelEvent::changed(
            row,
            PanelValue::Choice(action.clone()),
        ));
    }
}

fn draw_choice_cell(
    ui: &Ui,
    (id, title): (&str, &str),
    options: &[String],
    selected: &str,
) -> Option<String> {
    let list = ui.drop_list(format!("##{id}"), selected).name(title);
    let _list = list.open()?;
    let mut chosen = None;
    for option in options {
        if crate::accessibility::menu_item_enabled(ui, option, true) {
            chosen = Some(option.clone());
        }
    }
    chosen.filter(|option| option != selected)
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
    let Some(_menu) = ui.popup_menu(&menu) else {
        return;
    };
    for action in actions {
        if crate::accessibility::menu_item_enabled(ui, action, true) {
            events.push(PropertyPanelEvent::changed(
                row,
                PanelValue::Choice(action.clone()),
            ));
        }
    }
}
