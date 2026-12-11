// SPDX-License-Identifier: GPL-2.0-only
//! Context menus for active General Dimension placement and placed drawing dimensions.
use super::baseline_set_ops::{arrange_baseline_set, make_origin_in_set};
use super::edit_dialog::EditDimensionTab;
use super::pick::DimensionTypeChoice;
use super::style_editor::StyleEditorTab;
use super::tool::{
    ACTIVE_CONTEXT_MENU, ArrowheadEnd, GeneralDimensionStage, GeneralDimensionTool,
    PLACED_CONTEXT_MENU, find_dimension,
};
use crate::declarative::view_models::drawing::GuiDrawingDimensionDefinition as DrawingDimensionDefinition;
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
    let set_id = dim.baseline_set_id.clone();
    if set_id.is_some() {
        if ui.menu_item("Repeat Baseline Set") {
            tool.start_baseline_set(state);
        }
    } else if ui.menu_item("Repeat General Dimension") {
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
    if set_id.is_none() && ui.menu_item("Move Dimension") {
        tool.stage = GeneralDimensionStage::MoveSelectTarget {
            dimension_name: dim_name.clone(),
            source_view: dim.view_name.clone(),
        };
        tool.mark_redraw();
    }
    if let Some(ref sid) = set_id {
        draw_baseline_set_items(tool, ui, state, doc_id, &dim, sid, actions);
    }
    draw_options_submenu(ui, state, doc_id, &dim, actions);
    draw_precision_submenu(ui, state, doc_id, &dim, actions);
    ui.separator();
    if ui.menu_item("Edit") {
        tool.edit_dialog.open_for(doc_id, dim.clone(), false, None);
    }
    if ui.menu_item("Text") {
        if set_id.is_some() {
            tool.format_text.open_for(doc_id, dim.clone());
        } else {
            tool.edit_dialog
                .open_for(doc_id, dim.clone(), false, Some(EditDimensionTab::Text));
        }
    }
    if set_id.is_some() && ui.menu_item("Arrange") {
        let members = find_set_members(state, doc_id, set_id.as_deref());
        let arranged = arrange_baseline_set(&members);
        if !arranged.is_empty() {
            actions.push(GuiShellAction::DrawingDimension(
                GuiDrawingDimensionAction::UpdateBatch {
                    drawing: doc_id,
                    label: "Arrange Baseline Set".into(),
                    dimensions: arranged,
                },
            ));
        }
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

fn draw_baseline_set_items(
    tool: &mut GeneralDimensionTool,
    ui: &Ui,
    state: &GuiCommandState,
    doc_id: u64,
    dim: &DrawingDimensionDefinition,
    set_id: &str,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.separator();
    if ui.menu_item("Make Origin") {
        let members = find_set_members(state, doc_id, Some(set_id));
        let scale = view_scale_for(state, doc_id, &dim.view_name);
        let updated = make_origin_in_set(&members, &dim.name, scale);
        if !updated.is_empty() {
            actions.push(GuiShellAction::DrawingDimension(
                GuiDrawingDimensionAction::UpdateBatch {
                    drawing: doc_id,
                    label: "Make Origin".into(),
                    dimensions: updated,
                },
            ));
        }
    }
    if ui.menu_item("Add Member") {
        tool.baseline
            .start_add_member(state, set_id.to_owned(), dim.view_name.clone());
    }
    if ui.menu_item("Detach Member") {
        let mut detached = dim.clone();
        detached.baseline_set_id = None;
        actions.push(GuiShellAction::DrawingDimension(
            GuiDrawingDimensionAction::Update {
                drawing: doc_id,
                dimension: Box::new(detached),
            },
        ));
    }
    if ui.menu_item("Delete Member") {
        actions.push(GuiShellAction::DrawingDimension(
            GuiDrawingDimensionAction::Delete {
                drawing: doc_id,
                name: dim.name.clone(),
            },
        ));
        tool.selected_dimension = None;
    }
    ui.separator();
}

fn draw_options_submenu(
    ui: &Ui,
    state: &GuiCommandState,
    doc_id: u64,
    dim: &DrawingDimensionDefinition,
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
        apply_dim_or_set_mutation(state, doc_id, dim, "Arrowheads Inside", actions, |d| {
            d.first_arrowhead_inside = !both;
            d.second_arrowhead_inside = !both;
        });
    }
    if ui
        .menu_item_config("1st Arrowhead Inside")
        .selected(dim.first_arrowhead_inside)
        .build()
    {
        let next = !dim.first_arrowhead_inside;
        apply_dim_or_set_mutation(state, doc_id, dim, "1st Arrowhead Inside", actions, |d| {
            d.first_arrowhead_inside = next;
        });
    }
    if ui
        .menu_item_config("2nd Arrowhead Inside")
        .selected(dim.second_arrowhead_inside)
        .build()
    {
        let next = !dim.second_arrowhead_inside;
        apply_dim_or_set_mutation(state, doc_id, dim, "2nd Arrowhead Inside", actions, |d| {
            d.second_arrowhead_inside = next;
        });
    }
    if ui.menu_item_config("Leader").selected(dim.leader).build() {
        let next = !dim.leader;
        apply_dim_or_set_mutation(state, doc_id, dim, "Leader", actions, |d| {
            d.leader = next;
        });
    }
}

fn draw_precision_submenu(
    ui: &Ui,
    state: &GuiCommandState,
    doc_id: u64,
    dim: &DrawingDimensionDefinition,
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
            apply_dim_or_set_mutation(state, doc_id, dim, "Set Precision", actions, |d| {
                d.precision = Some(idx as u8);
            });
        }
    }
}

fn apply_dim_or_set_mutation(
    state: &GuiCommandState,
    doc_id: u64,
    dim: &DrawingDimensionDefinition,
    label: &str,
    actions: &mut Vec<GuiShellAction>,
    mut mutate: impl FnMut(&mut DrawingDimensionDefinition),
) {
    if let Some(ref set_id) = dim.baseline_set_id {
        let mut members = find_set_members(state, doc_id, Some(set_id.as_str()));
        for m in &mut members {
            mutate(m);
        }
        if !members.is_empty() {
            actions.push(GuiShellAction::DrawingDimension(
                GuiDrawingDimensionAction::UpdateBatch {
                    drawing: doc_id,
                    label: label.to_owned(),
                    dimensions: members,
                },
            ));
        }
    } else {
        let mut updated = dim.clone();
        mutate(&mut updated);
        actions.push(GuiShellAction::DrawingDimension(
            GuiDrawingDimensionAction::Update {
                drawing: doc_id,
                dimension: Box::new(updated),
            },
        ));
    }
}

fn find_set_members(
    state: &GuiCommandState,
    doc_id: u64,
    set_id: Option<&str>,
) -> Vec<DrawingDimensionDefinition> {
    let Some(sid) = set_id else {
        return Vec::new();
    };
    let Some(drawing) = state.drawing_documents.get(&doc_id) else {
        return Vec::new();
    };
    drawing
        .dimensions_on_sheet(drawing.active_sheet())
        .into_iter()
        .filter(|d| d.baseline_set_id.as_deref() == Some(sid))
        .cloned()
        .collect()
}

fn view_scale_for(state: &GuiCommandState, doc_id: u64, view_name: &str) -> f64 {
    state
        .drawing_documents
        .get(&doc_id)
        .and_then(|d| {
            d.sheets()[d.active_sheet()]
                .views
                .iter()
                .find(|v| v.name == view_name)
                .map(|v| v.scale)
        })
        .unwrap_or(1.0)
}
