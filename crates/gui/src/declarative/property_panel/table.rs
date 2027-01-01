// SPDX-License-Identifier: GPL-2.0-only
//! The button and the table of a property panel (#4424).

use super::{PropertyPanelEvent, inputs::FieldStates, table_titles::draw_titles};
use crate::accessibility::record_input;
use crate::accessible_controls::AccessibleControls as _;
use imgui::{ListClipper, TableFlags, Ui};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use std::cell::Cell;

thread_local! {
    static FRAME_TABLE_CELL_ACTIVE: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn reset_frame_cell_active() {
    FRAME_TABLE_CELL_ACTIVE.with(|flag| flag.set(false));
}

pub(super) fn frame_cell_active() -> bool {
    FRAME_TABLE_CELL_ACTIVE.with(Cell::get)
}

/// More rows than this need a scroll bar.
const VISIBLE_ROWS: usize = 12;
/// A table with more rows than this draws only the ones that are in view (#4405).
const MOST_DRAWN_ROWS: usize = 200;
const COLUMN_WIDTH: f32 = 120.;

pub(super) fn draw_button_or_note(
    ui: &Ui,
    control: &mut PanelControlSpec,
    events: &mut Vec<PropertyPanelEvent>,
) {
    match control {
        PanelControlSpec::Button { id, label, enabled } => {
            draw_button(ui, id, label, *enabled, events)
        }
        PanelControlSpec::Note { text, .. } => ui.plain_text_wrapped(&*text),
        _ => {}
    }
}

/// A button that does the same as OK is drawn as the OK button, thus the two cannot differ (#4405).
pub(super) fn draw_accept_button(
    ui: &Ui,
    control: &PanelControlSpec,
    can_ok: bool,
    events: &mut Vec<PropertyPanelEvent>,
) -> bool {
    let PanelControlSpec::Button { id, label, .. } = control else {
        return false;
    };
    let Some((enabled, made)) = answer_of(id, can_ok) else {
        return false;
    };
    let _disabled = ui.begin_disabled(!enabled);
    if ui.push_button(format!("{label}##btn-{id}")) {
        events.extend(made);
    }
    true
}

/// Whether the panel has a button that shows the result.
pub(super) fn has_preview_button(spec: &PropertyPanelSpec) -> bool {
    let mut controls = spec.sections.iter().flat_map(|section| &section.controls);
    controls.any(|control| control.id() == PanelControlSpec::PREVIEW)
}

/// Take the press of the button that shows the result. It changes the panel and no field.
pub(super) fn take_preview_press(events: &mut Vec<PropertyPanelEvent>) -> bool {
    let count = events.len();
    events.retain(|event| {
        !matches!(event, PropertyPanelEvent::FieldChanged { field_id, .. } if field_id == PanelControlSpec::PREVIEW)
    });
    events.len() < count
}

/// Whether a button that answers the panel is available, and the events that it makes.
fn answer_of(id: &str, can_ok: bool) -> Option<(bool, Vec<PropertyPanelEvent>)> {
    let press = || PropertyPanelEvent::changed(id, PanelValue::Toggle(true));
    match id {
        PanelControlSpec::ACCEPT => Some((can_ok, vec![PropertyPanelEvent::Ok])),
        PanelControlSpec::ACCEPT_DELETE => Some((can_ok, vec![press(), PropertyPanelEvent::Ok])),
        PanelControlSpec::DONE if can_ok => Some((true, vec![PropertyPanelEvent::Ok])),
        PanelControlSpec::DONE => Some((true, vec![PropertyPanelEvent::Cancel])),
        _ => None,
    }
}

/// A table draws its cells itself, thus it must know which of them are disabled or refused (#4405).
pub(super) fn draw_table_control(
    ui: &Ui,
    control: &mut PanelControlSpec,
    fields: &FieldStates<'_>,
    events: &mut Vec<PropertyPanelEvent>,
) -> bool {
    let PanelControlSpec::Table {
        id,
        columns,
        rows,
        row_actions,
    } = control
    else {
        return false;
    };
    draw_table(ui, (id, columns), rows, (row_actions, fields), events);
    true
}

fn draw_button(
    ui: &Ui,
    id: &str,
    label: &str,
    enabled: bool,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let _disabled = ui.begin_disabled(!enabled);
    if ui.push_button(format!("{label}##btn-{id}")) {
        events.push(PropertyPanelEvent::changed(id, PanelValue::Toggle(true)));
    }
}

fn draw_table(
    ui: &Ui,
    (id, columns): (&str, &[String]),
    rows: &mut [(String, Vec<PanelControlSpec>)],
    states: (&[String], &FieldStates<'_>),
    events: &mut Vec<PropertyPanelEvent>,
) {
    let Some(_table) = begin_property_table(ui, id, columns.len(), rows.len()) else {
        return;
    };
    ui.table_setup_scroll_freeze(1, 1);
    for column in columns {
        ui.table_setup_column(column);
    }
    let order = states.1.sorted_tables.get(id);
    draw_titles(ui, (id, columns), order, events);
    draw_rows(ui, columns, rows, states, events);
}

fn begin_property_table<'ui>(
    ui: &'ui Ui,
    id: &str,
    column_count: usize,
    row_count: usize,
) -> Option<impl Drop + use<'ui>> {
    let flags = TableFlags::BORDERS
        | TableFlags::ROW_BG
        | TableFlags::RESIZABLE
        | TableFlags::SCROLL_X
        | TableFlags::SCROLL_Y;
    let row = ui.frame_height() + 2. * ui.clone_style().cell_padding[1];
    let size = [0., (row_count.min(VISIBLE_ROWS) + 2) as f32 * row];
    let (name, count) = (format!("##tbl-{id}"), column_count.max(1));
    crate::widget_abi::begin_table_with_sizing(ui, &name, count, flags, size, 0.)
}

