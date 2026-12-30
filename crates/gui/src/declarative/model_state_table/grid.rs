// SPDX-License-Identifier: GPL-2.0-only
//! The rows and the cells of the model-state table (#4429).

use super::columns::ColumnKey;
use super::draft::{COMPUTE, CellFault, SUPPRESS};
use super::menus::MenuPlace;
use super::{CellEdit, OpenTable};
use crate::accessible_controls::AccessibleControls;
use imgui::{ImColor32, InputTextFlags, Key, MouseButton, StyleColor, Ui, WindowFlags};
use oblikovati_api::wire::{
    ModelStateTableRow, ModelStateTableRowRef, ModelStateTableVerification,
};

const NUMBER_WIDTH: f32 = 36.;
const CELL_WIDTH: f32 = 150.;
/// The buttons below the table need this height.
const FOOTER: f32 = 40.;
/// Room for the letters that a user writes or pastes in one frame.
const FIELD_ROOM: usize = 256;
const STATES_MENU: &str = "##suppression-states";
const PALE_GREEN: ImColor32 = ImColor32::from_rgb(190, 235, 190);
const YELLOW: ImColor32 = ImColor32::from_rgb(255, 240, 100);
/// The text on the two light colors, also in a dark theme.
const DARK_TEXT: [f32; 4] = [0.05, 0.05, 0.05, 1.];

/// What a cell shows.
struct Cell<'a> {
    row: &'a ModelStateTableRow,
    column: Option<&'a ColumnKey>,
    label: String,
    text: String,
    fault: Option<CellFault>,
    is_active: bool,
}

impl Cell<'_> {
    fn color(&self) -> Option<ImColor32> {
        let active = self.is_active.then_some(PALE_GREEN);
        self.fault.map(|_| YELLOW).or(active)
    }

    /// The meaning of the color, for a user who cannot see it.
    fn meaning(&self) -> &'static str {
        let active = if self.is_active { "Active member" } else { "" };
        self.fault.map_or(active, CellFault::text)
    }
}

fn column_left(index: usize) -> f32 {
    NUMBER_WIDTH + CELL_WIDTH * index as f32
}

impl OpenTable {
    pub(super) fn grid(&mut self, ui: &Ui, check: Option<&ModelStateTableVerification>) {
        let height = (ui.content_region_avail()[1] - FOOTER).max(80.);
        ui.child_window("##table-members")
            .size([0., height])
            .border(true)
            .flags(WindowFlags::HORIZONTAL_SCROLLBAR)
            .build(|| {
                let columns = self.draft.columns();
                self.head(ui, &columns);
                ui.separator();
                let rows = self.draft.rows().to_vec();
                for (index, row) in rows.iter().enumerate() {
                    self.row(ui, (index, row), &columns, check);
                }
            });
    }

    fn head(&mut self, ui: &Ui, columns: &[ColumnKey]) {
        ui.dummy([1., ui.text_line_height()]);
        ui.same_line_with_pos(column_left(0));
        ui.plain_text("Member");
        for (index, column) in columns.iter().enumerate() {
            let _scope = ui.push_id(format!("head-{column:?}"));
            ui.same_line_with_pos(column_left(index + 1));
            let title = format!("Column: {}", column.title(&self.draft.table));
            let row = ui.choice_row_config(title);
            row.size([CELL_WIDTH - 8., 0.]).build();
            self.item_menu(ui, &MenuPlace::Column(column));
        }
    }

    fn row(
        &mut self,
        ui: &Ui,
        (index, row): (usize, &ModelStateTableRow),
        columns: &[ColumnKey],
        check: Option<&ModelStateTableVerification>,
    ) {
        let _scope = ui.push_id(format!("{}-{}", row.ref_.member_id, row.ref_.draft_key));
        row_number(ui, index + 1, &row.name);
        self.item_menu(ui, &MenuPlace::Row(&row.ref_));
        self.cell_at(ui, 0, &self.name_cell(row));
        for (index, column) in columns.iter().enumerate() {
            let cell = self.value_cell(row, column, check);
            self.cell_at(ui, index + 1, &cell);
        }
    }

