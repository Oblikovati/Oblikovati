// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Sort Table, Export Table, and Export Options dialogs for drawing general tables.
use crate::declarative::view_models::drawing::{
    GuiDrawingGeneralTableDefinition as DrawingGeneralTableDefinition,
    GuiTableSortKey as TableSortKey,
};
use crate::dockable_lifecycle::DockableState;
use crate::dockable_window::DockableWindow;
use imgui::Ui;

pub(crate) const SORT_TABLE_WINDOW: &str = "Sort Table###drawing-general-table-sort";
pub(crate) const EXPORT_TABLE_WINDOW: &str = "Export Table###drawing-general-table-export";
pub(crate) const EXPORT_OPTIONS_WINDOW: &str = "Export Options###drawing-general-table-export-opts";

const NONE_LABEL: &str = "none";

/// Supported file formats in the Export Table dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum TableExportFormat {
    #[default]
    Xlsx,
    Xlsm,
    Xls,
    Txt,
    Csv,
}

impl TableExportFormat {
    pub const ALL: [Self; 5] = [Self::Xlsx, Self::Xlsm, Self::Xls, Self::Txt, Self::Csv];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Xlsx => "Excel Workbook (*.xlsx)",
            Self::Xlsm => "Excel Macro-Enabled Workbook (*.xlsm)",
            Self::Xls => "Excel 97-2003 Workbook (*.xls)",
            Self::Txt => "Text File (Tab delimited) (*.txt)",
            Self::Csv => "CSV (Comma delimited) (*.csv)",
        }
    }

    pub const fn is_workbook(self) -> bool {
        matches!(self, Self::Xlsx | Self::Xlsm | Self::Xls)
    }

    pub const fn is_csv(self) -> bool {
        matches!(self, Self::Csv)
    }
}

/// Outcome of the Sort Table dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SortTableOutcome {
    Accepted(Vec<TableSortKey>),
    Cancelled,
}

/// Dockable Sort Table dialog with primary and two secondary sort keys.
#[derive(Default)]
pub(crate) struct GeneralTableSortDialog {
    dock_state: DockableState,
    open: bool,
    pub(crate) columns: Vec<String>,
    pub(crate) primary: Option<usize>,
    pub(crate) primary_asc: bool,
    pub(crate) then1: Option<usize>,
    pub(crate) then1_asc: bool,
    pub(crate) then2: Option<usize>,
    pub(crate) then2_asc: bool,
}

impl crate::dockable_window::DockableWindow for GeneralTableSortDialog {}
super::impl_table_subdialog!(GeneralTableSortDialog, SORT_TABLE_WINDOW);

impl GeneralTableSortDialog {
    pub(crate) fn open_for(&mut self, table: &DrawingGeneralTableDefinition) {
        self.columns = table
            .columns
            .iter()
            .enumerate()
            .map(|(idx, col)| {
                if col.heading.is_empty() {
                    format!("Column {}", idx + 1)
                } else {
                    col.heading.clone()
                }
            })
            .collect();
        self.primary = None;
        self.primary_asc = true;
        self.then1 = None;
        self.then1_asc = true;
        self.then2 = None;
        self.then2_asc = true;
        self.open = true;
    }

    pub(crate) fn draw(&mut self, ui: &Ui) -> Option<SortTableOutcome> {
        if !self.open {
            return None;
        }
        let mut keep_open = true;
        let mut outcome = None;
        let _token = Self::dockable_window(ui, SORT_TABLE_WINDOW, &mut keep_open)
            .size([460.0, 290.0], imgui::Condition::FirstUseEver)
            .begin();
        if let Some(_win) = _token {
            crate::accessibility::record_dialog(ui, SORT_TABLE_WINDOW);
            let cols = self.columns.clone();
            if sort_key_row(
                ui,
                "Sort by",
                "##sort-key-0",
                &cols,
                &[],
                &mut self.primary,
                &mut self.primary_asc,
                true,
            ) {
                if self.primary.is_none() {
                    self.then1 = None;
                    self.then2 = None;
                } else {
                    if self.then1 == self.primary {
                        self.then1 = None;
                        self.then2 = None;
                    }
                    if self.then2 == self.primary {
                        self.then2 = None;
                    }
                }
            }
            let excl1: Vec<usize> = self.primary.into_iter().collect();
            if sort_key_row(
                ui,
                "Then by",
                "##sort-key-1",
                &cols,
                &excl1,
                &mut self.then1,
                &mut self.then1_asc,
                self.primary.is_some(),
            ) && (self.then1.is_none() || self.then2 == self.then1)
            {
                self.then2 = None;
            }
            let excl2: Vec<usize> = self.primary.into_iter().chain(self.then1).collect();
            sort_key_row(
                ui,
                "Then by",
                "##sort-key-2",
                &cols,
                &excl2,
                &mut self.then2,
                &mut self.then2_asc,
                self.primary.is_some() && self.then1.is_some(),
            );

            ui.separator();
            if crate::accessibility::button(ui, "OK", [0., 0.], true) {
                let mut keys = Vec::new();
                if let Some(col) = self.primary {
                    keys.push(TableSortKey {
                        column_index: col,
                        ascending: self.primary_asc,
                    });
                }
                if let Some(col) = self.then1 {
                    keys.push(TableSortKey {
                        column_index: col,
                        ascending: self.then1_asc,
                    });
                }
                if let Some(col) = self.then2 {
                    keys.push(TableSortKey {
                        column_index: col,
                        ascending: self.then2_asc,
                    });
                }
                self.open = false;
                outcome = Some(SortTableOutcome::Accepted(keys));
            }
            ui.same_line();
            if crate::accessibility::button(ui, "Cancel", [0., 0.], true) {
                self.open = false;
                outcome = Some(SortTableOutcome::Cancelled);
            }
        }
        if !keep_open && outcome.is_none() {
            self.open = false;
            outcome = Some(SortTableOutcome::Cancelled);
        }
        outcome
    }
}

