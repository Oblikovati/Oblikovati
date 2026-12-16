// SPDX-License-Identifier: GPL-2.0-only
//! Browser rows and context menus for drawing view crops and view-owned sketches.
use crate::application::workspace_layout::browser_view::BrowserView;
use crate::declarative::view_models::drawing::{
    GuiDrawingBaseViewDefinition as DrawingBaseViewDefinition,
    GuiDrawingDocument as DrawingDocument,
};
use crate::{
    GuiDrawingCropAction, GuiDrawingCropCutLinesRequest, GuiDrawingCropDeleteRequest,
    GuiShellAction,
};

/// Look up a drawing view on the given browser branch (`branch >= 1`).
pub(crate) fn find_branch_view<'a>(
    drawing: Option<&'a DrawingDocument>,
    branch: usize,
    view_name: &str,
) -> Option<&'a DrawingBaseViewDefinition> {
    if branch == 0 {
        return None;
    }
    let sheet = drawing?.sheets().get(branch - 1)?;
    let raw = view_name.split(" (").next().unwrap_or(view_name);
    sheet.views.iter().find(|v| v.name == raw)
}

/// Whether `view_name` has a crop, break-outs, or any view-owned sketches to nest under its row.
pub(crate) fn view_has_crop_or_sketches(
    drawing: Option<&DrawingDocument>,
    branch: usize,
    view_name: &str,
) -> bool {
    find_branch_view(drawing, branch, view_name).is_some_and(|v| {
        v.crop.is_some()
            || !v.break_outs.is_empty()
            || !v.slices.is_empty()
            || !v.overlays.is_empty()
            || !v.sketches.is_empty()
    })
}

/// Draw unconsumed view-owned sketches, Break Out entries, and any Crop entry
/// beneath a drawing view row.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_view_crop_and_sketches(
    ui: &imgui::Ui,
    drawing: Option<&DrawingDocument>,
    drawing_id: Option<u64>,
    expansion: Option<bool>,
    branch: usize,
    view_name: &str,
    id_prefix: &str,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(def) = find_branch_view(drawing, branch, view_name) else {
        return;
    };
    let crop_sketch = def.crop.as_ref().and_then(|c| c.source_sketch.as_deref());
    for (s_idx, sketch) in def.sketches.iter().enumerate() {
        let consumed = crop_sketch == Some(sketch.name.as_str())
            || def
                .break_outs
                .iter()
                .any(|b| b.source_sketch == sketch.name);
        if consumed {
            continue;
        }
        draw_sketch_row(
            ui,
            &def.name,
            &sketch.name,
            &format!("{id_prefix}-sk-{s_idx}"),
            view,
        );
    }
    super::browser_drawing_break_out::draw_view_break_outs(
        ui,
        drawing_id,
        &def.name,
        &def.break_outs,
        expansion,
        id_prefix,
        view,
        actions,
    );
    super::browser_drawing_slice::draw_view_slices(
        ui,
        drawing_id,
        &def.name,
        &def.slices,
        expansion,
        id_prefix,
        view,
        actions,
    );
    super::browser_drawing_overlay::draw_view_overlays(
        ui,
        drawing_id,
        &def.name,
        &def.overlays,
        id_prefix,
        view,
        actions,
    );
    if let Some(crop) = &def.crop {
        draw_crop_entry(
            ui,
            drawing_id,
            &def.name,
            &crop.name,
            crop.display_cut_lines,
            crop.source_sketch.as_deref(),
            expansion,
            &format!("{id_prefix}-crop"),
            view,
            actions,
        );
    }
}

