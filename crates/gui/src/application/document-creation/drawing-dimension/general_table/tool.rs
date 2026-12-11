// SPDX-License-Identifier: GPL-2.0-only
//! Interactive General Table command state machine, sub-dialog coordination, and browser integration.
use super::column_dialogs::{
    ColumnChooserOutcome, FormatColumnOutcome, GeneralTableColumnChooser, GeneralTableColumnWidth,
    GeneralTableFormatColumn,
};
use super::create_dialog::{
    GeneralTableCreateDialog, GeneralTableSourceBrowser, GeneralTableViewWarning,
    PendingTableSource, SourceBrowserOutcome, TableCreateOutcome,
};
use super::editor_dialog::{GeneralTableEditorDialog, TableEditorAction};
use super::layout_dialog::{GeneralTableLayoutDialog, TableLayoutOutcome};
use super::sort_and_export_dialogs::{
    GeneralTableExportDialog, GeneralTableExportOptions, GeneralTableSortDialog, SortTableOutcome,
};
use crate::declarative::view_models::drawing::GuiDrawingGeneralTableDefinition as DrawingGeneralTableDefinition;
use crate::dockable_lifecycle::DockRegistry;
use crate::{GuiCommandState, GuiDrawingDimensionAction, GuiShellAction};
use imgui::Ui;

/// Interactive stage of the Annotate > Table > General Table workflow.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum GeneralTableStage {
    #[default]
    Idle,
    CreateDialog,
    SelectView,
    PlaceOnSheet,
}

/// Owns the interactive state and dockable dialogs for Drawing General Table.
#[derive(Default)]
pub(crate) struct GeneralTableTool {
    pub(crate) stage: GeneralTableStage,
    pub(crate) document: Option<u64>,
    pub(crate) pending_source: Option<PendingTableSource>,
    pub(crate) hover_sheet_mm: Option<[f64; 2]>,
    pub(crate) selected_table: Option<String>,
    pub(crate) highlighted_table: Option<String>,
    pub(crate) create_dialog: GeneralTableCreateDialog,
    pub(crate) source_browser: GeneralTableSourceBrowser,
    pub(crate) view_warning: GeneralTableViewWarning,
    pub(crate) editor: GeneralTableEditorDialog,
    pub(crate) layout_dialog: GeneralTableLayoutDialog,
    pub(crate) column_chooser: GeneralTableColumnChooser,
    pub(crate) format_column: GeneralTableFormatColumn,
    pub(crate) column_width: GeneralTableColumnWidth,
    pub(crate) sort_dialog: GeneralTableSortDialog,
    pub(crate) export_dialog: GeneralTableExportDialog,
    pub(crate) export_options: GeneralTableExportOptions,
    redraw_frames: u8,
}

