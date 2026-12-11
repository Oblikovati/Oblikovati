// SPDX-License-Identifier: GPL-2.0-only
//! Sheet-space Slice pointer input and authored slice-line rendering.
use super::drawing_lines::screen_point;
use super::drawing_sheet_hit_test::hit_test_view;
use super::slice_view_dialog::{SliceStage, SliceViewDialog};
use crate::declarative::view_models::drawing::GuiDrawingDocument as DrawingDocument;
use crate::{GuiCommandState, GuiDrawingProjection};
use imgui::{MouseButton, Ui};

const SLICE_LINE_COLOR: [f32; 4] = [0.88, 0.56, 0.12, 1.0];

/// Handle sheet pointer input for an active Slice workflow. Returns true if consumed.
#[allow(clippy::too_many_arguments)]
pub(super) fn handle_sheet_input(
    ui: &Ui,
    state: &GuiCommandState,
    drawing: &DrawingDocument,
    projection: Option<&GuiDrawingProjection>,
    geom: ([f32; 2], [f32; 2], [f32; 2], [f64; 2]),
    slice_view: &mut SliceViewDialog,
) -> bool {
    let (pointer, minimum, maximum, dimensions) = geom;
    match slice_view.stage {
        SliceStage::Idle => return false,
        SliceStage::SelectView => {
            if ui.is_mouse_clicked(MouseButton::Left)
                && let Some(proj) = projection
                && let Some(view_name) =
                    hit_test_view(pointer, drawing, proj, minimum, maximum, dimensions, false)
            {
                slice_view.select_view(&view_name);
            }
        }
        SliceStage::Create { .. } => {
            if ui.is_mouse_clicked(MouseButton::Left)
                && let Some(proj) = projection
                && let Some(view_name) =
                    hit_test_view(pointer, drawing, proj, minimum, maximum, dimensions, false)
            {
                slice_view.try_select_related_sketch(state, &view_name, None);
            }
        }
        SliceStage::Edit { .. } => {}
    }
    true
}

/// Draw authored Slice lines on the drawing sheet.
pub(super) fn draw(
    list: &imgui::DrawListMut<'_>,
    projection: Option<&GuiDrawingProjection>,
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    let Some(projection) = projection else {
        return;
    };
    for line in &projection.slice_lines {
        let a = screen_point(line.start_mm, minimum, maximum, dimensions);
        let b = screen_point(line.end_mm, minimum, maximum, dimensions);
        list.add_line(a, b, SLICE_LINE_COLOR).thickness(2.0).build();
    }
}