#[allow(clippy::too_many_arguments)]
fn sort_key_row(
    ui: &Ui,
    label: &str,
    id: &str,
    columns: &[String],
    excluded: &[usize],
    selection: &mut Option<usize>,
    ascending: &mut bool,
    enabled: bool,
) -> bool {
    let mut changed = false;
    let dis = ui.begin_disabled(!enabled);
    ui.text(label);
    let preview = selection
        .and_then(|idx| columns.get(idx))
        .map(String::as_str)
        .unwrap_or(NONE_LABEL);
    ui.set_next_item_width(180.0);
    if let Some(_combo) = ui.begin_combo(id, preview) {
        let picked = ui
            .selectable_config(NONE_LABEL)
            .selected(selection.is_none())
            .build();
        crate::accessibility::record_list_item(ui, NONE_LABEL, true);
        if picked {
            *selection = None;
            changed = true;
        }
        for (idx, col_name) in columns.iter().enumerate() {
            if excluded.contains(&idx) {
                continue;
            }
            let picked = ui
                .selectable_config(col_name)
                .selected(*selection == Some(idx))
                .build();
            crate::accessibility::record_list_item(ui, col_name, true);
            if picked {
                *selection = Some(idx);
                *ascending = true;
                changed = true;
            }
        }
    }
    crate::accessibility::record_list_item(ui, label, enabled);
    ui.same_line();
    if crate::accessibility::radio_button_bool(
        ui,
        &format!("Ascending{id}-asc"),
        *ascending,
        enabled,
    ) {
        *ascending = true;
    }
    ui.same_line();
    if crate::accessibility::radio_button_bool(
        ui,
        &format!("Descending{id}-desc"),
        !*ascending,
        enabled,
    ) {
        *ascending = false;
    }
    drop(dis);
    changed
}

/// Dockable Export Table file dialog.
pub(crate) struct GeneralTableExportDialog {
    dock_state: DockableState,
    open: bool,
    pub(crate) file_name: String,
    pub(crate) format: TableExportFormat,
    pub(crate) table_name: String,
}

impl Default for GeneralTableExportDialog {
    fn default() -> Self {
        Self {
            dock_state: DockableState::default(),
            open: false,
            file_name: "table.xlsx".into(),
            format: TableExportFormat::Xlsx,
            table_name: "TABLE".into(),
        }
    }
}

impl crate::dockable_window::DockableWindow for GeneralTableExportDialog {}
super::impl_table_subdialog!(GeneralTableExportDialog, EXPORT_TABLE_WINDOW);

impl GeneralTableExportDialog {
    pub(crate) fn open_for(&mut self, table: &DrawingGeneralTableDefinition) {
        self.file_name = format!("{}.xlsx", table.name);
        self.format = TableExportFormat::Xlsx;
        self.table_name = table.title.clone();
        self.open = true;
    }

