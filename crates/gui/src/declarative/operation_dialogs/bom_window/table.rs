// SPDX-License-Identifier: GPL-2.0-only
//! The table of the shown view: one selectable cell for each value.

use super::GuiBillAction;
use super::dialogs::Dialog;
use super::widths::ColumnWidths;
use crate::GuiTemplateKind;
use crate::accessible_controls::AccessibleControls;
use crate::declarative::browser_components::VIRTUAL_COMPONENT;
use crate::icons::{GuiRibbonIcons, IconGlyph, IconSize, document_glyph};
use imgui::{ListClipper, MouseButton, TableColumnFlags, TableColumnSetup, TableFlags, Ui};
use imgui::{SelectableFlags, TableRowFlags};
use oblikovati_command_core::{BillChange, BillRow, BillTable};
use std::{collections::BTreeSet, sync::Arc};

const MENU: &str = "##bom-column-menu";
const THUMBNAIL: &str = "Thumbnail";
/// Empty columns stay wide enough for the pointer.
const LEAST: f32 = 40.;

#[derive(Default)]
pub(super) struct TableUi {
    measured: Option<Arc<BillTable>>,
    widths: ColumnWidths,
    /// The row and the column of the selected cell.
    cell: Option<(String, String)>,
    rows: BTreeSet<String>,
    /// The column whose header has the open menu.
    menu_column: String,
}

impl TableUi {
    /// A window that opens has no selection, and its columns fit their contents.
    pub(super) fn start_again(&mut self) {
        *self = Self {
            widths: self.widths.start_again(),
            ..Self::default()
        };
    }

    pub(super) fn selected_rows(&self) -> &BTreeSet<String> {
        &self.rows
    }