fn draw_rows(
    ui: &Ui,
    columns: &[String],
    rows: &mut [(String, Vec<PanelControlSpec>)],
    states: (&[String], &FieldStates<'_>),
    events: &mut Vec<PropertyPanelEvent>,
) {
    if rows.len() <= MOST_DRAWN_ROWS {
        for row in rows {
            draw_row(ui, columns, row, states, events);
        }
        return;
    }
    let count = i32::try_from(rows.len()).unwrap_or(i32::MAX);
    for index in ListClipper::new(count).begin(ui).iter() {
        draw_row(ui, columns, &mut rows[index as usize], states, events);
    }
}

fn draw_row(
    ui: &Ui,
    columns: &[String],
    (row, cells): &mut (String, Vec<PanelControlSpec>),
    (actions, fields): (&[String], &FieldStates<'_>),
    events: &mut Vec<PropertyPanelEvent>,
) {
    ui.table_next_row();
    for (title, cell) in columns.iter().zip(cells) {
        ui.table_next_column();
        let _red = fields.refusal_color(ui, cell.id());
        if let PanelControlSpec::Note { id, text } = &*cell {
            draw_note_cell(ui, (row, id), text, actions, events);
        } else {
            let is_enabled = !fields.disabled.contains(cell.id());
            draw_cell(ui, (title, is_enabled), cell, events);
        }
        draw_row_menu(ui, (row, cell.id()), actions, events);
    }
}

/// A cell shows its value alone. The title of the column tells what it is, thus this title is the
/// name of the cell for assistive technology.
fn draw_cell(
    ui: &Ui,
    (title, is_enabled): (&str, bool),
    cell: &mut PanelControlSpec,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let _off = ui.begin_disabled(!is_enabled);
    match cell {
        PanelControlSpec::TextInput { id, value, .. } => {
            draw_text_cell(ui, (id, title, is_enabled), value, events);
        }
        PanelControlSpec::EnumChoice {
            id,
            options,
            selected,
            ..
        } => draw_choice_cell(ui, (id, title, is_enabled), (options, selected), events),
        _ => {}
    }
}

fn draw_text_cell(
    ui: &Ui,
    (id, title, is_enabled): (&str, &str, bool),
    value: &mut String,
    events: &mut Vec<PropertyPanelEvent>,
) {
    ui.set_next_item_width(COLUMN_WIDTH);
    let edited = ui.input_text(format!("##{id}"), value).build();
    if ui.is_item_activated() {
        FRAME_TABLE_CELL_ACTIVE.with(|flag| flag.set(true));
    }
    record_input(ui, title, value, is_enabled);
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
    (id, title, is_enabled): (&str, &str, bool),
    (options, selected): (&[String], &str),
    events: &mut Vec<PropertyPanelEvent>,
) {
    ui.set_next_item_width(COLUMN_WIDTH);
    let list = ui.drop_list(format!("##{id}"), selected).name(title);
    let Some(_list) = list.enabled(is_enabled).open() else {
        return;
    };
    for option in options {
        let is_chosen = crate::accessibility::menu_item_enabled(ui, option, true);
        if is_chosen && option != selected {
            let chosen = PanelValue::Choice(option.clone());
            events.push(PropertyPanelEvent::changed(id, chosen));
        }
    }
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
            let val = PanelValue::Choice(action.clone());
            events.push(PropertyPanelEvent::changed(row, val));
        }
    }
}
