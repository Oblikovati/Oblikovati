// SPDX-License-Identifier: GPL-2.0-only
//! Browser rows and context menus for drawing Slice operations.
use crate::application::workspace_layout::browser_view::BrowserView;
use crate::{GuiDrawingSliceAction, GuiDrawingSliceDeleteRequest, GuiShellAction};
use oblikovati_model::drawing::DrawingSliceSpec;

/// Draw Slice entries nested under a drawing view in the Model browser.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_view_slices(
    ui: &imgui::Ui,
    drawing_id: Option<u64>,
    view_name: &str,
    slices: &[DrawingSliceSpec],
    expansion: Option<bool>,
    id_prefix: &str,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    for (idx, spec) in slices.iter().enumerate() {
        draw_slice_entry(
            ui,
            drawing_id,
            view_name,
            spec,
            expansion,
            &format!("{id_prefix}-sl-{idx}"),
            view,
            actions,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_slice_entry(
    ui: &imgui::Ui,
    drawing_id: Option<u64>,
    view_name: &str,
    spec: &DrawingSliceSpec,
    expansion: Option<bool>,
    id_suffix: &str,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let popup_id = format!("##slice-ctx-{id_suffix}");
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
        crate::icons::IconGlyph::SliceGraphics,
        super::browser_art::tree_label_anchor(ui),
    );
    if ui.is_item_hovered() && ui.is_mouse_released(imgui::MouseButton::Right) {
        ui.open_popup(&popup_id);
    }
    draw_slice_context_menu(
        ui, &popup_id, drawing_id, view_name, &spec.name, view, actions,
    );
    if token.is_some() {
        super::browser_drawing_crop::draw_sketch_row(
            ui,
            &spec.source_view,
            &spec.source_sketch,
            &format!("{id_suffix}-src"),
            view,
        );
    }
}

fn draw_slice_context_menu(
    ui: &imgui::Ui,
    popup_id: &str,
    drawing_id: Option<u64>,
    view_name: &str,
    slice_name: &str,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_popup) = ui.begin_popup(popup_id) else {
        return;
    };
    if ui.menu_item("Repeat Slice") {
        view.repeat_drawing_slice = true;
    }
    if ui.menu_item("Delete")
        && let Some(drawing) = drawing_id
    {
        actions.push(GuiShellAction::DrawingSlice(GuiDrawingSliceAction::Delete(
            GuiDrawingSliceDeleteRequest {
                drawing,
                view_name: view_name.to_owned(),
                slice_name: slice_name.to_owned(),
            },
        )));
    }
    if ui.menu_item("Edit Slice") {
        view.edit_drawing_slice = Some((view_name.to_owned(), slice_name.to_owned()));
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