pub(super) fn draw_sketch_row(
    ui: &imgui::Ui,
    view_name: &str,
    sketch_name: &str,
    id_suffix: &str,
    view: &mut BrowserView,
) {
    let selected = view
        .selected_drawing_sketch
        .as_ref()
        .is_some_and(|(v, s)| v == view_name && s == sketch_name);
    if ui
        .selectable_config(format!("     {sketch_name}###{id_suffix}"))
        .selected(selected)
        .build()
    {
        view.selected_row = None;
        view.selected_drawing_view = None;
        view.selected_drawing_sketch = Some((view_name.to_owned(), sketch_name.to_owned()));
    }
    crate::accessibility::record_tree_item(ui, sketch_name, true);
    let min = ui.item_rect_min();
    super::browser_art::prefix(
        ui,
        view,
        crate::icons::IconGlyph::CreateSketch,
        [min[0] + 2., min[1]],
    );
    let popup_id = format!("##draw-sketch-ctx-{id_suffix}");
    if ui.is_item_hovered() && ui.is_mouse_released(imgui::MouseButton::Right) {
        view.selected_drawing_sketch = Some((view_name.to_owned(), sketch_name.to_owned()));
        ui.open_popup(&popup_id);
    }
    if let Some(_popup) = ui.begin_popup(&popup_id)
        && crate::accessibility::menu_item(ui, "Edit")
    {
        view.edit_drawing_sketch = Some((view_name.to_owned(), sketch_name.to_owned()));
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_crop_entry(
    ui: &imgui::Ui,
    drawing_id: Option<u64>,
    view_name: &str,
    crop_name: &str,
    display_cut_lines: bool,
    source_sketch: Option<&str>,
    expansion: Option<bool>,
    id_suffix: &str,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let selected = view.highlighted_drawing_crop.as_deref() == Some(view_name);
    let popup_id = format!("##crop-ctx-{id_suffix}");
    if let Some(sketch_name) = source_sketch {
        let node = ui
            .tree_node_config(format!("    {crop_name}###{id_suffix}"))
            .open_on_arrow(false)
            .default_open(false)
            .selected(selected);
        let token = match expansion {
            Some(open) => node.opened(open, imgui::Condition::Always).push(),
            None => node.push(),
        };
        super::browser_art::prefix(
            ui,
            view,
            crate::icons::IconGlyph::DrawingCrop,
            super::browser_art::tree_label_anchor(ui),
        );
        if ui.is_item_clicked() && !ui.is_item_toggled_open() {
            view.highlighted_drawing_crop = Some(view_name.to_owned());
        }
        if ui.is_item_hovered() && ui.is_mouse_released(imgui::MouseButton::Right) {
            view.highlighted_drawing_crop = Some(view_name.to_owned());
            ui.open_popup(&popup_id);
        }
        draw_crop_context_menu(
            ui,
            &popup_id,
            drawing_id,
            view_name,
            display_cut_lines,
            view,
            actions,
        );
        if token.is_some() {
            draw_sketch_row(
                ui,
                view_name,
                sketch_name,
                &format!("{id_suffix}-src"),
                view,
            );
        }
    } else {
        if ui
            .selectable_config(format!("     {crop_name}###{id_suffix}"))
            .selected(selected)
            .build()
        {
            view.highlighted_drawing_crop = Some(view_name.to_owned());
        }
        let min = ui.item_rect_min();
        super::browser_art::prefix(
            ui,
            view,
            crate::icons::IconGlyph::DrawingCrop,
            [min[0] + 2., min[1]],
        );
        if ui.is_item_hovered() && ui.is_mouse_released(imgui::MouseButton::Right) {
            view.highlighted_drawing_crop = Some(view_name.to_owned());
            ui.open_popup(&popup_id);
        }
        draw_crop_context_menu(
            ui,
            &popup_id,
            drawing_id,
            view_name,
            display_cut_lines,
            view,
            actions,
        );
    }
}

fn draw_crop_context_menu(
    ui: &imgui::Ui,
    popup_id: &str,
    drawing_id: Option<u64>,
    view_name: &str,
    display_cut_lines: bool,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_popup) = ui.begin_popup(popup_id) else {
        return;
    };
    view.highlighted_drawing_crop = Some(view_name.to_owned());
    if crate::accessibility::menu_item(ui, "Repeat Crop") {
        view.repeat_drawing_crop = true;
    }
    if crate::accessibility::menu_item(ui, "Delete")
        && let Some(drawing) = drawing_id
    {
        actions.push(GuiShellAction::DrawingCrop(GuiDrawingCropAction::Delete(
            GuiDrawingCropDeleteRequest {
                drawing,
                view_name: view_name.to_owned(),
            },
        )));
        view.highlighted_drawing_crop = None;
    }
    ui.separator();
    if crate::accessibility::menu_item_selected(ui, "Display Crop Cut Lines", display_cut_lines)
        && let Some(drawing) = drawing_id
    {
        actions.push(GuiShellAction::DrawingCrop(
            GuiDrawingCropAction::SetCutLines(GuiDrawingCropCutLinesRequest {
                drawing,
                view_name: view_name.to_owned(),
                display_cut_lines: !display_cut_lines,
            }),
        ));
    }
    crate::accessibility::menu_item(ui, "Edit View Annotation Style");
}
