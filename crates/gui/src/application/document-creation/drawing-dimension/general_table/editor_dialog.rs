// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Table / CSV Table editor with toolbar, editable grid, column/row context menus, and OK/Cancel/Apply.
use crate::GuiCommandState;
use crate::declarative::view_models::drawing::GuiDrawingGeneralTableDefinition as DrawingGeneralTableDefinition;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use imgui::Ui;

pub(crate) const TABLE_EDITOR_WINDOW: &str = "Table Editor###drawing-general-table-editor";
const COL_HEADER_MENU: &str = "##general-table-col-header-menu";
const ROW_SELECTOR_MENU: &str = "##general-table-row-selector-menu";

/// Action emitted by the Table editor.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TableEditorAction {
    OpenLayout,
    OpenColumnChooser,
    OpenFormatColumn(usize),
    OpenColumnWidth(usize),
    OpenSort,
    OpenExport,
    Apply(DrawingGeneralTableDefinition),
    Accept(DrawingGeneralTableDefinition),
    Cancel,
}

/// Dockable Table editor window.
#[derive(Default)]
pub(crate) struct GeneralTableEditorDialog {
    dock_state: DockableState,
    open: bool,
    document: Option<u64>,
    pub(crate) draft: Option<DrawingGeneralTableDefinition>,
    pub(crate) dirty: bool,
    context_col: Option<usize>,
    context_row: Option<usize>,
    pending_col_menu: bool,
    pending_row_menu: bool,
}

impl DockableWindow for GeneralTableEditorDialog {}

impl GeneralTableEditorDialog {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(TABLE_EDITOR_WINDOW, &self.dock_state)
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    pub(crate) fn editing_table_name(&self) -> Option<&str> {
        self.open
            .then(|| self.draft.as_ref().map(|t| t.name.as_str()))
            .flatten()
    }

    pub(crate) fn open_for(&mut self, document: u64, table: &DrawingGeneralTableDefinition) {
        self.document = Some(document);
        self.draft = Some(table.clone());
        self.dirty = false;
        self.open = true;
        self.context_col = None;
        self.context_row = None;
    }