    pub(super) fn cell_text<'a>(&self, table: &'a BillTable) -> &'a str {
        let text = self.cell.as_ref().and_then(|(key, column)| {
            let row = table.rows.iter().find(|row| row.key == *key)?;
            let column = table.columns.iter().position(|own| own == column)?;
            row.cells.get(column)
        });
        text.map_or("", String::as_str)
    }

    /// Draw the table; the result is the dialog that the user opened.
    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        table: &Arc<BillTable>,
        icons: &GuiRibbonIcons,
        size: [f32; 2],
        asked: &mut Vec<GuiBillAction>,
    ) -> Option<Dialog> {
        let columns = shown_columns(table);
        self.measure(ui, table, &columns);
        let clicked = self.grid(ui, table, &columns, icons, size);
        if let Some(index) = clicked {
            self.menu_column.clone_from(&table.columns[columns[index]]);
            ui.open_popup(MENU);
        }
        self.menu(ui, table, &columns, asked)
    }

    fn measure(&mut self, ui: &Ui, table: &Arc<BillTable>, columns: &[usize]) {
        let is_known = |known: &Arc<BillTable>| Arc::ptr_eq(known, table);
        if self.measured.as_ref().is_some_and(is_known) {
            return;
        }
        let fit = columns.iter().map(|&index| {
            let cells = table.rows.iter().filter_map(|row| row.cells.get(index));
            let texts = cells.chain([&table.columns[index]]);
            let widths = texts.map(|text| ui.calc_text_size(text)[0]);
            widths.fold(LEAST, f32::max).ceil()
        });
        self.widths.follow(fit.collect());
        let is_there = |key: &String| table.rows.iter().any(|row| row.key == *key);
        self.rows.retain(is_there);
        self.measured = Some(table.clone());
    }

    /// The result is the column whose header the user clicked with the right button.
    fn grid(
        &mut self,
        ui: &Ui,
        table: &BillTable,
        columns: &[usize],
        icons: &GuiRibbonIcons,
        size: [f32; 2],
    ) -> Option<usize> {
        let id = format!("##bom-table-{}", self.widths.epoch);
        let flags = grid_flags();
        let _grid =
            crate::widget_abi::begin_table_with_sizing(ui, &id, columns.len(), flags, size, 0.)?;
        self.setup_grid_columns(ui);
        let clicked = self.heads(ui, table, columns);
        self.draw_clipped_rows(ui, table, columns, icons);
        clicked
    }

    fn draw_clipped_rows(
        &mut self,
        ui: &Ui,
        table: &BillTable,
        columns: &[usize],
        icons: &GuiRibbonIcons,
    ) {
        let count = i32::try_from(table.rows.len()).unwrap_or(i32::MAX);
        for index in ListClipper::new(count).begin(ui).iter() {
            let _id = ui.push_id_int(index);
            self.row(ui, table, &table.rows[index as usize], columns, icons);
        }
    }

    fn setup_grid_columns(&self, ui: &Ui) {
        ui.table_setup_scroll_freeze(0, 1);
        for &width in &self.widths.start {
            let mut column = TableColumnSetup::new("");
            column.flags = TableColumnFlags::WIDTH_FIXED;
            column.init_width_or_weight = width;
            ui.table_setup_column_with(column);
        }
    }

    fn heads(&mut self, ui: &Ui, table: &BillTable, columns: &[usize]) -> Option<usize> {
        ui.table_next_row_with_flags(TableRowFlags::HEADERS);
        self.widths.seen.clear();
        let mut clicked = None;
        for (place, &index) in columns.iter().enumerate() {
            ui.table_next_column();
            let width = ui.content_region_avail()[0];
            self.widths.seen.push(width);
            head(ui, &table.columns[index], width);
            if ui.is_item_hovered() && ui.is_mouse_released(MouseButton::Right) {
                clicked = Some(place);
            }
        }
        clicked
    }

    fn row(
        &mut self,
        ui: &Ui,
        table: &BillTable,
        row: &BillRow,
        columns: &[usize],
        icons: &GuiRibbonIcons,
    ) {
        ui.table_next_row();
        for &index in columns {
            ui.table_next_column();
            let _id = ui.push_id_usize(index);
            self.cell_item(ui, table, row, index, icons);
        }
    }

    fn cell_item(
        &mut self,
        ui: &Ui,
        table: &BillTable,
        row: &BillRow,
        index: usize,
        icons: &GuiRibbonIcons,
    ) {
        let column = &table.columns[index];
        if column == THUMBNAIL {
            return thumbnail(ui, row, icons);
        }
        let raw = row.cells.get(index).map_or("", String::as_str);
        if cell_selectable(ui, raw, self.rows.contains(&row.key)) {
            self.select(row, column, ui.io().key_ctrl);
        }
    }

    /// Ctrl adds a row to the selection, or takes it away.
    fn select(&mut self, row: &BillRow, column: &str, adds: bool) {
        self.cell = Some((row.key.clone(), column.to_owned()));
        if !adds {
            self.rows.clear();
        }
        if !self.rows.remove(&row.key) {
            let _ = self.rows.insert(row.key.clone());
        }
    }

    fn menu(
        &mut self,
        ui: &Ui,
        table: &BillTable,
        columns: &[usize],
        asked: &mut Vec<GuiBillAction>,
    ) -> Option<Dialog> {
        let _menu = ui.popup_menu(MENU)?;
        self.sort_rows(ui, table, asked);
        ui.separator();
        let mut opened = None;
        if ui.menu_row("Runtime Column Customization") {
            opened = Some(Dialog::columns(table));
        }
        self.fit_rows(ui, table, columns);
        ui.separator();
        draw_property_menu_rows(ui, table).or(opened)
    }

    fn sort_rows(&self, ui: &Ui, table: &BillTable, asked: &mut Vec<GuiBillAction>) {
        let settings = table.settings_of(table.view);
        let by = |descending| vec![(self.menu_column.clone(), descending)];
        let rows = [
            ("Sort Ascending", by(false), true),
            ("Sort Descending", by(true), true),
            ("Clear Sort", Vec::new(), !settings.sort.is_empty()),
        ];
        for (label, sort, enabled) in rows {
            if ui.menu_row_config(label).enabled(enabled).build() {
                let mut settings = settings.clone();
                settings.sort = sort;
                let change = BillChange::Settings(table.view, Box::new(settings));
                asked.push(GuiBillAction::Change(change));
            }
        }
    }

    fn fit_rows(&mut self, ui: &Ui, table: &BillTable, columns: &[usize]) {
        let is_menu_column = |index: &usize| table.columns[*index] == self.menu_column;
        let place = columns
            .iter()
            .position(is_menu_column)
            .unwrap_or(usize::MAX);
        let one = ui.menu_row_config("Best Fit");
        if one.enabled(self.widths.can_fit(place)).build() {
            self.widths.fit_one(place);
        }
        let all = ui.menu_row_config("Best Fit (all columns)");
        if all.selected(self.widths.are_fit()).build() {
            self.widths.fit_all();
        }
    }
}

