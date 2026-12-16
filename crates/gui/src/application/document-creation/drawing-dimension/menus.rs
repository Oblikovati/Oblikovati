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
    let ok = crate::accessibility::menu_item(ui, "OK");
    let cancel = crate::accessibility::menu_item(ui, "Cancel");
    if ok || cancel {
        tool.cancel();
    }
    if tool.selected_edges.len() >= 2 {
        ui.separator();
        if crate::accessibility::menu_item_selected(ui, "Arrowheads Inside", tool.arrowheads_inside)
        {
            tool.arrowheads_inside = !tool.arrowheads_inside;
        }
        let _ = crate::accessibility::menu_item(ui, "Intersection");
        if let Some(_sub) = ui.begin_menu("Dimension Type") {
            let parallel_checked =
                matches!(tool.forced_type, None | Some(DimensionTypeChoice::Parallel));
            if crate::accessibility::menu_item_selected(ui, "Parallel", parallel_checked) {
                tool.forced_type = Some(DimensionTypeChoice::Parallel);
            }
            for (label, choice) in [
                ("Horizontal", DimensionTypeChoice::Horizontal),
                ("Vertical", DimensionTypeChoice::Vertical),
                ("Aligned", DimensionTypeChoice::Aligned),
            ] {
                if crate::accessibility::menu_item_selected(
                    ui,
                    label,
                    tool.forced_type == Some(choice),
                ) {
                    tool.forced_type = Some(choice);
                    tool.mark_redraw();
                }
            }
            if crate::accessibility::menu_item(ui, "Rotated") {
                tool.selected_edges.clear();
                tool.forced_type = None;
                tool.stage = GeneralDimensionStage::RotatedSelectReference;
                tool.mark_redraw();
            }
            if crate::accessibility::menu_item(ui, "Linear Sum") {
                tool.selected_edges.clear();
                tool.forced_type = None;
                tool.stage = GeneralDimensionStage::LinearSumSelectSpacing;
                tool.mark_redraw();
            }
        }
        crate::accessibility::record_list_item(ui, "Dimension Type", true);
    }
    ui.separator();
    for item in ["Snap Settings", "Zoom", "Pan", "Previous View", "How To"] {
        let _ = crate::accessibility::menu_item(ui, item);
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
        if crate::accessibility::menu_item(ui, "Repeat Baseline Set") {
            tool.start_baseline_set(state);
        }
    } else if crate::accessibility::menu_item(ui, "Repeat General Dimension") {
        tool.start(state);
    }
    let _ = crate::accessibility::menu_item(ui, "Select Other");
    if crate::accessibility::menu_item(ui, "Delete") {
        actions.push(GuiShellAction::DrawingDimension(
            GuiDrawingDimensionAction::Delete {
                drawing: doc_id,
                name: dim_name.clone(),
            },
        ));
        tool.selected_dimension = None;
    }
    if set_id.is_none() && crate::accessibility::menu_item(ui, "Move Dimension") {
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
    if crate::accessibility::menu_item(ui, "Edit") {
        tool.edit_dialog.open_for(doc_id, dim.clone(), false, None);
    }
    if crate::accessibility::menu_item(ui, "Text") {
        if set_id.is_some() {
            tool.format_text.open_for(doc_id, dim.clone());
        } else {
            tool.edit_dialog
                .open_for(doc_id, dim.clone(), false, Some(EditDimensionTab::Text));
        }
    }
    if set_id.is_some() && crate::accessibility::menu_item(ui, "Arrange") {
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
    if crate::accessibility::menu_item(ui, "Edit 1st Arrowhead") {
        tool.arrowhead_palette
            .open_for(doc_id, ArrowheadEnd::First, dim.clone());
    }
    if crate::accessibility::menu_item(ui, "Edit 2nd Arrowhead") {
        tool.arrowhead_palette
            .open_for(doc_id, ArrowheadEnd::Second, dim.clone());
    }
    if crate::accessibility::menu_item(ui, "Edit Dimension Style")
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
    if crate::accessibility::menu_item(ui, "Make Origin") {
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
    if crate::accessibility::menu_item(ui, "Add Member") {
        tool.baseline
            .start_add_member(state, set_id.to_owned(), dim.view_name.clone());
    }
    if crate::accessibility::menu_item(ui, "Detach Member") {
        let mut detached = dim.clone();
        detached.baseline_set_id = None;
        actions.push(GuiShellAction::DrawingDimension(
            GuiDrawingDimensionAction::Update {
                drawing: doc_id,
                dimension: Box::new(detached),
            },
        ));
    }
    if crate::accessibility::menu_item(ui, "Delete Member") {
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
    if let Some(_opt) = ui.begin_menu("Options") {
        let both = dim.first_arrowhead_inside && dim.second_arrowhead_inside;
        if crate::accessibility::menu_item_selected(ui, "Arrowheads Inside", both) {
            apply_dim_or_set_mutation(state, doc_id, dim, "Arrowheads Inside", actions, |d| {
                d.first_arrowhead_inside = !both;
                d.second_arrowhead_inside = !both;
            });
        }
        if crate::accessibility::menu_item_selected(
            ui,
            "1st Arrowhead Inside",
            dim.first_arrowhead_inside,
        ) {
            let next = !dim.first_arrowhead_inside;
            apply_dim_or_set_mutation(state, doc_id, dim, "1st Arrowhead Inside", actions, |d| {
                d.first_arrowhead_inside = next;
            });
        }
        if crate::accessibility::menu_item_selected(
            ui,
            "2nd Arrowhead Inside",
            dim.second_arrowhead_inside,
        ) {
            let next = !dim.second_arrowhead_inside;
            apply_dim_or_set_mutation(state, doc_id, dim, "2nd Arrowhead Inside", actions, |d| {
                d.second_arrowhead_inside = next;
            });
        }
        if crate::accessibility::menu_item_selected(ui, "Leader", dim.leader) {
            let next = !dim.leader;
            apply_dim_or_set_mutation(state, doc_id, dim, "Leader", actions, |d| {
                d.leader = next;
            });
        }
    }
    crate::accessibility::record_list_item(ui, "Options", true);
}

fn draw_precision_submenu(
    ui: &Ui,
    state: &GuiCommandState,
    doc_id: u64,
    dim: &DrawingDimensionDefinition,
    actions: &mut Vec<GuiShellAction>,
) {
    if let Some(_prec) = ui.begin_menu("Precision") {
        let cur = state
            .drawing_documents
            .get(&doc_id)
            .map(|d| d.resolve_dimension_style(dim.style_name.as_deref()))
            .map_or(2, |s| dim.effective_precision(&s));
        for (idx, label) in PRECISION_MENU_LABELS.iter().enumerate() {
            if crate::accessibility::menu_item_selected(ui, label, cur == idx) {
                apply_dim_or_set_mutation(state, doc_id, dim, "Set Precision", actions, |d| {
                    d.precision = Some(idx as u8);
                });
            }
        }
    }
    crate::accessibility::record_list_item(ui, "Precision", true);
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
