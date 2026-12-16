// SPDX-License-Identifier: GPL-2.0-only
//! Drawing browser row and context menu for general tables (Edit, Update, Table, Rotate).
use crate::application::workspace_layout::browser_view::BrowserView;
use crate::declarative::view_models::drawing::{
    GuiDrawingDocument as DrawingDocument,
    GuiDrawingGeneralTableDefinition as DrawingGeneralTableDefinition,
};
use crate::{GuiDrawingDimensionAction, GuiShellAction};
use imgui::{MouseButton, Ui};

/// Find the general table matching a browser row label on `branch`.
pub(crate) fn find_table<'a>(
    drawing: Option<&'a DrawingDocument>,
    branch: usize,
    row_label: &str,
) -> Option<&'a DrawingGeneralTableDefinition> {
    if branch == 0 {
        return None;
    }
    let sheet_idx = branch - 1;
    let doc = drawing?;
    doc.general_tables_on_sheet(sheet_idx)
        .into_iter()
        .find(|table| table.browser_label() == row_label || table.name == row_label)
}

/// Render a general table browser row with selection, double-click edit, and right-click menu.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_table_row(
    ui: &Ui,
    drawing_id: Option<u64>,
    table: &DrawingGeneralTableDefinition,
    (branch, row): (usize, usize),
    display_label: &str,
    selected: bool,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let clicked = ui
        .selectable_config(format!("     {display_label}###draw-row-{branch}-{row}"))
        .selected(selected)
        .build();
    let min = ui.item_rect_min();
    super::browser_art::prefix(
        ui,
        view,
        crate::icons::IconGlyph::DrawingGeneralTable,
        [min[0] + 2.0, min[1]],
    );
    if clicked {
        view.selected_drawing_table = Some(table.name.clone());
    }
    if ui.is_item_hovered() && ui.is_mouse_double_clicked(MouseButton::Left) {
        view.edit_drawing_table = Some(table.name.clone());
    }
    let popup_id = format!("##draw-table-menu-{branch}-{row}");
    if ui.is_item_hovered() && ui.is_mouse_clicked(MouseButton::Right) {
        view.selected_row = Some((branch, row));
        view.selected_drawing_table = Some(table.name.clone());
        view.highlighted_drawing_table = Some(table.name.clone());
        ui.open_popup(&popup_id);
    }
    if let Some(_popup) = ui.begin_popup(&popup_id) {
        view.highlighted_drawing_table = Some(table.name.clone());
        if crate::accessibility::menu_item(ui, "Edit") {
            view.edit_drawing_table = Some(table.name.clone());
        }
        let can_update = table.is_csv_out_of_date();
        if crate::accessibility::menu_item_enabled(ui, "Update", can_update)
            && can_update
            && let Some(doc_id) = drawing_id
            && let Some(path) = table.csv_path()
            && let Ok(content) = std::fs::read_to_string(path)
        {
            actions.push(GuiShellAction::DrawingDimension(
                GuiDrawingDimensionAction::UpdateGeneralTablesFromCsv {
                    drawing: doc_id,
                    csv_path: path.to_owned(),
                    content,
                },
            ));
        }
        ui.separator();
        if let Some(_table_sub) = ui.begin_menu("Table") {
            let is_split = table.rows.iter().skip(1).any(|r| r.wrap_at_row);
            let _ = crate::accessibility::menu_item_enabled(ui, "Split Table", false);
            let _ = crate::accessibility::menu_item_enabled(ui, "Un-split Table", is_split);
        }
        crate::accessibility::record_list_item(ui, "Table", true);
        if let Some(_rot_sub) = ui.begin_menu("Rotate") {
            if crate::accessibility::menu_item(ui, "Rotate 90 CW")
                && let Some(doc_id) = drawing_id
            {
                let mut updated = table.clone();
                updated.rotate_by(90);
                actions.push(GuiShellAction::DrawingDimension(
                    GuiDrawingDimensionAction::UpdateGeneralTable {
                        drawing: doc_id,
                        table: Box::new(updated),
                    },
                ));
            }
            if crate::accessibility::menu_item(ui, "Rotate 90 CCW")
                && let Some(doc_id) = drawing_id
            {
                let mut updated = table.clone();
                updated.rotate_by(-90);
                actions.push(GuiShellAction::DrawingDimension(
                    GuiDrawingDimensionAction::UpdateGeneralTable {
                        drawing: doc_id,
                        table: Box::new(updated),
                    },
                ));
            }
        }
        crate::accessibility::record_list_item(ui, "Rotate", true);
    }
    clicked
}
