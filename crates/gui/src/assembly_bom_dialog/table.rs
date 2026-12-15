// SPDX-License-Identifier: GPL-2.0-only
//! Scrollable BOM table with resizable columns, text truncation, cell selection, and header menu.
use super::AssemblyBomDialog;
use imgui::Ui;
use oblikovati_model::assembly_bom::{BomColumnId, BomSortDirection, BomSortKey};

const MIN_COLUMN_WIDTH: f32 = 28.;
const MAX_COLUMN_WIDTH: f32 = 420.;
const DIVIDER_WIDTH: f32 = 6.;
const CELL_PAD_X: f32 = 10.;
const ROW_HEIGHT: f32 = 24.;

pub(super) fn draw_table(ui: &Ui, dialog: &mut AssemblyBomDialog, height: f32) {
    let columns = dialog.active_columns();
    let widths: Vec<f32> = columns
        .iter()
        .map(|col| {
            *dialog
                .column_widths
                .entry(col.clone())
                .or_insert_with(|| col.default_width())
        })
        .collect();
    let total_width: f32 = widths.iter().sum::<f32>() + columns.len() as f32 * DIVIDER_WIDTH + 16.;
    let child_flags =
        imgui::WindowFlags::HORIZONTAL_SCROLLBAR | imgui::WindowFlags::ALWAYS_VERTICAL_SCROLLBAR;
    ui.child_window("##bom-table-scroll")
        .size([0., height])
        .border(true)
        .flags(child_flags)
        .build(|| {
            draw_header_row(ui, dialog, &columns, &widths);
            ui.separator();
            if dialog.is_active_view_enabled() {
                draw_body_rows(ui, dialog, &columns, &widths);
            } else {
                // Keep horizontal extent so the horizontal scrollbar and header layout remain stable.
                ui.dummy([total_width, 1.]);
            }
            draw_column_header_menu(ui, dialog);
        });
}

fn draw_header_row(
    ui: &Ui,
    dialog: &mut AssemblyBomDialog,
    columns: &[BomColumnId],
    widths: &[f32],
) {
    for (index, (col, &width)) in columns.iter().zip(widths.iter()).enumerate() {
        if index > 0 {
            ui.same_line_with_spacing(0., 0.);
        }
        let header_id = format!("{}##bom-col-hdr-{index}", col.label());
        let _ = ui.button_with_size(&header_id, [width, ROW_HEIGHT]);
        crate::accessibility::record_button(ui, col.label(), true);
        if ui.is_item_clicked_with_button(imgui::MouseButton::Right) {
            dialog.context_column = Some(col.clone());
            ui.open_popup("##bom-col-header-menu");
        }
        ui.same_line_with_spacing(0., 0.);
        let divider_id = format!("##bom-col-div-{index}");
        ui.invisible_button(&divider_id, [DIVIDER_WIDTH, ROW_HEIGHT]);
        if ui.is_item_hovered() || ui.is_item_active() {
            ui.set_mouse_cursor(Some(imgui::MouseCursor::ResizeEW));
        }
        if ui.is_item_active() {
            let delta = ui.io().mouse_delta[0];
            if delta.abs() > 0.01 {
                let entry = dialog
                    .column_widths
                    .entry(col.clone())
                    .or_insert_with(|| col.default_width());
                *entry = (*entry + delta).clamp(MIN_COLUMN_WIDTH, MAX_COLUMN_WIDTH);
                dialog.best_fit_all = false;
            }
        }
    }
}

