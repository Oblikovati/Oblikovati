// SPDX-License-Identifier: GPL-2.0-only
//! Sheet-space rendering, perimeter handles, and pointer interaction for drawing general tables.
use super::tool::{GeneralTableStage, GeneralTableTool};
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::drawing::{
    DrawingDocument, DrawingGeneralTableDefinition, GeneralTableLayout,
};

const TABLE_INK: [f32; 4] = [0.10, 0.11, 0.14, 1.0];
const HIGHLIGHT_COLOR: [f32; 4] = [0.16, 0.48, 0.86, 1.0];
const HANDLE_FILL: [f32; 4] = [0.98, 0.99, 1.0, 1.0];
const PREVIEW_COLOR: [f32; 4] = [0.16, 0.48, 0.86, 0.65];

/// Draw all placed general tables, selection/editor perimeter handles, and live placement preview.
pub(crate) fn draw_overlay(
    ui: &Ui,
    list: &imgui::DrawListMut<'_>,
    drawing: &DrawingDocument,
    tool: &GeneralTableTool,
    bounds: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    let sheet_idx = drawing.active_sheet();
    let editing_name = tool.editor.editing_table_name();
    list.with_clip_rect_intersect(bounds[0], bounds[1], || {
        for table in drawing.general_tables_on_sheet(sheet_idx) {
            let layout = table.layout();
            let is_highlighted = tool.selected_table.as_deref() == Some(table.name.as_str())
                || tool.highlighted_table.as_deref() == Some(table.name.as_str())
                || editing_name == Some(table.name.as_str());
            draw_general_table(ui, list, &layout, is_highlighted, bounds, dimensions);
        }
        if tool.stage == GeneralTableStage::PlaceOnSheet
            && let Some(hover) = tool.hover_sheet_mm
        {
            let p0 = screen_point(hover, bounds[0], bounds[1], dimensions);
            let p1 = screen_point(
                [hover[0] + 112.0, hover[1] - 48.0],
                bounds[0],
                bounds[1],
                dimensions,
            );
            list.add_rect(p0, p1, PREVIEW_COLOR).thickness(1.5).build();
        }
    });
}

fn draw_general_table(
    ui: &Ui,
    list: &imgui::DrawListMut<'_>,
    layout: &GeneralTableLayout,
    highlighted: bool,
    bounds: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    let to_screen = |pt| screen_point(pt, bounds[0], bounds[1], dimensions);
    let stroke = if highlighted {
        HIGHLIGHT_COLOR
    } else {
        TABLE_INK
    };
    for section in &layout.sections {
        for line in &section.lines {
            if line.start.into_iter().chain(line.end).all(f64::is_finite) {
                list.add_line(to_screen(line.start), to_screen(line.end), stroke)
                    .thickness(if highlighted { 1.4 } else { 1.0 })
                    .build();
            }
        }
        for label in section.labels.iter().filter(|l| !l.text.is_empty()) {
            let [x, y] = label.center;
            let [hw, hh] = [label.cell_size[0] * 0.5, label.cell_size[1] * 0.5];
            let lt = to_screen([x - hw, y + hh]);
            let rb = to_screen([x + hw, y - hh]);
            if lt.into_iter().chain(rb).any(|v| !v.is_finite()) {
                continue;
            }
            let min_p = [lt[0].min(rb[0]), lt[1].min(rb[1])];
            let max_p = [lt[0].max(rb[0]), lt[1].max(rb[1])];
            let [tw, th] = ui.calc_text_size(&label.text);
            let [cx, cy] = to_screen(label.center);
            list.with_clip_rect_intersect(min_p, max_p, || {
                let origin = [(cx - tw * 0.5).max(min_p[0] + 2.0), cy - th * 0.5];
                list.add_text(origin, TABLE_INK, &label.text);
            });
        }
    }
    if highlighted {
        let b0 = to_screen([layout.bounds_mm[0][0], layout.bounds_mm[1][1]]);
        let b1 = to_screen([layout.bounds_mm[1][0], layout.bounds_mm[0][1]]);
        let min_p = [b0[0].min(b1[0]) - 2.0, b0[1].min(b1[1]) - 2.0];
        let max_p = [b0[0].max(b1[0]) + 2.0, b0[1].max(b1[1]) + 2.0];
        list.add_rect(min_p, max_p, HIGHLIGHT_COLOR)
            .thickness(1.5)
            .build();
        for handle in layout.perimeter_handles_mm {
            let pt = to_screen(handle);
            let hmin = [pt[0] - 3.5, pt[1] - 3.5];
            let hmax = [pt[0] + 3.5, pt[1] + 3.5];
            list.add_rect(hmin, hmax, HANDLE_FILL).filled(true).build();
            list.add_rect(hmin, hmax, HIGHLIGHT_COLOR)
                .thickness(1.2)
                .build();
        }
    }
}