fn shown_columns(table: &BillTable) -> Vec<usize> {
    let is_shown = |index: &usize| !table.hidden.contains(&table.columns[*index]);
    (0..table.columns.len()).filter(is_shown).collect()
}

/// The symbol of the document; a component file has no picture that the host can show here.
fn thumbnail(ui: &Ui, row: &BillRow, icons: &GuiRibbonIcons) {
    let (glyph, name) = match (row.is_virtual, row.is_assembly) {
        (true, _) => (IconGlyph::VirtualComponent, VIRTUAL_COMPONENT),
        (_, true) => (document_glyph(GuiTemplateKind::Assembly), "Assembly"),
        (_, false) => (document_glyph(GuiTemplateKind::Part), "Part"),
    };
    let edge = ui.text_line_height();
    let texture = icons.key(glyph, IconSize::Small);
    crate::widget_abi::image(ui, texture.raw(), [edge; 2]);
    let role = crate::GuiAccessibleRole::StaticText;
    crate::accessibility::record_last_item(ui, role, name, true);
    if row.is_virtual {
        // There is no file, thus there is also no picture of the geometry.
        ui.same_line();
        ui.muted_text("N/A");
    }
}

/// A narrow head shows a part of its name, but its accessible name is complete.
fn head(ui: &Ui, name: &str, width: f32) {
    let shown = elided(ui, name, width);
    let _ = ui.choice_row(format!("{shown}##head"));
    if shown != name {
        let role = crate::GuiAccessibleRole::ListItem;
        crate::accessibility::record_last_item(ui, role, name, true);
    }
}

/// The text that fits in a width; three dots show that the end is not there.
fn elided(ui: &Ui, text: &str, width: f32) -> String {
    let fits = |text: &str| ui.calc_text_size(text)[0] <= width + 0.5;
    if fits(text) {
        return text.to_owned();
    }
    let ends: Vec<usize> = text.char_indices().map(|(index, _)| index).collect();
    let short = |end: usize| format!("{}...", text[..end].trim_end());
    let count = ends.partition_point(|&end| fits(&short(end)));
    short(count.checked_sub(1).map_or(0, |last| ends[last]))
}

fn cell_selectable(ui: &Ui, raw: &str, selected: bool) -> bool {
    let text = elided(ui, raw, ui.content_region_avail()[0]);
    ui.choice_row_config(format!("{text}##cell"))
        .flags(SelectableFlags::ALLOW_DOUBLE_CLICK)
        .selected(selected)
        .build()
}

fn draw_property_menu_rows(ui: &Ui, table: &BillTable) -> Option<Dialog> {
    let opened = ui
        .menu_row("Add Custom iProperty Columns")
        .then(|| Dialog::custom_columns(table));
    // No component has instance properties, thus there is nothing to add.
    let _ = ui
        .menu_row_config("Add Instance Property Columns")
        .enabled(false)
        .build();
    opened
}

fn grid_flags() -> TableFlags {
    TableFlags::BORDERS
        | TableFlags::ROW_BG
        | TableFlags::RESIZABLE
        | TableFlags::NO_SAVED_SETTINGS
        | TableFlags::SIZING_FIXED_FIT
        | TableFlags::SCROLL_X
        | TableFlags::SCROLL_Y
}
