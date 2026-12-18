// SPDX-License-Identifier: GPL-2.0-only
//! Table creation dialog, Open data-source file browser, and invalid-view warning dialog.
use crate::GuiCommandState;
use crate::application::document_saving::folder_browser::{
    BROWSER_COLUMN_WIDTH, FileTypeList, FolderBrowser, full_path,
};
use crate::application::file_system::NativeFolders;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use imgui::Ui;
use std::rc::Rc;

pub(crate) const TABLE_CREATE_WINDOW: &str = "Table###drawing-general-table-create";
pub(crate) const TABLE_SOURCE_BROWSER_WINDOW: &str = "Open###drawing-general-table-source";
pub(crate) const TABLE_VIEW_WARNING_WINDOW: &str = "Table Warning###drawing-general-table-warning";

const EMPTY_SOURCE_LABEL: &str = "<Empty Table>";
const INITIAL_FILTER_LABEL: &str = "Data Files (*.opd;*.oad;*.xlsx;*.xlsm;*.xls;*.csv)";

/// Configured source ready for sheet placement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PendingTableSource {
    Empty {
        columns: usize,
        rows: usize,
    },
    Csv {
        path: String,
        use_first_row_as_headers: bool,
    },
}

/// Action emitted by the Table creation dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum TableCreateOutcome {
    SelectView,
    BrowseSource,
    Accepted(PendingTableSource),
    Cancelled,
}

/// Action emitted by the source file browser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SourceBrowserOutcome {
    Selected(String),
    Cancelled,
}

/// Dockable Table creation dialog.
pub(crate) struct GeneralTableCreateDialog {
    dock_state: DockableState,
    open: bool,
    document: Option<u64>,
    pub(crate) source_path: Option<String>,
    pub(crate) columns: i32,
    pub(crate) rows: i32,
    pub(crate) use_first_row_as_headers: bool,
    pub(crate) select_view_active: bool,
}

impl Default for GeneralTableCreateDialog {
    fn default() -> Self {
        Self {
            dock_state: DockableState::default(),
            open: false,
            document: None,
            source_path: None,
            columns: 4,
            rows: 10,
            use_first_row_as_headers: true,
            select_view_active: false,
        }
    }
}

impl DockableWindow for GeneralTableCreateDialog {}

impl GeneralTableCreateDialog {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(TABLE_CREATE_WINDOW, &self.dock_state)
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    pub(crate) fn open_fresh(&mut self, document: u64) {
        self.document = Some(document);
        self.open = true;
        self.source_path = None;
        self.columns = 4;
        self.rows = 10;
        self.use_first_row_as_headers = true;
        self.select_view_active = false;
    }

    pub(crate) fn set_csv_source(&mut self, path: String) {
        self.source_path = Some(path);
        self.use_first_row_as_headers = true;
        self.select_view_active = false;
    }

