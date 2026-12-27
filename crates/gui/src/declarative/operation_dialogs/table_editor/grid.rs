// SPDX-License-Identifier: GPL-2.0-only
//! The grid of the Table Editor: a head for each column, a selector for each row, and the cells.

use super::dialogs::Dialog;
use super::{Draft, Table};
use crate::accessible_controls::AccessibleControls;
use crate::declarative::view_models::drawing::GuiTableRowDefinition as RowDefinition;
use crate::{GuiAccessibleRole, widget_abi};
use imgui::{
    ListClipper, MouseButton, StyleColor, StyleVar, TableBgTarget, TableColumnFlags,
    TableColumnSetup, TableFlags, TableRowFlags, Ui,
};

const COLUMN_MENU: &str = "##table-column-menu";
const ROW_MENU: &str = "##table-row-menu";
/// The space between the toolbar and the heads.
const GAP: f32 = 15.;
const ROW: f32 = 26.;
/// The lines of the grid are one pixel wide.
const SELECTOR: f32 = 51.;
const COLUMN: f32 = 127.;
const HIDDEN: [f32; 4] = [0.5, 0.5, 0.5, 0.45];
const WRAP_LINE: f32 = 4.;

/// The column or the row whose menu is open.
#[derive(Default)]
pub(super) struct GridUi {
    column: usize,
    row: usize,
}

/// The place that the user clicked with the right button.
enum Clicked {
    Head(usize),
    Selector(usize),
}

impl GridUi {
    /// Draw the grid below the toolbar; the result is the dialog that the user opened.
    pub(super) fn draw(&mut self, ui: &Ui, draft: &mut Draft, footer: f32) -> Option<Dialog> {
        let [left, top] = ui.cursor_screen_pos();
        ui.set_cursor_screen_pos([left, top + GAP - ui.clone_style().item_spacing[1]]);
        match cells(ui, &mut draft.table, footer) {
            Some(Clicked::Head(column)) => {
                self.column = column;
                ui.open_popup(COLUMN_MENU);
            }
            Some(Clicked::Selector(row)) => {
                self.row = row;
                ui.open_popup(ROW_MENU);
            }
            None => {}
        }
        self.row_menu(ui, &mut draft.table);
        self.column_menu(ui, &draft.table)
    }

    fn column_menu(&self, ui: &Ui, table: &Table) -> Option<Dialog> {
        let _menu = ui.popup_menu(COLUMN_MENU)?;
        let mut opened = None;
        if ui.menu_row("Table Layout") {
            opened = Some(Dialog::layout(table));
        }
        if ui.menu_row("Column Chooser") {
            opened = Some(Dialog::columns(table));
        }
        ui.separator();
        if ui.menu_row("Format Column") {
            opened = Dialog::format(table, self.column);
        }
        if ui.menu_row("Column Width") {
            opened = Dialog::width(table, self.column);
        }
        opened
    }

    fn row_menu(&self, ui: &Ui, table: &mut Table) {
        let Some(_menu) = ui.popup_menu(ROW_MENU) else {
            return;
        };
        let Some(row) = table.rows.get_mut(self.row) else {
            return;
        };
        let (from_source, is_static) = (row.source_derived, row.static_value);
        row_switches(ui, row);
        self.row_menu_actions(ui, table, from_source, is_static);
    }

    fn row_menu_actions(&self, ui: &Ui, table: &mut Table, from_source: bool, is_static: bool) {
        ui.separator();
        if ui.menu_row("Insert Row") {
            table.insert_row_after(self.row);
        }
        if ui
            .menu_row_config("Remove Row")
            .enabled(!from_source)
            .build()
        {
            let _ = table.remove_row(self.row);
        }
        ui.separator();
        let keep = ui.menu_row_config("Static Value").selected(is_static);
        if keep.enabled(from_source).build() {
            table.set_static(self.row, !is_static);
        }
        // No cell can cover more than one column or row.
        let _ = ui.menu_row_config("Merge Cells").enabled(false).build();
    }
}

fn grid_table_flags() -> TableFlags {
    TableFlags::BORDERS_INNER
        | TableFlags::BORDERS_OUTER
        | TableFlags::NO_SAVED_SETTINGS
        | TableFlags::SIZING_FIXED_FIT
        | TableFlags::SCROLL_X
        | TableFlags::SCROLL_Y
}

fn cells(ui: &Ui, table: &mut Table, footer: f32) -> Option<Clicked> {
    let _padding = ui.push_style_var(StyleVar::CellPadding([0.; 2]));
    let count = table.columns.len() + 1;
    let flags = grid_table_flags();
    let _grid =
        widget_abi::begin_table_with_sizing(ui, "##table-grid", count, flags, [0., -footer], 0.)?;
    ui.table_setup_scroll_freeze(1, 1);
    set_widths(ui, count);
    let mut clicked = heads(ui, table).map(Clicked::Head);
    let rows = i32::try_from(table.rows.len()).unwrap_or(i32::MAX);
    let labels = table.column_labels();
    for index in ListClipper::new(rows).items_height(ROW).begin(ui).iter() {
        let _id = ui.push_id_int(index);
        if row(ui, table, index as usize, &labels) {
            clicked = Some(Clicked::Selector(index as usize));
        }
    }
    clicked
}