    fn name_cell<'a>(&self, row: &'a ModelStateTableRow) -> Cell<'a> {
        let is_active = self.draft.is_active(&row.ref_);
        let mark = if is_active { " (Active)" } else { "" };
        Cell {
            row,
            column: None,
            label: format!("{}{mark}", row.name),
            text: row.name.clone(),
            fault: self.draft.name_fault(row),
            is_active,
        }
    }

    fn value_cell<'a>(
        &self,
        row: &'a ModelStateTableRow,
        column: &'a ColumnKey,
        check: Option<&ModelStateTableVerification>,
    ) -> Cell<'a> {
        let text = self.draft.cell(&row.ref_, column);
        let title = column.title(&self.draft.table);
        Cell {
            row,
            column: Some(column),
            label: format!("{} {title}: {text}", row.name),
            text,
            fault: self.draft.cell_fault(&row.ref_, column, check),
            is_active: self.draft.is_active(&row.ref_),
        }
    }

    fn cell_at(&mut self, ui: &Ui, index: usize, cell: &Cell<'_>) {
        let _scope = ui.push_id(format!("cell-{index}"));
        ui.same_line_with_pos(column_left(index));
        if self.is_editing(&cell.row.ref_, cell.column) {
            return self.editing_field(ui);
        }
        let is_pressed = draw_cell(ui, cell);
        if let Some(column) = cell.column {
            self.item_menu(ui, &MenuPlace::Cell(&cell.row.ref_, column));
        }
        if let Some(column @ ColumnKey::Suppression(_)) = cell.column {
            return self.state_menu(ui, &cell.row.ref_, column, is_pressed);
        }
        let has_field = cell.column.is_some() || self.has_document_rows;
        let is_double = ui.is_item_hovered() && ui.is_mouse_double_clicked(MouseButton::Left);
        if has_field && is_double {
            self.start_edit(&cell.row.ref_, cell.column.cloned(), &cell.text);
        }
    }

    fn is_editing(&self, row: &ModelStateTableRowRef, column: Option<&ColumnKey>) -> bool {
        let edit = self.editing.as_ref();
        edit.is_some_and(|edit| edit.row == *row && edit.column.as_ref() == column)
    }

    /// Enter keeps the text and Escape forgets it.
    fn editing_field(&mut self, ui: &Ui) {
        let Some(edit) = &mut self.editing else {
            return;
        };
        let (is_entered, is_forgotten) = cell_field(ui, edit);
        if is_forgotten {
            self.editing = None;
            // The key closes the field only.
            self.had_menu = true;
        } else if is_entered {
            self.commit_edit();
        }
    }

    /// A feature has two states, thus its cell has a menu and no text field.
    fn state_menu(
        &mut self,
        ui: &Ui,
        row: &ModelStateTableRowRef,
        column: &ColumnKey,
        is_pressed: bool,
    ) {
        if is_pressed {
            ui.open_popup(STATES_MENU);
        }
        let Some(_menu) = ui.popup_menu(STATES_MENU) else {
            return;
        };
        self.had_menu = true;
        if let Some(state) = chosen_state(ui, &self.draft.cell(row, column)) {
            self.draft.set_cell(row, column, state);
        }
    }
}

fn chosen_state(ui: &Ui, current: &str) -> Option<&'static str> {
    let mut chosen = None;
    for state in [COMPUTE, SUPPRESS] {
        let row = ui.menu_row_config(state).selected(current == state);
        chosen = row.build().then_some(state).or(chosen);
    }
    chosen
}

fn row_number(ui: &Ui, number: usize, member: &str) {
    let row = ui.choice_row_config(format!("{number}###row-number"));
    let row = row.spoken(&format!("Row {number}"), member);
    row.size([NUMBER_WIDTH - 8., 0.]).build();
}

fn cell_field(ui: &Ui, edit: &mut CellEdit) -> (bool, bool) {
    if std::mem::take(&mut edit.focus_next) {
        ui.set_keyboard_focus_here();
    }
    let is_forgotten = ui.is_key_pressed_no_repeat(Key::Escape);
    ui.set_next_item_width(CELL_WIDTH - 8.);
    // The field drops the letters of one frame that have no room in the buffer.
    edit.buffer.reserve(FIELD_ROOM);
    let flags = InputTextFlags::AUTO_SELECT_ALL | InputTextFlags::ENTER_RETURNS_TRUE;
    let field = ui.input_text("##cell-edit", &mut edit.buffer).flags(flags);
    let is_entered = field.build();
    crate::accessibility::record_input(ui, "Cell Value", &edit.buffer, true);
    (is_entered, is_forgotten)
}

fn draw_cell(ui: &Ui, cell: &Cell<'_>) -> bool {
    let size = [CELL_WIDTH - 8., ui.text_line_height()];
    let color = cell.color();
    if let Some(color) = color {
        let [left, top] = ui.cursor_screen_pos();
        let end = [left + size[0], top + size[1]];
        crate::widget_abi::filled_rect(ui, [left, top], end, color);
    }
    let _text = color.map(|_| ui.push_style_color(StyleColor::Text, DARK_TEXT));
    // The pointer on the cell must not hide its color, because the dark text needs it.
    let hover = [StyleColor::HeaderHovered, StyleColor::HeaderActive];
    let _hover =
        color.map(|color| hover.map(|part| ui.push_style_color(part, color.to_rgba_f32s())));
    let row = ui.choice_row_config(format!("{}###value", visible_text(cell)));
    let row = row.spoken(spoken_name(cell), cell.meaning());
    row.size(size).build()
}

/// A screen reader needs a name also for the cell of a member that has none.
fn spoken_name<'a>(cell: &'a Cell<'_>) -> &'a str {
    match cell.label.trim() {
        "" => "Unnamed member",
        name => name,
    }
}

fn visible_text<'a>(cell: &'a Cell<'_>) -> &'a str {
    match cell.column {
        Some(_) => &cell.text,
        None => &cell.label,
    }
}
