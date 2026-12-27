// SPDX-License-Identifier: GPL-2.0-only
//! The sheets of the active drawing for the Model Browser (#4308).

use super::DesktopRuntime;
use oblikovati_api::{
    types::{
        DRAWING_VIEW_AUXILIARY, DRAWING_VIEW_BASE, DRAWING_VIEW_DETAIL, DRAWING_VIEW_DRAFT,
        DRAWING_VIEW_PROJECTED, DRAWING_VIEW_SECTION, DrawingViewType, SHEET_LANDSCAPE,
        SHEET_PORTRAIT, SHEET_SIZE_CUSTOM,
    },
    wire::{
        DrawingViewInfo, ListDrawingViewsResult, ListSheetsResult, METHOD_DRAWING_LIST_SHEETS,
        METHOD_DRAWING_VIEWS_LIST, SheetInfo,
    },
};
use oblikovati_foundation::DocumentKind;
use oblikovati_gui::declarative::view_models::drawing::{
    GuiDrawingAnnotationDefinition, GuiDrawingBaseViewDefinition, GuiDrawingDocument,
    GuiDrawingSheetRecipe,
};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn read_drawing(&mut self, issues: &mut Vec<String>) -> Option<GuiDrawingDocument> {
        if self.workspace.active_document()?.kind() != DocumentKind::Drawing {
            return None;
        }
        let listed: ListSheetsResult = self.query(METHOD_DRAWING_LIST_SHEETS, issues)?;
        let sheets = listed.sheets.unwrap_or_default();
        let active_sheet = sheets.iter().position(|sheet| sheet.active).unwrap_or(0);
        let mut sheets: Vec<_> = sheets.into_iter().map(sheet_recipe).collect();
        if let Some(sheet) = sheets.get_mut(active_sheet) {
            self.populate_active_sheet(sheet, issues);
        }
        Some(GuiDrawingDocument {
            sheets,
            active_sheet,
            model_reference: listed.model_reference,
            sheet_formats: self.workspace.active_sheet_formats(),
        })
    }

    fn populate_active_sheet(
        &mut self,
        sheet: &mut GuiDrawingSheetRecipe,
        issues: &mut Vec<String>,
    ) {
        // The API lists only the views of the active sheet.
        let views: Option<ListDrawingViewsResult> = self.query(METHOD_DRAWING_VIEWS_LIST, issues);
        let views = views.and_then(|reply| reply.views).unwrap_or_default();
        sheet.views = views
            .into_iter()
            .filter_map(|row| note(view_row(row), issues))
            .collect();
        self.complete_rows(&mut sheet.views);
        sheet.annotations = self.table_rows(issues);
    }

    /// The API gives no letter of a section or a detail and no change of a view, thus they come
    /// from the drawing. The scene of the sheet is not ready yet when the rows are read.
    fn complete_rows(&self, rows: &mut [GuiDrawingBaseViewDefinition]) {
        for view in self.workspace.active_drawing_views().unwrap_or_default() {
            if let Some(row) = rows.iter_mut().find(|row| row.name == view.name) {
                row.identifier = view.identifier;
                row.items = view.items;
            }
        }
    }

    /// The API lists a table without its cells, thus the tables come from the drawing (#4399).
    fn table_rows(&self, issues: &mut Vec<String>) -> Vec<GuiDrawingAnnotationDefinition> {
        let tables = self.workspace.sheet_tables();
        let tables = tables.map_err(|cause| cause.to_string());
        let read = |table| {
            let table = serde_json::from_value(table);
            let table = table.map_err(|cause| format!("general table: {cause}"));
            note(table, issues)
                .map(|table| GuiDrawingAnnotationDefinition::GeneralTable(Box::new(table)))
        };
        tables
            .unwrap_or_default()
            .into_iter()
            .filter_map(read)
            .collect()
    }
}

fn note<T>(row: Result<T, String>, issues: &mut Vec<String>) -> Option<T> {
    row.map_err(|cause| issues.push(cause)).ok()
}

fn sheet_recipe(sheet: SheetInfo) -> GuiDrawingSheetRecipe {
    let orientation = if sheet.height_mm > sheet.width_mm {
        SHEET_PORTRAIT
    } else {
        SHEET_LANDSCAPE
    };
    let title_block = if sheet.has_title_block { "Default" } else { "" };
    GuiDrawingSheetRecipe {
        // The real size is in the two lengths, also for a standard sheet.
        size: SHEET_SIZE_CUSTOM,
        width_mm: sheet.width_mm,
        height_mm: sheet.height_mm,
        orientation,
        border: sheet.has_border,
        border_h_zones: sheet.border_h_zones,
        border_v_zones: sheet.border_v_zones,
        title_block: title_block.into(),
        revision: sheet.revision,
        ..GuiDrawingSheetRecipe::a3_landscape(&sheet.name)
    }
}

fn view_row(view: DrawingViewInfo) -> Result<GuiDrawingBaseViewDefinition, String> {
    let center = [view.center_xmm, view.center_ymm];
    let mut row = GuiDrawingBaseViewDefinition::new(&view.name, view.scale, center)?;
    let kind = VIEW_KINDS.iter().find(|(name, _)| *name == view.type_);
    row.kind = kind.map(|(_, kind)| *kind).ok_or_else(|| {
        let (name, kind) = (&view.name, &view.type_);
        format!("drawing view {name:?} type {kind:?}: expected a view type of the API")
    })?;
    row.parent_view = Some(view.base_view).filter(|parent| !parent.is_empty());
    Ok(row)
}

const VIEW_KINDS: [(&str, DrawingViewType); 6] = [
    ("base", DRAWING_VIEW_BASE),
    ("projected", DRAWING_VIEW_PROJECTED),
    ("section", DRAWING_VIEW_SECTION),
    ("detail", DRAWING_VIEW_DETAIL),
    ("auxiliary", DRAWING_VIEW_AUXILIARY),
    ("draft", DRAWING_VIEW_DRAFT),
];