/// The first column has the selectors of the rows.
fn set_widths(ui: &Ui, count: usize) {
    for index in 0..count {
        let mut column = TableColumnSetup::new("");
        column.flags = TableColumnFlags::WIDTH_FIXED | TableColumnFlags::NO_RESIZE;
        column.init_width_or_weight = if index == 0 { SELECTOR } else { COLUMN };
        ui.table_setup_column_with(column);
    }
}

fn row_switches(ui: &Ui, row: &mut RowDefinition) {
    let checked = |label, on| ui.menu_row_config(label).selected(on).build();
    if checked("Visible", row.visible) {
        row.visible = !row.visible;
    }
    if checked("Wrap Table at Row", row.wrap_at_row) {
        row.wrap_at_row = !row.wrap_at_row;
    }
}

/// The result is the column whose head the user clicked with the right button.
fn heads(ui: &Ui, table: &Table) -> Option<usize> {
    ui.table_next_row_with_height(TableRowFlags::HEADERS, ROW);
    ui.table_next_column();
    let mut clicked = None;
    let labels = table.column_labels();
    for (index, column) in table.columns.iter().enumerate() {
        ui.table_next_column();
        let _id = ui.push_id_usize(index);
        let name = match column.heading.trim() {
            "" => format!("{} without heading", labels[index]),
            heading => heading.to_owned(),
        };
        if bar(ui, &column.heading, &name) {
            clicked = Some(index);
        }
    }
    clicked
}

/// A bar that fills its cell of the grid; true when the user clicked it with the right button.
fn bar(ui: &Ui, shown: &str, name: &str) -> bool {
    let width = ui.content_region_avail()[0];
    let _ = widget_abi::button(ui, &format!("{shown}##bar"), [width, ROW - 1.]);
    if shown != name {
        crate::accessibility::record_last_item(ui, GuiAccessibleRole::Button, name, true);
    }
    ui.is_item_hovered() && ui.is_mouse_released(MouseButton::Right)
}

/// True when the user clicked the selector of the row with the right button.
fn row(ui: &Ui, table: &mut Table, index: usize, labels: &[String]) -> bool {
    ui.table_next_row_with_height(TableRowFlags::empty(), ROW);
    let (is_shown, wraps) = (table.rows[index].visible, table.rows[index].wrap_at_row);
    if !is_shown {
        ui.table_set_bg_color(TableBgTarget::ROW_BG0, HIDDEN);
    }
    ui.table_next_column();
    let number = (index + 1).to_string();
    let clicked = bar(ui, &number, &row_name(&number, is_shown, wraps));
    if wraps {
        wrap_line(ui);
    }
    draw_row_cells(ui, table, index, labels, wraps);
    clicked
}

fn draw_row_cells(ui: &Ui, table: &mut Table, index: usize, labels: &[String], wraps: bool) {
    for (column, label) in labels.iter().enumerate() {
        ui.table_next_column();
        let _id = ui.push_id_usize(column);
        cell(ui, table, [index, column], label);
        if wraps {
            wrap_line(ui);
        }
    }
}

/// The gray color and the thick line are also in the name of the selector.
fn row_name(number: &str, is_shown: bool, wraps: bool) -> String {
    let hidden = if is_shown { "" } else { ", hidden" };
    let wrap = if wraps { ", table wraps here" } else { "" };
    format!("Row {number}{hidden}{wrap}")
}

fn cell(ui: &Ui, table: &mut Table, [row, column]: [usize; 2], label: &str) {
    let text = table.rows[row].cells.get(column);
    let mut text = text.cloned().unwrap_or_default();
    // The color of the row stays visible behind the text.
    let _clear = ui.push_style_color(StyleColor::FrameBg, [0.; 4]);
    ui.set_next_item_width(-1.);
    let changed = ui.input_text("##cell", &mut text).build();
    let name = format!("Row {}, {label}", row + 1);
    crate::accessibility::record_input(ui, &name, &text, true);
    if changed {
        table.set_cell(row, column, &text);
    }
}

/// The part of the thick line above the item that was drawn last.
fn wrap_line(ui: &Ui) {
    let ([left, top], right) = (ui.item_rect_min(), ui.item_rect_max()[0]);
    let color = ui.style_color(StyleColor::CheckMark);
    let lines = ui.get_window_draw_list();
    let line = lines.add_line([left - 1., top], [right + 1., top], color);
    line.thickness(WRAP_LINE).build();
}
