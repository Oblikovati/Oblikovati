// SPDX-License-Identifier: GPL-2.0-only
//! Active and placed context menus for drawing Ordinate Dimension (delegating set menus to `ordinate_set_ops`).
use super::ordinate_geometry::arrange_ordinate_dimensions;
use super::ordinate_set_ops::draw_set_placed_menu;
use super::ordinate_tool::{
    ORDINATE_ACTIVE_MENU, ORDINATE_PLACED_MENU, OrdinateDimensionStage, OrdinateDimensionTool,
    PRECISION_MENU_LABELS,
};
use super::style_editor::{DimensionStyleEditorDialog, StyleEditorTab};
use crate::{GuiCommandState, GuiDrawingDimensionAction, GuiShellAction};
use imgui::Ui;
use oblikovati_model::drawing::DrawingOrdinateDimension;

pub(super) fn draw_context_menus(
    tool: &mut OrdinateDimensionTool,
    ui: &Ui,
    state: &GuiCommandState,
    style_editor: &mut DimensionStyleEditorDialog,
    actions: &mut Vec<GuiShellAction>,
) {
    if tool.is_active() && !ui.io().want_capture_keyboard && ui.is_key_pressed(imgui::Key::Escape) {
        tool.cancel();
        return;
    }
    if tool.take_pending_active_menu() {
        ui.open_popup(ORDINATE_ACTIVE_MENU);
    }
    if let Some(_popup) = ui.begin_popup(ORDINATE_ACTIVE_MENU) {
        if tool.set_mode {
            draw_set_active_menu(tool, ui, state, actions);
        } else {
            draw_individual_active_menu(tool, ui);
        }
    }
    draw_placed_menu(tool, ui, state, style_editor, actions);
}

fn draw_set_active_menu(
    tool: &mut OrdinateDimensionTool,
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    match tool.stage {
        OrdinateDimensionStage::SelectGeometry { .. } => {
            if ui
                .menu_item_config("Continue")
                .enabled(!tool.selected_edges.is_empty())
                .build()
            {
                tool.continue_to_location();
            }
            if ui.menu_item("Cancel") {
                tool.cancel();
            }
            ui.separator();
            if ui
                .menu_item_config("Reverse Direction")
                .selected(tool.creation_options.reverse_direction)
                .build()
            {
                tool.creation_options.reverse_direction = !tool.creation_options.reverse_direction;
                tool.mark_redraw();
            }
            draw_creation_options_submenu(tool, ui, state, actions);
        }
        OrdinateDimensionStage::AddGeometry { .. } => {
            if ui.menu_item("OK") || ui.menu_item("Cancel") {
                tool.cancel();
            }
        }
        OrdinateDimensionStage::SelectView
        | OrdinateDimensionStage::SelectOrigin { .. }
        | OrdinateDimensionStage::PickLocation { .. } => {
            if ui.menu_item("Cancel") {
                tool.cancel();
            }
        }
        OrdinateDimensionStage::Idle => {}
    }
    ui.separator();
    for item in ["Zoom", "Pan", "Previous View", "How To"] {
        let _ = ui.menu_item(item);
    }
}

fn draw_creation_options_submenu(
    tool: &mut OrdinateDimensionTool,
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_menu) = ui.begin_menu("Options") else {
        return;
    };
    if ui
        .menu_item_config("Allow Broken Leaders")
        .selected(tool.creation_options.allow_broken_leaders)
        .build()
    {
        tool.creation_options.allow_broken_leaders = !tool.creation_options.allow_broken_leaders;
    }
    if ui
        .menu_item_config("Positive Both Directions")
        .selected(tool.creation_options.positive_both_directions)
        .build()
    {
        tool.creation_options.positive_both_directions =
            !tool.creation_options.positive_both_directions;
    }
    if ui
        .menu_item_config("Show Direction")
        .selected(tool.creation_options.show_direction)
        .build()
    {
        tool.creation_options.show_direction = !tool.creation_options.show_direction;
    }
    if ui
        .menu_item_config("Use Origin Indicator")
        .selected(tool.creation_options.use_origin_indicator)
        .build()
    {
        tool.creation_options.use_origin_indicator = !tool.creation_options.use_origin_indicator;
    }
    let origin_hidden = current_origin_hidden(tool, state);
    if ui
        .menu_item_config("Hide Origin Indicator")
        .selected(origin_hidden)
        .build()
        && let (Some(doc_id), Some(origin_name)) = (state.document, tool.active_origin_name.clone())
    {
        actions.push(GuiShellAction::DrawingDimension(
            GuiDrawingDimensionAction::SetOrdinateOriginVisibility {
                drawing: doc_id,
                origin_name,
                visible: origin_hidden,
            },
        ));
        tool.mark_redraw();
    }
}

fn current_origin_hidden(tool: &OrdinateDimensionTool, state: &GuiCommandState) -> bool {
    let (Some(doc_id), Some(origin_name)) = (state.document, tool.active_origin_name.as_deref())
    else {
        return false;
    };
    let Some(drawing) = state.drawing_documents.get(&doc_id) else {
        return false;
    };
    drawing
        .ordinate_origins_on_sheet(drawing.active_sheet())
        .into_iter()
        .find(|o| o.name == origin_name)
        .is_some_and(|o| !o.indicator_visible)
}