    /// Returns `true` when the user clicks `Options...`.
    pub(crate) fn draw(&mut self, ui: &Ui) -> bool {
        if !self.open {
            return false;
        }
        let mut keep_open = true;
        let mut open_options = false;
        let _token = Self::dockable_window(ui, EXPORT_TABLE_WINDOW, &mut keep_open)
            .size([480.0, 230.0], imgui::Condition::FirstUseEver)
            .begin();
        if let Some(_win) = _token {
            crate::accessibility::record_dialog(ui, EXPORT_TABLE_WINDOW);
            ui.set_next_item_width(320.0);
            ui.input_text("File name", &mut self.file_name).build();
            crate::accessibility::record_input(ui, "File name", true);
            ui.set_next_item_width(320.0);
            if let Some(_combo) = ui.begin_combo("Save as type", self.format.label()) {
                for fmt in TableExportFormat::ALL {
                    let picked = ui
                        .selectable_config(fmt.label())
                        .selected(self.format == fmt)
                        .build();
                    crate::accessibility::record_list_item(ui, fmt.label(), true);
                    if picked {
                        self.format = fmt;
                    }
                }
            }
            crate::accessibility::record_list_item(ui, "Save as type", true);
            let table_name_enabled = self.format.is_workbook();
            let table_name_dis = ui.begin_disabled(!table_name_enabled);
            ui.set_next_item_width(240.0);
            ui.input_text("Table Name", &mut self.table_name).build();
            crate::accessibility::record_input(ui, "Table Name", table_name_enabled);
            drop(table_name_dis);

            ui.separator();
            if crate::accessibility::button(ui, "Options...", [0., 0.], true) {
                open_options = true;
            }
            ui.same_line();
            if crate::accessibility::button(ui, "Save", [0., 0.], true) {
                self.open = false;
            }
            ui.same_line();
            if crate::accessibility::button(ui, "Cancel", [0., 0.], true) {
                self.open = false;
            }
        }
        if !keep_open {
            self.open = false;
        }
        open_options
    }
}

/// Dockable Export Options dialog.
pub(crate) struct GeneralTableExportOptions {
    dock_state: DockableState,
    open: bool,
    pub(crate) format: TableExportFormat,
    pub(crate) columns: Vec<(String, bool)>,
    pub(crate) include_title: bool,
    pub(crate) apply_cell_formatting: bool,
    pub(crate) force_cell_to_text: bool,
    pub(crate) autofit_column_width: bool,
    pub(crate) starting_cell: String,
    pub(crate) template: String,
}

impl Default for GeneralTableExportOptions {
    fn default() -> Self {
        Self {
            dock_state: DockableState::default(),
            open: false,
            format: TableExportFormat::Xlsx,
            columns: Vec::new(),
            include_title: true,
            apply_cell_formatting: true,
            force_cell_to_text: false,
            autofit_column_width: true,
            starting_cell: "A1".into(),
            template: String::new(),
        }
    }
}

impl crate::dockable_window::DockableWindow for GeneralTableExportOptions {}
super::impl_table_subdialog!(GeneralTableExportOptions, EXPORT_OPTIONS_WINDOW);

impl GeneralTableExportOptions {
    pub(crate) fn open_for(
        &mut self,
        table: &DrawingGeneralTableDefinition,
        format: TableExportFormat,
    ) {
        self.format = format;
        self.columns = table
            .columns
            .iter()
            .enumerate()
            .map(|(idx, col)| {
                let label = if col.heading.is_empty() {
                    format!("Column {}", idx + 1)
                } else {
                    col.heading.clone()
                };
                (label, true)
            })
            .collect();
        self.open = true;
    }

    pub(crate) fn draw(&mut self, ui: &Ui) {
        if !self.open {
            return;
        }
        let mut keep_open = true;
        let _token = Self::dockable_window(ui, EXPORT_OPTIONS_WINDOW, &mut keep_open)
            .size([420.0, 380.0], imgui::Condition::FirstUseEver)
            .begin();
        if let Some(_win) = _token {
            crate::accessibility::record_dialog(ui, EXPORT_OPTIONS_WINDOW);
            ui.text("Columns to Export");
            ui.child_window("##export-options-columns")
                .size([380.0, 120.0])
                .border(true)
                .build(|| {
                    for (idx, (label, checked)) in self.columns.iter_mut().enumerate() {
                        crate::accessibility::checkbox(
                            ui,
                            &format!("{label}##export-col-{idx}"),
                            checked,
                            true,
                        );
                    }
                });
            ui.separator();
            ui.text("Formatting");
            crate::accessibility::checkbox(ui, "Include title", &mut self.include_title, true);
            let fmt_enabled = !self.format.is_csv();
            let csv_dis = ui.begin_disabled(!fmt_enabled);
            crate::accessibility::checkbox(
                ui,
                "Apply cell formatting",
                &mut self.apply_cell_formatting,
                fmt_enabled,
            );
            crate::accessibility::checkbox(
                ui,
                "Force cell to Text",
                &mut self.force_cell_to_text,
                fmt_enabled,
            );
            crate::accessibility::checkbox(
                ui,
                "Autofit column width",
                &mut self.autofit_column_width,
                fmt_enabled,
            );
            drop(csv_dis);
            ui.set_next_item_width(100.0);
            ui.input_text("Starting Cell", &mut self.starting_cell)
                .build();
            crate::accessibility::record_input(ui, "Starting Cell", true);
            ui.set_next_item_width(240.0);
            ui.input_text("Template", &mut self.template).build();
            crate::accessibility::record_input(ui, "Template", true);
            ui.separator();
            if crate::accessibility::button(ui, "OK", [0., 0.], true) {
                self.open = false;
            }
            ui.same_line();
            if crate::accessibility::button(ui, "Cancel", [0., 0.], true) {
                self.open = false;
            }
        }
        if !keep_open {
            self.open = false;
        }
    }
}