    pub(crate) fn close(&mut self) {
        self.open = false;
        self.document = None;
        self.draft = None;
        self.dirty = false;
        self.context_col = None;
        self.context_row = None;
    }

    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        if self.open && self.document != state.document {
            self.close();
        }
        self.dock_state.set_open(self.open);
    }

    pub(crate) fn draw(&mut self, ui: &Ui) -> Option<TableEditorAction> {
        if !self.open || self.draft.is_none() {
            return None;
        }
        let mut keep_open = true;
        let mut action = None;
        let _token = Self::dockable_window(ui, TABLE_EDITOR_WINDOW, &mut keep_open)
            .size([620.0, 540.0], imgui::Condition::FirstUseEver)
            .begin();
        if let Some(_win) = _token {
            crate::accessibility::record_dialog(ui, TABLE_EDITOR_WINDOW);
            if let Some(table) = self.draft.as_ref()
                && let Some(file) = table.source_filename()
            {
                ui.text(format!("CSV Table - {file}"));
                ui.separator();
            }
            if crate::accessibility::button(ui, "Table Layout", [0., 0.], true) {
                action = Some(TableEditorAction::OpenLayout);
            }
            ui.same_line();
            if crate::accessibility::button(ui, "Column Chooser", [0., 0.], true) {
                action = Some(TableEditorAction::OpenColumnChooser);
            }
            ui.same_line();
            if crate::accessibility::button(ui, "Sort", [0., 0.], true) {
                action = Some(TableEditorAction::OpenSort);
            }
            ui.same_line();
            if crate::accessibility::button(ui, "Export", [0., 0.], true) {
                action = Some(TableEditorAction::OpenExport);
            }
            ui.separator();

            self.draw_grid(ui);
            if let Some(menu_act) = self.draw_column_header_menu(ui) {
                action = Some(menu_act);
            }
            self.draw_row_selector_menu(ui);

            ui.separator();
            if crate::accessibility::button(ui, "OK", [0., 0.], true)
                && let Some(table) = self.draft.clone()
            {
                self.close();
                action = Some(TableEditorAction::Accept(table));
            }
            ui.same_line();
            if crate::accessibility::button(ui, "Cancel", [0., 0.], true) {
                self.close();
                action = Some(TableEditorAction::Cancel);
            }
            ui.same_line();
            let apply_dis = ui.begin_disabled(!self.dirty);
            if crate::accessibility::button(ui, "Apply", [0., 0.], self.dirty)
                && self.dirty
                && let Some(table) = self.draft.clone()
            {
                self.dirty = false;
                action = Some(TableEditorAction::Apply(table));
            }
            drop(apply_dis);
        }
        if !keep_open && action.is_none() {
            self.close();
            action = Some(TableEditorAction::Cancel);
        }
        action
    }

    fn draw_grid(&mut self, ui: &Ui) {
        let Some(table) = self.draft.as_mut() else {
            return;
        };
        let col_count = table.columns.len();
        let row_count = table.rows.len();
        let selector_w = 42.0f32;
        let col_w = 120.0f32;
        let row_h = 22.0f32;

        ui.child_window("##general-table-editor-grid")
            .size([0.0, 380.0])
            .border(true)
            .horizontal_scrollbar(true)
            .build(|| {
                // Header row
                let _ = ui.button_with_size("#", [selector_w, row_h]);
                for col_idx in 0..col_count {
                    ui.same_line();
                    let label = &table.columns[col_idx].heading;
                    let btn_label = if label.is_empty() {
                        format!("###tbl-hdr-{col_idx}")
                    } else {
                        format!("{label}###tbl-hdr-{col_idx}")
                    };
                    let _ = ui.button_with_size(&btn_label, [col_w, row_h]);
                    if ui.is_item_hovered() && ui.is_mouse_clicked(imgui::MouseButton::Right) {
                        self.context_col = Some(col_idx);
                        self.pending_col_menu = true;
                    }
                }

                // Data rows
                let draw_list = ui.get_window_draw_list();
                for row_idx in 0..row_count {
                    let row_start = ui.cursor_screen_pos();
                    let row_visible = table.rows[row_idx].visible;
                    let row_wrapped = table.rows[row_idx].wrap_at_row;

                    if row_wrapped {
                        let line_y = row_start[1] - 1.0;
                        let total_w = selector_w + (col_count as f32) * (col_w + 8.0);
                        draw_list
                            .add_line(
                                [row_start[0], line_y],
                                [row_start[0] + total_w, line_y],
                                [0.12, 0.16, 0.24, 1.0],
                            )
                            .thickness(3.5)
                            .build();
                    }

                    let row_tint = (!row_visible).then(|| {
                        (
                            ui.push_style_color(imgui::StyleColor::Button, [0.55, 0.56, 0.58, 0.7]),
                            ui.push_style_color(
                                imgui::StyleColor::FrameBg,
                                [0.55, 0.56, 0.58, 0.55],
                            ),
                        )
                    });

                    let _ = ui.button_with_size(
                        format!("{}###tbl-row-sel-{row_idx}", row_idx + 1),
                        [selector_w, row_h],
                    );
                    if ui.is_item_hovered() && ui.is_mouse_clicked(imgui::MouseButton::Right) {
                        self.context_row = Some(row_idx);
                        self.pending_row_menu = true;
                    }

                    if table.rows[row_idx].cells.len() < col_count {
                        table.rows[row_idx].cells.resize(col_count, String::new());
                    }
                    for col_idx in 0..col_count {
                        ui.same_line();
                        ui.set_next_item_width(col_w);
                        if ui
                            .input_text(
                                format!("##tbl-cell-{row_idx}-{col_idx}"),
                                &mut table.rows[row_idx].cells[col_idx],
                            )
                            .build()
                        {
                            self.dirty = true;
                        }
                    }
                    drop(row_tint);
                }
            });
    }

    fn draw_column_header_menu(&mut self, ui: &Ui) -> Option<TableEditorAction> {
        if std::mem::take(&mut self.pending_col_menu) {
            ui.open_popup(COL_HEADER_MENU);
        }
        let mut action = None;
        if let Some(_popup) = ui.begin_popup(COL_HEADER_MENU) {
            let col_idx = self.context_col.unwrap_or(0);
            if crate::accessibility::menu_item(ui, "Table Layout") {
                action = Some(TableEditorAction::OpenLayout);
            }
            if crate::accessibility::menu_item(ui, "Column Chooser") {
                action = Some(TableEditorAction::OpenColumnChooser);
            }
            if crate::accessibility::menu_item(ui, "Format Column") {
                action = Some(TableEditorAction::OpenFormatColumn(col_idx));
            }
            if crate::accessibility::menu_item(ui, "Column Width") {
                action = Some(TableEditorAction::OpenColumnWidth(col_idx));
            }
        }
        action
    }

    fn draw_row_selector_menu(&mut self, ui: &Ui) {
        if std::mem::take(&mut self.pending_row_menu) {
            ui.open_popup(ROW_SELECTOR_MENU);
        }
        let Some(_popup) = ui.begin_popup(ROW_SELECTOR_MENU) else {
            return;
        };
        let Some(row_idx) = self.context_row else {
            return;
        };
        let Some(table) = self.draft.as_mut() else {
            return;
        };
        let Some(row_snapshot) = table.rows.get(row_idx).cloned() else {
            return;
        };

        if crate::accessibility::menu_item_selected(ui, "Visible", row_snapshot.visible)
            && let Some(row) = table.rows.get_mut(row_idx)
        {
            row.visible = !row.visible;
            self.dirty = true;
        }
        if crate::accessibility::menu_item_selected(
            ui,
            "Wrap Table at Row",
            row_snapshot.wrap_at_row,
        ) && let Some(row) = table.rows.get_mut(row_idx)
        {
            row.wrap_at_row = !row.wrap_at_row;
            self.dirty = true;
        }
        ui.separator();
        if crate::accessibility::menu_item(ui, "Insert Row") {
            table.insert_row_after(row_idx);
            self.dirty = true;
        }
        let can_remove = !row_snapshot.source_derived;
        if crate::accessibility::menu_item_enabled(ui, "Remove Row", can_remove)
            && table.remove_row(row_idx)
        {
            self.dirty = true;
        }
        ui.separator();
        let can_static = row_snapshot.source_derived;
        let clicked_static = ui
            .menu_item_config("Static Value")
            .selected(row_snapshot.static_value)
            .enabled(can_static)
            .build();
        crate::accessibility::record_list_item(ui, "Static Value", can_static);
        if clicked_static && let Some(row) = table.rows.get_mut(row_idx) {
            row.static_value = !row.static_value;
            self.dirty = true;
        }
        let _ = crate::accessibility::menu_item_enabled(ui, "Merge Cells", false);
    }
}
