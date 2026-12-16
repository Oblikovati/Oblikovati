// SPDX-License-Identifier: GPL-2.0-only
//! Browser rows and context menus for drawing Overlay views nested beneath their parent view.
use crate::application::workspace_layout::browser_view::BrowserView;
use crate::declarative::view_models::drawing::GuiDrawingOverlaySpec as DrawingOverlaySpec;
use crate::{GuiDrawingOverlayAction, GuiDrawingOverlayDeleteRequest, GuiShellAction};

/// Draw Overlay view entries nested under a parent drawing view in the Model browser.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_view_overlays(
    ui: &imgui::Ui,
    drawing_id: Option<u64>,
    parent_view: &str,
    overlays: &[DrawingOverlaySpec],
    id_prefix: &str,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    for (idx, spec) in overlays.iter().enumerate() {
        draw_overlay_entry(
            ui,
            drawing_id,
            parent_view,
            spec,
            &format!("{id_prefix}-ov-{idx}"),
            view,
            actions,
        );
    }
}

fn draw_overlay_entry(
    ui: &imgui::Ui,
    drawing_id: Option<u64>,
    parent_view: &str,
    spec: &DrawingOverlaySpec,
    id_suffix: &str,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let popup_id = format!("##overlay-ctx-{id_suffix}");
    let selected = view.selected_drawing_view.as_deref() == Some(spec.name.as_str());
    if ui
        .selectable_config(format!("     {}###{id_suffix}", spec.name))
        .selected(selected)
        .build()
    {
        view.selected_row = None;
        view.selected_drawing_sketch = None;
        view.selected_drawing_view = Some(spec.name.clone());
    }
    crate::accessibility::record_tree_item(ui, &spec.name, true);
    if ui.is_item_hovered() && ui.is_mouse_double_clicked(imgui::MouseButton::Left) {
        view.edit_drawing_overlay = Some((parent_view.to_owned(), spec.name.clone()));
    }
    let min = ui.item_rect_min();
    super::browser_art::prefix(
        ui,
        view,
        crate::icons::IconGlyph::DrawingOverlay,
        [min[0] + 2., min[1]],
    );
    if ui.is_item_hovered() && ui.is_mouse_released(imgui::MouseButton::Right) {
        ui.open_popup(&popup_id);
    }
    draw_overlay_context_menu(
        ui,
        &popup_id,
        drawing_id,
        parent_view,
        &spec.name,
        view,
        actions,
    );
}

fn draw_overlay_context_menu(
    ui: &imgui::Ui,
    popup_id: &str,
    drawing_id: Option<u64>,
    parent_view: &str,
    overlay_name: &str,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_popup) = ui.begin_popup(popup_id) else {
        return;
    };
    if crate::accessibility::menu_item(ui, "Edit Overlay") {
        view.edit_drawing_overlay = Some((parent_view.to_owned(), overlay_name.to_owned()));
    }
    if crate::accessibility::menu_item(ui, "Repeat Overlay") {
        view.repeat_drawing_overlay = true;
    }
    if crate::accessibility::menu_item(ui, "Delete")
        && let Some(drawing) = drawing_id
    {
        actions.push(GuiShellAction::DrawingOverlay(
            GuiDrawingOverlayAction::Delete(GuiDrawingOverlayDeleteRequest {
                drawing,
                parent_view: parent_view.to_owned(),
                overlay_name: overlay_name.to_owned(),
            }),
        ));
    }
}
