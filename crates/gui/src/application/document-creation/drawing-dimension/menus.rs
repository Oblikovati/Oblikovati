// SPDX-License-Identifier: GPL-2.0-only
//! Context menus for active General Dimension placement and placed drawing dimensions.
use super::edit_dialog::EditDimensionTab;
use super::pick::DimensionTypeChoice;
use super::style_editor::StyleEditorTab;
use super::tool::{
    ACTIVE_CONTEXT_MENU, ArrowheadEnd, GeneralDimensionStage, GeneralDimensionTool,
    PLACED_CONTEXT_MENU, find_dimension,
};
use crate::{GuiCommandState, GuiDrawingDimensionAction, GuiShellAction};
use imgui::Ui;

const PRECISION_MENU_LABELS: [&str; 9] = [
    "0",
    "0.1",
    "0.12",
    "0.123",
    "0.1234",
    "0.12345",
    "0.123456",
    "0.1234567",
    "0.12345678",
];

pub(super) fn draw_context_menus(
    tool: &mut GeneralDimensionTool,
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_active_command_menu(tool, ui);
    draw_placed_dimension_menu(tool, ui, state, actions);
}

fn draw_active_command_menu(tool: &mut GeneralDimensionTool, ui: &Ui) {
    if tool.take_pending_active_menu() {
        ui.open_popup(ACTIVE_CONTEXT_MENU);
    }
    let Some(_popup) = ui.begin_popup(ACTIVE_CONTEXT_MENU) else {
        return;
    };
    if ui.menu_item("OK") || ui.menu_item("Cancel") {
        tool.cancel();
    }
    if tool.selected_edges.len() >= 2 {
        ui.separator();
        if ui
            .menu_item_config("Arrowheads Inside")
            .selected(tool.arrowheads_inside)
            .build()
        {
            tool.arrowheads_inside = !tool.arrowheads_inside;
        }
        let _ = ui.menu_item("Intersection");
        if let Some(_sub) = ui.begin_menu("Dimension Type") {
            let parallel_checked =
                matches!(tool.forced_type, None | Some(DimensionTypeChoice::Parallel));
            if ui
                .menu_item_config("Parallel")
                .selected(parallel_checked)
                .build()
            {
                tool.forced_type = Some(DimensionTypeChoice::Parallel);
            }
            for (label, choice) in [
                ("Horizontal", DimensionTypeChoice::Horizontal),
                ("Vertical", DimensionTypeChoice::Vertical),
                ("Aligned", DimensionTypeChoice::Aligned),
            ] {
                if ui
                    .menu_item_config(label)
                    .selected(tool.forced_type == Some(choice))
                    .build()
                {
                    tool.forced_type = Some(choice);
                    tool.mark_redraw();
                }
            }
            if ui.menu_item("Rotated") {
                tool.selected_edges.clear();
                tool.forced_type = None;
                tool.stage = GeneralDimensionStage::RotatedSelectReference;
                tool.mark_redraw();
            }
            if ui.menu_item("Linear Sum") {
                tool.selected_edges.clear();
                tool.forced_type = None;
                tool.stage = GeneralDimensionStage::LinearSumSelectSpacing;
                tool.mark_redraw();
            }
        }
    }
    ui.separator();
    for item in ["Snap Settings", "Zoom", "Pan", "Previous View", "How To"] {
        let _ = ui.menu_item(item);
    }
}

