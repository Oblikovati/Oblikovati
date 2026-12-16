// SPDX-License-Identifier: GPL-2.0-only
//! Browser rows and context menus for drawing Break Out operations.
use crate::application::workspace_layout::browser_view::BrowserView;
use crate::declarative::view_models::drawing::GuiDrawingBreakOutSpec as DrawingBreakOutSpec;
use crate::{GuiDrawingBreakOutAction, GuiDrawingBreakOutDeleteRequest, GuiShellAction};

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

pub(super) struct ViewOpNodeSpec<'a> {
    pub(super) popup_prefix: &'a str,
    pub(super) name: &'a str,
    pub(super) glyph: crate::icons::IconGlyph,
    pub(super) expansion: Option<bool>,
    pub(super) id_suffix: &'a str,
    pub(super) source_view: &'a str,
    pub(super) source_sketch: &'a str,
}

pub(super) fn draw_view_op_node(
    ui: &imgui::Ui,
    spec: ViewOpNodeSpec<'_>,
    view: &mut BrowserView,
    draw_menu_items: impl FnOnce(&mut BrowserView),
) {
    let popup_id = format!("##{}-ctx-{}", spec.popup_prefix, spec.id_suffix);
    let node = ui
        .tree_node_config(format!("    {}###{}", spec.name, spec.id_suffix))
        .open_on_arrow(false)
        .default_open(false);
    let token = match spec.expansion {
        Some(open) => node.opened(open, imgui::Condition::Always).push(),
        None => node.push(),
    };
    crate::accessibility::record_tree_item(ui, spec.name, true);
    super::browser_art::prefix(
        ui,
        view,
        spec.glyph,
        super::browser_art::tree_label_anchor(ui),
    );
    if ui.is_item_hovered() && ui.is_mouse_released(imgui::MouseButton::Right) {
        ui.open_popup(&popup_id);
    }
    if let Some(_popup) = ui.begin_popup(&popup_id) {
        draw_menu_items(view);
        ui.separator();
        if crate::accessibility::menu_item(ui, "Expand All Children") {
            view.set_expansion(true);
        }
        if crate::accessibility::menu_item(ui, "Collapse All Children") {
            view.set_expansion(false);
        }
        crate::accessibility::menu_item(ui, "How To");
    }
    if token.is_some() {
        super::browser_drawing_crop::draw_sketch_row(
            ui,
            spec.source_view,
            spec.source_sketch,
            &format!("{}-src", spec.id_suffix),
            view,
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
    draw_view_op_node(
        ui,
        ViewOpNodeSpec {
            popup_prefix: "break-out",
            name: &spec.name,
            glyph: crate::icons::IconGlyph::DrawingBreakOut,
            expansion,
            id_suffix,
            source_view: view_name,
            source_sketch: &spec.source_sketch,
        },
        view,
        |view| {
            if crate::accessibility::menu_item(ui, "Repeat Break Out") {
                view.repeat_drawing_break_out = true;
            }
            if crate::accessibility::menu_item(ui, "Delete")
                && let Some(drawing) = drawing_id
            {
                actions.push(GuiShellAction::DrawingBreakOut(
                    GuiDrawingBreakOutAction::Delete(GuiDrawingBreakOutDeleteRequest {
                        drawing,
                        view_name: view_name.to_owned(),
                        break_out_name: spec.name.clone(),
                    }),
                ));
            }
            if crate::accessibility::menu_item(ui, "Edit Break Out") {
                view.edit_drawing_break_out = Some((view_name.to_owned(), spec.name.clone()));
            }
        },
    );
}