fn draw_body_rows(
    ui: &Ui,
    dialog: &mut AssemblyBomDialog,
    columns: &[BomColumnId],
    widths: &[f32],
) {
    let row_count = dialog.active_rows().len();
    let mut clicked_cell: Option<(usize, BomColumnId, String)> = None;
    for row_index in 0..row_count {
        for (col_index, (col, &width)) in columns.iter().zip(widths.iter()).enumerate() {
            if col_index > 0 {
                ui.same_line_with_spacing(0., DIVIDER_WIDTH);
            }
            let row_data = &dialog.active_rows()[row_index];
            let full_text = row_data.cell_text(col);
            let display_raw = if row_data.virtual_ && *col == BomColumnId::PartNumber {
                format!("[V] {full_text}")
            } else {
                full_text.clone()
            };
            let display_text = truncate_to_width(ui, &display_raw, (width - CELL_PAD_X).max(12.));
            let selected = dialog
                .selected_cell
                .as_ref()
                .is_some_and(|(r, c)| *r == row_index && c == col);
            let cell_id = format!("{display_text}##bom-cell-{row_index}-{col_index}");
            let chosen = ui
                .selectable_config(&cell_id)
                .selected(selected)
                .size([width, ROW_HEIGHT])
                .build();
            crate::accessibility::record_list_item(ui, &full_text, true);
            if chosen {
                clicked_cell = Some((row_index, col.clone(), full_text));
            }
        }
    }
    if let Some((row_index, col, full_text)) = clicked_cell {
        dialog.selected_cell = Some((row_index, col));
        dialog.formula_bar_text = full_text;
    }
}

fn draw_column_header_menu(ui: &Ui, dialog: &mut AssemblyBomDialog) {
    let Some(_popup) = ui.begin_popup("##bom-col-header-menu") else {
        return;
    };
    let target = dialog.context_column.clone();
    if crate::accessibility::menu_item(ui, "Sort Ascending")
        && let Some(col) = target.clone()
    {
        dialog.sort_spec.clear();
        dialog.sort_spec.keys[0] = BomSortKey {
            column: Some(col),
            direction: BomSortDirection::Ascending,
        };
        dialog.apply_sort_to_active();
    }
    if crate::accessibility::menu_item(ui, "Sort Descending")
        && let Some(col) = target.clone()
    {
        dialog.sort_spec.clear();
        dialog.sort_spec.keys[0] = BomSortKey {
            column: Some(col),
            direction: BomSortDirection::Descending,
        };
        dialog.apply_sort_to_active();
    }
    let _ = crate::accessibility::menu_item(ui, "Runtime Column Customization");
    if crate::accessibility::menu_item(ui, "Clear Sort") {
        dialog.sort_spec.clear();
    }
    ui.separator();
    if crate::accessibility::menu_item_selected(
        ui,
        "Best Fit (all columns)",
        dialog.best_fit_all,
    ) {
        dialog.best_fit_all = !dialog.best_fit_all;
        if dialog.best_fit_all {
            dialog.column_widths.clear();
        }
    }
    let best_fit_disabled = ui.begin_disabled(dialog.best_fit_all);
    if crate::accessibility::menu_item_enabled(ui, "Best Fit", !dialog.best_fit_all)
        && let Some(col) = target
    {
        dialog
            .column_widths
            .insert(col.clone(), col.default_width());
    }
    drop(best_fit_disabled);
    ui.separator();
    if crate::accessibility::menu_item(ui, "Add Custom iProperty Columns") {
        dialog.modals.open_custom_props(&dialog.custom_columns);
    }
    let _ = crate::accessibility::menu_item(ui, "Add Instance Property Columns");
}

fn truncate_to_width(ui: &Ui, text: &str, max_width: f32) -> String {
    if text.is_empty() || ui.calc_text_size(text)[0] <= max_width {
        return text.to_owned();
    }
    let ellipsis = "...";
    let ellipsis_w = ui.calc_text_size(ellipsis)[0];
    if ellipsis_w >= max_width {
        return ellipsis.to_owned();
    }
    let mut candidate = String::new();
    for ch in text.chars() {
        candidate.push(ch);
        let measured = ui.calc_text_size(&candidate)[0] + ellipsis_w;
        if measured > max_width {
            candidate.pop();
            break;
        }
    }
    candidate.push_str(ellipsis);
    candidate
}
