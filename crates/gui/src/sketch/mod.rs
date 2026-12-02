// SPDX-License-Identifier: GPL-2.0-only
//! Sketch commands, one folder per scenario feature under `features/sketch/`.
pub(crate) mod acad_import;
pub(crate) mod auto_dimension;
pub(crate) mod block_placement;
pub(crate) mod block_state;
pub(crate) mod chamfer;
pub(crate) mod command_alias;
pub(crate) mod constraint_dialog;
pub(crate) mod constraint_glyphs;
pub(crate) mod constraint_menu;
pub(crate) mod constraint_prompts;
pub(crate) mod create_block;
pub(crate) mod curvature;
#[path = "dimension-edit/mod.rs"]
pub(crate) mod dimension_edit;
#[path = "dimension-properties/mod.rs"]
pub(crate) mod dimension_properties;
pub(crate) mod equation_curve;
pub(crate) mod fillet;
pub(crate) mod freedom_glyphs;
pub(crate) mod geometry_text;
pub(crate) mod image_dialog;
pub(crate) mod image_overlay;
pub(crate) mod image_properties;
pub(crate) mod image_state;
pub(crate) mod inference_scope;
#[path = "inspect.rs"]
pub(crate) mod inspect;
#[path = "line/mod.rs"]
pub(crate) mod line;
pub(crate) mod marking_menu;
pub(crate) mod points_import_dialog;
pub(crate) mod polygon;
#[path = "precise-input/mod.rs"]
pub(crate) mod precise_input;
pub(crate) mod rectangular_pattern;
#[path = "region-properties/mod.rs"]
pub(crate) mod region_properties;
pub(crate) mod sketch_doctor;
pub(crate) mod spline;
pub(crate) mod text;

pub(crate) mod axes;

/// Draw sketch reading aids and return the relation under the pointer.
pub(crate) fn draw_viewport_overlays(
    ui: &imgui::Ui,
    request: &crate::GuiFrameRequest,
    dimension_positions: &[Option<crate::dimension_labels::LabelPosition>],
) -> Option<crate::GuiConstraintHover> {
    crate::sketch_pick_cue::draw_sketch_pick_cue(ui, request);
    crate::sketch_pick_cue::draw_model_pick_cue(ui, request);
    axes::draw(ui, request);
    sketch_doctor::draw_highlight_overlay(ui, request);
    constraint_dialog::draw_tool_aids(ui, request);
    rectangular_pattern::draw_overlay(ui, request);
    crate::dimension_labels::draw_dimension_labels(ui, request, dimension_positions);
    freedom_glyphs::draw_freedom_indicators(ui, request);
    constraint_glyphs::draw_constraint_glyphs(ui, request)
}
pub(crate) mod circular_pattern_tool;
pub(crate) mod copy_tool;
pub(crate) mod edit_coordinate_system;
pub(crate) mod extend;
pub(crate) mod mirror_tool;
pub(crate) mod move_tool;
pub(crate) mod offset_tool;
pub(crate) mod project_dwg;
pub(crate) mod project_geometry;
pub(crate) mod project_to_3d;
pub(crate) mod rotate_tool;
pub(crate) mod scale_tool;
pub(crate) mod split;
pub(crate) mod stretch_tool;
pub(crate) mod trim;
pub use block_state::{GuiBlockDefinitionProperties, GuiSketchBlockAction, GuiSketchBlockState};
pub use extend::GuiSketchExtendAction;
pub use project_dwg::{
    GuiProjectDwgSelectionMode, GuiSketchProjectDwgStatus, PROJECT_DWG_MINI_TOOLBAR_TITLE,
};
pub use project_geometry::{
    GuiCutEdgesDiagnostic, GuiSketchProjectGeometryAction, GuiSketchProjectGeometryMode,
};
pub use split::GuiSketchSplitAction;
pub use trim::GuiSketchTrimAction;

/// Render active sketch modify command context menus (Trim, Extend, Split, Project Geometry).
pub(crate) fn draw_command_menus(
    ui: &imgui::Ui,
    state: &crate::GuiCommandState,
    actions: &mut Vec<crate::GuiShellAction>,
) {
    trim::command_menu(ui, state, actions);
    extend::command_menu(ui, state, actions);
    split::command_menu(ui, state, actions);
    project_geometry::command_menu(ui, state, actions);
    project_geometry::cut_edges_diagnostic_dialog(ui, state, actions);
    project_dwg::mini_toolbar(ui, state, actions);
    project_to_3d::dialog(ui, state, actions);
    block_placement::command_menu(ui, state, actions);
    sketch_doctor::close_loop_command_menu(ui, state, actions);
}