    pub(crate) fn close(&mut self) {
        self.open = false;
        self.document = None;
        self.select_view_active = false;
    }

    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        if self.open && self.document != state.document {
            self.close();
        }
        self.dock_state.set_open(self.open);
    }

    pub(crate) fn draw(&mut self, ui: &Ui) -> Option<TableCreateOutcome> {
        if !self.open {
            return None;
        }
        let mut keep_open = true;
        let mut outcome = None;
        let _token = Self::dockable_window(ui, TABLE_CREATE_WINDOW, &mut keep_open)
            .size([390.0, 260.0], imgui::Condition::FirstUseEver)
            .begin();
        if let Some(_win) = _token {
            crate::accessibility::record_dialog(ui, TABLE_CREATE_WINDOW);
            let active_tint = self
                .select_view_active
                .then(|| ui.push_style_color(imgui::StyleColor::Button, [0.16, 0.45, 0.78, 1.0]));
            if crate::accessibility::button(ui, "Select View", [0., 0.], true) {
                self.select_view_active = true;
                outcome = Some(TableCreateOutcome::SelectView);
            }
            drop(active_tint);
            ui.separator();

            ui.text("Source");
            let current_source = self.source_path.as_deref().unwrap_or(EMPTY_SOURCE_LABEL);
            ui.set_next_item_width(290.0);
            if let Some(_combo) = ui.begin_combo("##general-table-source", current_source) {
                let is_empty = self.source_path.is_none();
                let picked = ui
                    .selectable_config(EMPTY_SOURCE_LABEL)
                    .selected(is_empty)
                    .build();
                crate::accessibility::record_list_item(ui, EMPTY_SOURCE_LABEL, true);
                if picked {
                    self.source_path = None;
                }
                if let Some(ref path) = self.source_path.clone() {
                    let _ = ui.selectable_config(path).selected(true).build();
                    crate::accessibility::record_list_item(ui, path, true);
                }
            }
            crate::accessibility::record_list_item(ui, "Source", true);
            ui.same_line();
            if crate::accessibility::button(ui, "Browse...##general-table-browse", [0., 0.], true) {
                outcome = Some(TableCreateOutcome::BrowseSource);
            }

            ui.spacing();
            if self.source_path.is_some() {
                crate::accessibility::checkbox(
                    ui,
                    "Use First Row for Column Headers",
                    &mut self.use_first_row_as_headers,
                    true,
                );
            } else {
                ui.text("Columns and Rows");
                ui.set_next_item_width(120.0);
                ui.input_int("Columns", &mut self.columns).build();
                crate::accessibility::record_input(ui, "Columns", true);
                self.columns = self.columns.clamp(1, 50);
                ui.set_next_item_width(120.0);
                ui.input_int("Rows", &mut self.rows).build();
                crate::accessibility::record_input(ui, "Rows", true);
                self.rows = self.rows.clamp(0, 200);
            }

            ui.spacing();
            ui.separator();
            if crate::accessibility::button(ui, "OK", [0., 0.], true) {
                let pending = match &self.source_path {
                    Some(path) => PendingTableSource::Csv {
                        path: path.clone(),
                        use_first_row_as_headers: self.use_first_row_as_headers,
                    },
                    None => PendingTableSource::Empty {
                        columns: self.columns.max(1) as usize,
                        rows: self.rows.max(0) as usize,
                    },
                };
                self.open = false;
                outcome = Some(TableCreateOutcome::Accepted(pending));
            }
            ui.same_line();
            if crate::accessibility::button(ui, "Cancel", [0., 0.], true) {
                self.close();
                outcome = Some(TableCreateOutcome::Cancelled);
            }
        }
        if !keep_open && outcome.is_none() {
            self.close();
            outcome = Some(TableCreateOutcome::Cancelled);
        }
        outcome
    }
}

/// Dockable Open file browser for choosing a table data source.
pub(crate) struct GeneralTableSourceBrowser {
    dock_state: DockableState,
    open: bool,
    browser: FolderBrowser,
    pub(crate) file_name: String,
}

impl Default for GeneralTableSourceBrowser {
    fn default() -> Self {
        Self {
            dock_state: DockableState::default(),
            open: false,
            browser: FolderBrowser::new(Rc::new(NativeFolders)),
            file_name: String::new(),
        }
    }
}

impl DockableWindow for GeneralTableSourceBrowser {}

impl GeneralTableSourceBrowser {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(TABLE_SOURCE_BROWSER_WINDOW, &self.dock_state)
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    pub(crate) fn open_browser(&mut self) {
        self.browser.refresh();
        self.file_name.clear();
        self.open = true;
    }

    pub(crate) fn close(&mut self) {
        self.open = false;
    }

    pub(crate) fn sync_before_docking(&mut self) {
        self.dock_state.set_open(self.open);
    }