fn draw_individual_active_menu(tool: &mut OrdinateDimensionTool, ui: &Ui) {
    match tool.stage {
        OrdinateDimensionStage::SelectGeometry { .. } => {
            if ui
                .menu_item_config("Continue")
                .enabled(!tool.selected_edges.is_empty())
                .build()
            {
                tool.continue_to_location();
            }
            if ui.menu_item("Cancel") {
                tool.cancel();
            }
        }
        OrdinateDimensionStage::AddGeometry { .. } => {
            if ui.menu_item("OK") || ui.menu_item("Cancel") {
                tool.cancel();
            }
        }
        _ => {
            if ui.menu_item("Cancel") {
                tool.cancel();
            }
        }
    }
    ui.separator();
    for item in ["Zoom", "Pan", "Previous View", "How To"] {
        let _ = ui.menu_item(item);
    }
}

fn draw_placed_menu(
    tool: &mut OrdinateDimensionTool,
    ui: &Ui,
    state: &GuiCommandState,
    style_editor: &mut DimensionStyleEditorDialog,
    actions: &mut Vec<GuiShellAction>,
) {
    if tool.take_pending_placed_menu().is_some() {
        ui.open_popup(ORDINATE_PLACED_MENU);
    }
    let Some(_popup) = ui.begin_popup(ORDINATE_PLACED_MENU) else {
        return;
    };
    let Some(ord_name) = tool.selected_ordinate.clone() else {
        return;
    };
    let Some(doc_id) = state.document else {
        return;
    };
    let Some(drawing) = state.drawing_documents.get(&doc_id) else {
        return;
    };
    let active = drawing.active_sheet();
    let Some(ord) = drawing
        .ordinate_dimensions_on_sheet(active)
        .into_iter()
        .find(|d| d.name == ord_name)
        .cloned()
    else {
        return;
    };
    if let Some(set_id) = ord.ordinate_set_id.clone() {
        draw_set_placed_menu(
            tool,
            ui,
            state,
            doc_id,
            drawing,
            &ord,
            &set_id,
            style_editor,
            actions,
        );
        return;
    }

    let origin_hidden = drawing
        .ordinate_origins_on_sheet(active)
        .into_iter()
        .find(|o| o.name == ord.origin_name)
        .is_some_and(|o| !o.indicator_visible);

    if ui.menu_item("Repeat Ordinate") {
        tool.start(state);
    }
    let _ = ui.menu_item("Select Other");
    if ui.menu_item("Delete") {
        actions.push(GuiShellAction::DrawingDimension(
            GuiDrawingDimensionAction::DeleteOrdinate {
                drawing: doc_id,
                name: ord_name.clone(),
            },
        ));
        tool.selected_ordinate = None;
    }
    ui.separator();
    if ui
        .menu_item_config("Hide Origin Indicator")
        .selected(origin_hidden)
        .build()
    {
        actions.push(GuiShellAction::DrawingDimension(
            GuiDrawingDimensionAction::SetOrdinateOriginVisibility {
                drawing: doc_id,
                origin_name: ord.origin_name.clone(),
                visible: origin_hidden,
            },
        ));
        tool.mark_redraw();
    }
    if let Some(_prec) = ui.begin_menu("Precision") {
        let style = drawing.resolve_dimension_style(ord.style_name.as_deref());
        let cur = ord.effective_precision(&style);
        for (idx, label) in PRECISION_MENU_LABELS.iter().enumerate() {
            if ui.menu_item_config(label).selected(cur == idx).build() {
                let mut updated = ord.clone();
                updated.precision = Some(idx as u8);
                actions.push(GuiShellAction::DrawingDimension(
                    GuiDrawingDimensionAction::UpdateOrdinate {
                        drawing: doc_id,
                        dimension: Box::new(updated),
                    },
                ));
            }
        }
    }
    let _ = ui.menu_item("Edit");
    let _ = ui.menu_item("Text");
    if ui.menu_item("Arrange Dimensions") {
        let group: Vec<DrawingOrdinateDimension> = drawing
            .ordinate_dimensions_on_sheet(active)
            .into_iter()
            .filter(|d| d.origin_name == ord.origin_name)
            .cloned()
            .collect();
        let arranged = arrange_ordinate_dimensions(&group);
        if !arranged.is_empty() {
            actions.push(GuiShellAction::DrawingDimension(
                GuiDrawingDimensionAction::UpdateOrdinateBatch {
                    drawing: doc_id,
                    label: "Arrange Ordinate Dimensions".into(),
                    dimensions: arranged,
                },
            ));
        }
    }
    if ui.menu_item("Edit Dimension Style") {
        let style = drawing.resolve_dimension_style(ord.style_name.as_deref());
        style_editor.open_for(doc_id, style, StyleEditorTab::Units);
    }
}
