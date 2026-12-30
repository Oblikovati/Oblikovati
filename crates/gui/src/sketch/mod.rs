// SPDX-License-Identifier: GPL-2.0-only
//! Sketch viewport overlays and inline dimension editing.
pub(crate) mod constraint_glyphs;
#[path = "dimension-edit/mod.rs"]
pub(crate) mod dimension_edit;
pub(crate) mod selection_window;

/// Draw sketch reading aids and return where the labels and marks of the open sketch are.
pub(crate) fn draw_viewport_overlays(
    ui: &imgui::Ui,
    request: &crate::GuiFrameRequest,
    dimension_positions: &[Option<crate::dimension_labels::LabelPosition>],
) -> Vec<crate::GuiSketchMark> {
    crate::declarative::model_pick_cue::draw_model_pick_cue(ui, request);
    crate::declarative::freedom_marks::draw_freedom_marks(ui, request);
    crate::declarative::gizmo_lines::draw_gizmo_lines(ui, request);
    selection_window::draw(ui, request);
    let mut marks =
        crate::dimension_labels::draw_dimension_labels(ui, request, dimension_positions);
    constraint_glyphs::draw_constraint_glyphs(ui, request, &mut marks);
    marks
}