    pub(crate) fn draw(&mut self, ui: &Ui) -> Option<SourceBrowserOutcome> {
        if !self.open {
            return None;
        }
        let mut keep_open = true;
        let mut outcome = None;
        let _token = Self::dockable_window(ui, TABLE_SOURCE_BROWSER_WINDOW, &mut keep_open)
            .size([640.0, 420.0], imgui::Condition::FirstUseEver)
            .begin();
        if let Some(_win) = _token {
            crate::accessibility::record_dialog(ui, TABLE_SOURCE_BROWSER_WINDOW);
            let types = FileTypeList::any();
            ui.set_next_item_width(BROWSER_COLUMN_WIDTH);
            if let Some(name) = self.browser.controls(ui, "Look in", types.filter(0)) {
                self.file_name = name;
            }
            ui.separator();
            ui.text("File name:");
            ui.same_line();
            ui.set_next_item_width(420.0);
            let entered = ui
                .input_text("##table-source-file-name", &mut self.file_name)
                .enter_returns_true(true)
                .build();
            crate::accessibility::record_input(ui, "File name", true);
            ui.text("Files of type:");
            ui.same_line();
            ui.set_next_item_width(420.0);
            if let Some(_combo) = ui.begin_combo("##table-source-filter", INITIAL_FILTER_LABEL) {
                let _ = ui
                    .selectable_config(INITIAL_FILTER_LABEL)
                    .selected(true)
                    .build();
                crate::accessibility::record_list_item(ui, INITIAL_FILTER_LABEL, true);
            }
            crate::accessibility::record_list_item(ui, "Files of type", true);
            ui.separator();
            let can_open = !self.file_name.trim().is_empty();
            let disabled = ui.begin_disabled(!can_open);
            let open_clicked = crate::accessibility::button(ui, "Open", [0., 0.], can_open);
            if (open_clicked || (entered && can_open)) && can_open {
                let trimmed = self.file_name.trim();
                let resolved = if std::path::Path::new(trimmed).is_absolute() {
                    trimmed.to_owned()
                } else {
                    full_path(&self.browser.folder, trimmed)
                };
                self.open = false;
                outcome = Some(SourceBrowserOutcome::Selected(resolved));
            }
            drop(disabled);
            ui.same_line();
            if crate::accessibility::button(ui, "Cancel", [0., 0.], true) {
                self.open = false;
                outcome = Some(SourceBrowserOutcome::Cancelled);
            }
        }
        if !keep_open && outcome.is_none() {
            self.open = false;
            outcome = Some(SourceBrowserOutcome::Cancelled);
        }
        outcome
    }
}

/// Warning dialog shown when Select View picks a view without valid table reference info.
#[derive(Default)]
pub(crate) struct GeneralTableViewWarning {
    dock_state: DockableState,
    open: bool,
}

impl DockableWindow for GeneralTableViewWarning {}

impl GeneralTableViewWarning {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(TABLE_VIEW_WARNING_WINDOW, &self.dock_state)
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    pub(crate) fn show(&mut self) {
        self.open = true;
    }

    pub(crate) fn close(&mut self) {
        self.open = false;
    }

    pub(crate) fn sync_before_docking(&mut self) {
        self.dock_state.set_open(self.open);
    }

    pub(crate) fn draw(&mut self, ui: &Ui) {
        if !self.open {
            return;
        }
        let mut keep_open = true;
        let _token = Self::dockable_window(ui, TABLE_VIEW_WARNING_WINDOW, &mut keep_open)
            .size([440.0, 150.0], imgui::Condition::FirstUseEver)
            .begin();
        if let Some(_win) = _token {
            crate::accessibility::record_dialog(ui, TABLE_VIEW_WARNING_WINDOW);
            ui.text_wrapped(
                "The selected file or drawing view does not contain valid reference information for table creation.",
            );
            ui.spacing();
            ui.text_wrapped("Please select another file or drawing view.");
            ui.spacing();
            ui.separator();
            if crate::accessibility::button(ui, "OK", [0., 0.], true) {
                self.open = false;
            }
        }
        if !keep_open {
            self.open = false;
        }
    }
}
