// SPDX-License-Identifier: GPL-2.0-only
//! Browser rows and context menus for drawing Slice operations.
use crate::application::workspace_layout::browser_view::BrowserView;
use crate::declarative::view_models::drawing::GuiDrawingSliceSpec as DrawingSliceSpec;
use crate::{GuiDrawingSliceAction, GuiDrawingSliceDeleteRequest, GuiShellAction};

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
    super::browser_drawing_break_out::draw_view_op_node(
        ui,
        super::browser_drawing_break_out::ViewOpNodeSpec {
            popup_prefix: "slice",
            name: &spec.name,
            glyph: crate::icons::IconGlyph::SliceGraphics,
            expansion,
            id_suffix,
            source_view: &spec.source_view,
            source_sketch: &spec.source_sketch,
        },
        view,
        |view| {
            if crate::accessibility::menu_item(ui, "Repeat Slice") {
                view.repeat_drawing_slice = true;
            }
            if crate::accessibility::menu_item(ui, "Delete")
                && let Some(drawing) = drawing_id
            {
                actions.push(GuiShellAction::DrawingSlice(GuiDrawingSliceAction::Delete(
                    GuiDrawingSliceDeleteRequest {
                        drawing,
                        view_name: view_name.to_owned(),
                        slice_name: spec.name.clone(),
                    },
                )));
            }
            if crate::accessibility::menu_item(ui, "Edit Slice") {
                view.edit_drawing_slice = Some((view_name.to_owned(), spec.name.clone()));
            }
        },
    );
}