fn draw_placed_dimension_menu(
    tool: &mut GeneralDimensionTool,
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    if tool.take_pending_placed_menu().is_some() {
        ui.open_popup(PLACED_CONTEXT_MENU);
    }
    let Some(_popup) = ui.begin_popup(PLACED_CONTEXT_MENU) else {
        return;
    };
    let Some(dim_name) = tool.selected_dimension.clone() else {
        return;
    };
    let Some(doc_id) = state.document else {
        return;
    };
    let Some(dim) = find_dimension(state, &dim_name) else {
        return;
    };
    if ui.menu_item("Repeat General Dimension") {
        tool.start(state);
    }
    let _ = ui.menu_item("Select Other");
    if ui.menu_item("Delete") {
        actions.push(GuiShellAction::DrawingDimension(
            GuiDrawingDimensionAction::Delete {
                drawing: doc_id,
                name: dim_name.clone(),
            },
        ));
        tool.selected_dimension = None;
    }
    if ui.menu_item("Move Dimension") {
        tool.stage = GeneralDimensionStage::MoveSelectTarget {
            dimension_name: dim_name.clone(),
            source_view: dim.view_name.clone(),
        };
        tool.mark_redraw();
    }
    draw_options_submenu(ui, doc_id, &dim, actions);
    draw_precision_submenu(ui, state, doc_id, &dim, actions);
    ui.separator();
    if ui.menu_item("Edit") {
        tool.edit_dialog.open_for(doc_id, dim.clone(), false, None);
    }
    if ui.menu_item("Text") {
        tool.edit_dialog
            .open_for(doc_id, dim.clone(), false, Some(EditDimensionTab::Text));
    }
    if ui.menu_item("Edit 1st Arrowhead") {
        tool.arrowhead_palette
            .open_for(doc_id, ArrowheadEnd::First, dim.clone());
    }
    if ui.menu_item("Edit 2nd Arrowhead") {
        tool.arrowhead_palette
            .open_for(doc_id, ArrowheadEnd::Second, dim.clone());
    }
    if ui.menu_item("Edit Dimension Style")
        && let Some(drawing) = state.drawing_documents.get(&doc_id)
    {
        let style = drawing.resolve_dimension_style(dim.style_name.as_deref());
        tool.style_editor
            .open_for(doc_id, style, StyleEditorTab::Units);
    }
}

fn draw_options_submenu(
    ui: &Ui,
    doc_id: u64,
    dim: &oblikovati_model::drawing::DrawingDimensionDefinition,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_opt) = ui.begin_menu("Options") else {
        return;
    };
    let both = dim.first_arrowhead_inside && dim.second_arrowhead_inside;
    if ui
        .menu_item_config("Arrowheads Inside")
        .selected(both)
        .build()
    {
        let mut updated = dim.clone();
        updated.first_arrowhead_inside = !both;
        updated.second_arrowhead_inside = !both;
        actions.push(GuiShellAction::DrawingDimension(
            GuiDrawingDimensionAction::Update {
                drawing: doc_id,
                dimension: Box::new(updated),
            },
        ));
    }
    if ui
        .menu_item_config("1st Arrowhead Inside")
        .selected(dim.first_arrowhead_inside)
        .build()
    {
        let mut updated = dim.clone();
        updated.first_arrowhead_inside = !updated.first_arrowhead_inside;
        actions.push(GuiShellAction::DrawingDimension(
            GuiDrawingDimensionAction::Update {
                drawing: doc_id,
                dimension: Box::new(updated),
            },
        ));
    }
    if ui
        .menu_item_config("2nd Arrowhead Inside")
        .selected(dim.second_arrowhead_inside)
        .build()
    {
        let mut updated = dim.clone();
        updated.second_arrowhead_inside = !updated.second_arrowhead_inside;
        actions.push(GuiShellAction::DrawingDimension(
            GuiDrawingDimensionAction::Update {
                drawing: doc_id,
                dimension: Box::new(updated),
            },
        ));
    }
    if ui.menu_item_config("Leader").selected(dim.leader).build() {
        let mut updated = dim.clone();
        updated.leader = !updated.leader;
        actions.push(GuiShellAction::DrawingDimension(
            GuiDrawingDimensionAction::Update {
                drawing: doc_id,
                dimension: Box::new(updated),
            },
        ));
    }
}

fn draw_precision_submenu(
    ui: &Ui,
    state: &GuiCommandState,
    doc_id: u64,
    dim: &oblikovati_model::drawing::DrawingDimensionDefinition,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_prec) = ui.begin_menu("Precision") else {
        return;
    };
    let cur = state
        .drawing_documents
        .get(&doc_id)
        .map(|d| d.resolve_dimension_style(dim.style_name.as_deref()))
        .map_or(2, |s| dim.effective_precision(&s));
    for (idx, label) in PRECISION_MENU_LABELS.iter().enumerate() {
        if ui.menu_item_config(label).selected(cur == idx).build() {
            let mut updated = dim.clone();
            updated.precision = Some(idx as u8);
            actions.push(GuiShellAction::DrawingDimension(
                GuiDrawingDimensionAction::Update {
                    drawing: doc_id,
                    dimension: Box::new(updated),
                },
            ));
        }
    }
}