impl GeneralTableTool {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        self.create_dialog.register_dockable(registry)?;
        self.source_browser.register_dockable(registry)?;
        self.view_warning.register_dockable(registry)?;
        self.editor.register_dockable(registry)?;
        self.layout_dialog.register_dockable(registry)?;
        self.column_chooser.register_dockable(registry)?;
        self.format_column.register_dockable(registry)?;
        self.column_width.register_dockable(registry)?;
        self.sort_dialog.register_dockable(registry)?;
        self.export_dialog.register_dockable(registry)?;
        self.export_options.register_dockable(registry)
    }

    pub(crate) fn is_active(&self) -> bool {
        !matches!(self.stage, GeneralTableStage::Idle)
    }

    pub(crate) fn needs_frame(&self) -> bool {
        self.is_active()
            || self.create_dialog.is_open()
            || self.source_browser.is_open()
            || self.view_warning.is_open()
            || self.editor.is_open()
            || self.layout_dialog.is_open()
            || self.column_chooser.is_open()
            || self.format_column.is_open()
            || self.column_width.is_open()
            || self.sort_dialog.is_open()
            || self.export_dialog.is_open()
            || self.export_options.is_open()
            || self.redraw_frames > 0
    }

    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        match self.stage {
            GeneralTableStage::Idle => None,
            GeneralTableStage::CreateDialog => Some("Configure table source or dimensions"),
            GeneralTableStage::SelectView => Some("Select a drawing view for table creation"),
            GeneralTableStage::PlaceOnSheet => Some("Click a location on the sheet to place table"),
        }
    }

    pub(crate) fn start(&mut self, state: &GuiCommandState) {
        let Some(doc_id) = state.document else {
            return;
        };
        self.cancel();
        self.document = Some(doc_id);
        self.stage = GeneralTableStage::CreateDialog;
        self.create_dialog.open_fresh(doc_id);
        self.redraw_frames = 3;
    }

    pub(crate) fn open_editor_for(&mut self, state: &GuiCommandState, table_name: &str) {
        let Some(doc_id) = state.document else {
            return;
        };
        let Some(drawing) = state.drawing_documents.get(&doc_id) else {
            return;
        };
        let Some(table) = drawing.general_table(drawing.active_sheet(), table_name) else {
            return;
        };
        self.cancel_placement();
        self.document = Some(doc_id);
        self.selected_table = Some(table.name.clone());
        self.editor.open_for(doc_id, table);
        self.redraw_frames = 3;
    }

    pub(crate) fn cancel_placement(&mut self) {
        self.stage = GeneralTableStage::Idle;
        self.pending_source = None;
        self.hover_sheet_mm = None;
        self.create_dialog.close();
        self.source_browser.close();
        self.view_warning.close();
    }

    pub(crate) fn cancel(&mut self) {
        self.cancel_placement();
        self.editor.close();
        self.layout_dialog.close();
        self.column_chooser.close();
        self.format_column.close();
        self.column_width.close();
        self.sort_dialog.close();
        self.export_dialog.close();
        self.export_options.close();
        self.document = None;
    }

    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        if self.redraw_frames > 0 {
            self.redraw_frames -= 1;
        }
        if self.document.is_some() && self.document != state.document {
            self.cancel();
        }
        self.create_dialog.sync_before_docking(state);
        self.source_browser.sync_before_docking();
        self.view_warning.sync_before_docking();
        self.editor.sync_before_docking(state);
        self.layout_dialog.sync_before_docking();
        self.column_chooser.sync_before_docking();
        self.format_column.sync_before_docking();
        self.column_width.sync_before_docking();
        self.sort_dialog.sync_before_docking();
        self.export_dialog.sync_before_docking();
        self.export_options.sync_before_docking();
    }

    /// Place the pending table at `sheet_mm` and emit `CreateGeneralTable`.
    pub(crate) fn place_at(
        &mut self,
        state: &GuiCommandState,
        sheet_mm: [f64; 2],
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(doc_id) = state.document else {
            return;
        };
        let Some(pending) = self.pending_source.take() else {
            return;
        };
        let table = match pending {
            PendingTableSource::Empty { columns, rows } => {
                DrawingGeneralTableDefinition::empty("TABLE", sheet_mm, columns, rows)
            }
            PendingTableSource::Csv {
                path,
                use_first_row_as_headers,
            } => {
                let Ok(content) = std::fs::read_to_string(&path) else {
                    self.stage = GeneralTableStage::Idle;
                    return;
                };
                match DrawingGeneralTableDefinition::from_csv(
                    "TABLE",
                    sheet_mm,
                    path,
                    &content,
                    use_first_row_as_headers,
                ) {
                    Ok(table) => table,
                    Err(_) => {
                        self.stage = GeneralTableStage::Idle;
                        return;
                    }
                }
            }
        };
        actions.push(GuiShellAction::DrawingDimension(
            GuiDrawingDimensionAction::CreateGeneralTable {
                drawing: doc_id,
                table: Box::new(table),
            },
        ));
        self.stage = GeneralTableStage::Idle;
        self.hover_sheet_mm = None;
        self.redraw_frames = 3;
    }

    pub(crate) fn on_invalid_view_selected(&mut self) {
        self.stage = GeneralTableStage::CreateDialog;
        self.create_dialog.select_view_active = false;
        self.view_warning.show();
        self.redraw_frames = 3;
    }

    pub(crate) fn draw_dialogs(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if let Some(outcome) = self.create_dialog.draw(ui) {
            match outcome {
                TableCreateOutcome::SelectView => {
                    self.stage = GeneralTableStage::SelectView;
                }
                TableCreateOutcome::BrowseSource => {
                    self.source_browser.open_browser();
                }
                TableCreateOutcome::Accepted(pending) => {
                    self.pending_source = Some(pending);
                    self.stage = GeneralTableStage::PlaceOnSheet;
                }
                TableCreateOutcome::Cancelled => {
                    self.cancel_placement();
                }
            }
            self.redraw_frames = 3;
        }
        if let Some(outcome) = self.source_browser.draw(ui) {
            if let SourceBrowserOutcome::Selected(path) = outcome {
                self.create_dialog.set_csv_source(path);
            }
            self.redraw_frames = 3;
        }
        self.view_warning.draw(ui);

        if let Some(act) = self.editor.draw(ui) {
            self.handle_editor_action(act, state, actions);
            self.redraw_frames = 3;
        }
        self.draw_sub_dialogs(ui);
    }

    fn handle_editor_action(
        &mut self,
        act: TableEditorAction,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(doc_id) = state.document else {
            return;
        };
        match act {
            TableEditorAction::OpenLayout => {
                if let Some(table) = self.editor.draft.as_ref() {
                    self.layout_dialog.open_for(table);
                }
            }
            TableEditorAction::OpenColumnChooser => {
                if let Some(table) = self.editor.draft.as_ref() {
                    self.column_chooser.open_for(table);
                }
            }
            TableEditorAction::OpenFormatColumn(idx) => {
                if let Some(col) = self.editor.draft.as_ref().and_then(|t| t.columns.get(idx)) {
                    self.format_column.open_for(idx, col);
                }
            }
            TableEditorAction::OpenColumnWidth(idx) => {
                if let Some(col) = self.editor.draft.as_ref().and_then(|t| t.columns.get(idx)) {
                    self.column_width.open_for(idx, col.width_mm);
                }
            }
            TableEditorAction::OpenSort => {
                if let Some(table) = self.editor.draft.as_ref() {
                    self.sort_dialog.open_for(table);
                }
            }
            TableEditorAction::OpenExport => {
                if let Some(table) = self.editor.draft.as_ref() {
                    self.export_dialog.open_for(table);
                }
            }
            TableEditorAction::Apply(table) | TableEditorAction::Accept(table) => {
                actions.push(GuiShellAction::DrawingDimension(
                    GuiDrawingDimensionAction::UpdateGeneralTable {
                        drawing: doc_id,
                        table: Box::new(table),
                    },
                ));
            }
            TableEditorAction::Cancel => {}
        }
    }

    fn draw_sub_dialogs(&mut self, ui: &Ui) {
        if let Some(TableLayoutOutcome::Accepted(draft)) = self.layout_dialog.draw(ui)
            && let Some(table) = self.editor.draft.as_mut()
            && draft.apply_to(table)
        {
            self.editor.dirty = true;
            self.redraw_frames = 3;
        }
        if let Some(ColumnChooserOutcome::Accepted(order)) = self.column_chooser.draw(ui)
            && let Some(table) = self.editor.draft.as_mut()
        {
            let current_order: Vec<usize> = table.columns.iter().map(|c| c.id).collect();
            if current_order != order {
                reorder_table_columns(table, &order);
                self.editor.dirty = true;
                self.redraw_frames = 3;
            }
        }
        if let Some(FormatColumnOutcome::Accepted {
            column_index,
            column,
        }) = self.format_column.draw(ui)
            && let Some(slot) = self
                .editor
                .draft
                .as_mut()
                .and_then(|t| t.columns.get_mut(column_index))
        {
            *slot = column;
            self.editor.dirty = true;
            self.redraw_frames = 3;
        }
        if let Some((col_idx, width_mm)) = self.column_width.draw(ui)
            && let Some(slot) = self
                .editor
                .draft
                .as_mut()
                .and_then(|t| t.columns.get_mut(col_idx))
        {
            slot.width_mm = width_mm;
            self.editor.dirty = true;
            self.redraw_frames = 3;
        }
        if let Some(SortTableOutcome::Accepted(keys)) = self.sort_dialog.draw(ui)
            && !keys.is_empty()
            && let Some(table) = self.editor.draft.as_mut()
        {
            table.sort_rows(&keys);
            self.editor.dirty = true;
            self.redraw_frames = 3;
        }
        if self.export_dialog.draw(ui)
            && let Some(table) = self.editor.draft.as_ref()
        {
            self.export_options
                .open_for(table, self.export_dialog.format);
            self.redraw_frames = 3;
        }
        self.export_options.draw(ui);
    }
}

fn reorder_table_columns(table: &mut DrawingGeneralTableDefinition, new_order: &[usize]) {
    let old_cols = table.columns.clone();
    let index_map: Vec<usize> = new_order
        .iter()
        .filter_map(|id| old_cols.iter().position(|c| c.id == *id))
        .collect();
    if index_map.len() != old_cols.len() {
        return;
    }
    table.columns = index_map.iter().map(|&idx| old_cols[idx].clone()).collect();
    for row in &mut table.rows {
        let old_cells = row.cells.clone();
        row.cells = index_map
            .iter()
            .map(|&idx| old_cells.get(idx).cloned().unwrap_or_default())
            .collect();
    }
}