/// Handle sheet-space clicks, double-clicks, hover, and Escape for General Table.
/// Returns `true` if the event was consumed.
#[allow(clippy::too_many_arguments)]
pub(crate) fn handle_sheet_input(
    ui: &Ui,
    state: &GuiCommandState,
    drawing: &DrawingDocument,
    tool: &mut GeneralTableTool,
    bounds: [[f32; 2]; 2],
    dimensions: [f64; 2],
    hovered: bool,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    if tool.is_active() && ui.is_key_pressed(imgui::Key::Escape) {
        tool.cancel_placement();
        return true;
    }
    if !hovered {
        return false;
    }
    let mouse = ui.io().mouse_pos;
    let sheet_mm = sheet_point(mouse, bounds, dimensions);
    if tool.stage == GeneralTableStage::PlaceOnSheet {
        tool.hover_sheet_mm = Some(sheet_mm);
        if ui.is_mouse_clicked(imgui::MouseButton::Left) {
            tool.place_at(state, sheet_mm, actions);
            return true;
        }
        return true;
    }
    if tool.stage == GeneralTableStage::SelectView {
        if ui.is_mouse_clicked(imgui::MouseButton::Left) {
            let sheet = &drawing.sheets()[drawing.active_sheet()];
            if hit_test_any_view(sheet, sheet_mm) {
                tool.on_invalid_view_selected();
                return true;
            }
        }
        return true;
    }

    let sheet_idx = drawing.active_sheet();
    let tables = drawing.general_tables_on_sheet(sheet_idx);
    if ui.is_mouse_double_clicked(imgui::MouseButton::Left)
        && let Some(hit) = hit_test_table(&tables, sheet_mm)
    {
        tool.open_editor_for(state, &hit);
        return true;
    }
    if ui.is_mouse_clicked(imgui::MouseButton::Left)
        && let Some(hit) = hit_test_table(&tables, sheet_mm)
    {
        tool.selected_table = Some(hit);
        return true;
    }
    false
}

fn screen_point(
    point: [f64; 2],
    minimum: [f32; 2],
    maximum: [f32; 2],
    dimensions: [f64; 2],
) -> [f32; 2] {
    [
        minimum[0] + (point[0] / dimensions[0]) as f32 * (maximum[0] - minimum[0]),
        maximum[1] - (point[1] / dimensions[1]) as f32 * (maximum[1] - minimum[1]),
    ]
}

fn sheet_point(mouse: [f32; 2], bounds: [[f32; 2]; 2], dimensions: [f64; 2]) -> [f64; 2] {
    let w = (bounds[1][0] - bounds[0][0]).max(1.0);
    let h = (bounds[1][1] - bounds[0][1]).max(1.0);
    [
        f64::from((mouse[0] - bounds[0][0]) / w) * dimensions[0],
        f64::from((bounds[1][1] - mouse[1]) / h) * dimensions[1],
    ]
}

fn hit_test_table(tables: &[&DrawingGeneralTableDefinition], sheet_mm: [f64; 2]) -> Option<String> {
    let pad = 4.0;
    for table in tables.iter().rev() {
        let layout = table.layout();
        let [min_p, max_p] = layout.bounds_mm;
        if sheet_mm[0] >= min_p[0] - pad
            && sheet_mm[0] <= max_p[0] + pad
            && sheet_mm[1] >= min_p[1] - pad
            && sheet_mm[1] <= max_p[1] + pad
        {
            return Some(table.name.clone());
        }
    }
    None
}

fn hit_test_any_view(
    sheet: &oblikovati_model::drawing::DrawingSheetRecipe,
    sheet_mm: [f64; 2],
) -> bool {
    sheet.views.iter().any(|v| {
        let half = 45.0;
        (sheet_mm[0] - v.center_x_mm).abs() <= half && (sheet_mm[1] - v.center_y_mm).abs() <= half
    })
}
