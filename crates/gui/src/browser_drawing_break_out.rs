// SPDX-License-Identifier: GPL-2.0-only
//! Browser rows and context menus for drawing Break Out operations.
use crate::application::workspace_layout::browser_view::BrowserView;
use crate::{GuiDrawingBreakOutAction, GuiDrawingBreakOutDeleteRequest, GuiShellAction};
use oblikovati_model::drawing::DrawingBreakOutSpec;

/// Draw Break Out entries nested under a drawing view in the Model browser.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_view_break_outs(
    ui: &imgui::Ui,
    drawing_id: Option<u64>,
    view_name: &str,
    break_outs: &[DrawingBreakOutSpec],
    expansion: Option<bool>,
    id_prefix: &str,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    for (idx, spec) in break_outs.iter().enumerate() {
        draw_break_out_entry(
            ui,
            drawing_id,
            view_name,
            spec,
            expansion,
            &format!("{id_prefix}-bo-{idx}"),
            view,
            actions,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_break_out_entry(
    ui: &imgui::Ui,
    drawing_id: Option<u64>,
    view_name: &str,
    spec: &DrawingBreakOutSpec,
    expansion: Option<bool>,
    id_suffix: &str,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let popup_id = format!("##break-out-ctx-{id_suffix}");
    let node = ui
        .tree_node_config(format!("    {}###{id_suffix}", spec.name))
        .open_on_arrow(false)
        .default_open(false);
    let token = match expansion {
        Some(open) => node.opened(open, imgui::Condition::Always).push(),
        None => node.push(),
    };
    super::browser_art::prefix(
        ui,
        view,
        crate::icons::IconGlyph::DrawingBreakOut,
        super::browser_art::tree_label_anchor(ui),
    );
    if ui.is_item_hovered() && ui.is_mouse_released(imgui::MouseButton::Right) {
        ui.open_popup(&popup_id);
    }
    draw_break_out_context_menu(
        ui, &popup_id, drawing_id, view_name, &spec.name, view, actions,
    );
    if token.is_some() {
        super::browser_drawing_crop::draw_sketch_row(
            ui,
            view_name,
            &spec.source_sketch,
            &format!("{id_suffix}-src"),
            view,
        );
    }
}

fn draw_break_out_context_menu(
    ui: &imgui::Ui,
    popup_id: &str,
    drawing_id: Option<u64>,
    view_name: &str,
    break_out_name: &str,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_popup) = ui.begin_popup(popup_id) else {
        return;
    };
    if ui.menu_item("Repeat Break Out") {
        view.repeat_drawing_break_out = true;
    }
    if ui.menu_item("Delete")
        && let Some(drawing) = drawing_id
    {
        actions.push(GuiShellAction::DrawingBreakOut(
            GuiDrawingBreakOutAction::Delete(GuiDrawingBreakOutDeleteRequest {
                drawing,
                view_name: view_name.to_owned(),
                break_out_name: break_out_name.to_owned(),
            }),
        ));
    }
    if ui.menu_item("Edit Break Out") {
        view.edit_drawing_break_out = Some((view_name.to_owned(), break_out_name.to_owned()));
    }
    ui.separator();
    if ui.menu_item("Expand All Children") {
        view.set_expansion(true);
    }
    if ui.menu_item("Collapse All Children") {
        view.set_expansion(false);
    }
    ui.menu_item("How To");
}
