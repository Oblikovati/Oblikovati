// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `features/sketch/project-dwg-geometry/scenario.feature`.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers as h;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiProjectDwgSelectionMode, GuiSketchProjectGeometryMode, PROJECT_DWG_MINI_TOOLBAR_TITLE,
};

#[given(
    "`fixtures/cad/empty-planar-sketch-right.opd` is open with Sketch1 active in Right view and drawing-underlay projection is active without an eligible underlay"
)]
fn given_empty_right_with_project_dwg_active(world: &mut ApplicationWorld) {
    h::open_empty_right_sketch1(world);
    h::invoke_project_dwg(world);
}

#[given("`fixtures/cad/empty-planar-sketch-right.opd` is open with Sketch1 active")]
fn given_empty_right_sketch1_active(world: &mut ApplicationWorld) {
    h::open_empty_right_sketch1(world);
}

#[given(
    "`fixtures/cad/empty-planar-sketch-right.opd` is open with Sketch1 active in Right view and no eligible retained drawing underlay"
)]
fn given_empty_right_no_underlay(world: &mut ApplicationWorld) {
    h::open_empty_right_sketch1(world);
}

#[given(
    "the user imports `fixtures/cad/project-dwg-geometry/ineligible-rectangle-mm.dxf` as converted curves using millimeter units without retaining a drawing underlay"
)]
fn given_imports_ineligible_rectangle_dxf(world: &mut ApplicationWorld) {
    h::import_dxf_converted_mm(world, h::INELIGIBLE_DXF_FIXTURE);
}

#[when("the user cancel before committing a selection")]
fn when_cancel_before_committing(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[when("the user invoke drawing-underlay projection")]
fn when_invoke_project_dwg(world: &mut ApplicationWorld) {
    h::invoke_project_dwg(world);
}

#[when("the user click the converted DXF rectangle edge")]
fn when_click_converted_dxf_edge(world: &mut ApplicationWorld) {
    // Bottom edge of 40x20 mm rectangle runs from (0, 0) to (4.0, 0.0) cm.
    let edge_px = world.sketch_pixel_of([2.0, 0.0]);
    h::click_viewport(world, edge_px);
}

#[when("the user start drawing-underlay projection and select its middle toolbar icon")]
fn when_start_and_select_middle_icon(world: &mut ApplicationWorld) {
    h::invoke_project_dwg(world);
    h::click_mini_toolbar(world, "Loops");
}

#[when("the user select the right toolbar icon")]
fn when_select_right_icon(world: &mut ApplicationWorld) {
    h::click_mini_toolbar(world, "Blocks");
}

#[when("the user click the toolbar red X")]
fn when_click_toolbar_red_x(world: &mut ApplicationWorld) {
    h::click_mini_toolbar(world, "X");
}

#[when("the user open the toolbar options menu")]
fn when_open_toolbar_options_menu(world: &mut ApplicationWorld) {
    h::click_mini_toolbar(world, "Options");
}

#[then("the command closes without a visible projection")]
fn then_command_closes_without_projection(world: &mut ApplicationWorld) {
    h::assert_toolbar_closed_without_projection(world);
    world.expect_ready();
}

#[then("the mini-toolbar is displayed and the prompt requests drawing-underlay geometry")]
fn then_mini_toolbar_and_single_prompt(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(PROJECT_DWG_MINI_TOOLBAR_TITLE).is_some(),
        "expected Project DWG Geometry mini-toolbar to be visible"
    );
    assert!(
        matches!(
            world.state().sketch_project_geometry,
            Some(GuiSketchProjectGeometryMode::ProjectDwg(status))
                if status.selection_mode == GuiProjectDwgSelectionMode::SingleGeometry
        ),
        "expected SingleGeometry selection mode"
    );
    world.expect_status("Select drawing-underlay geometry");
}

#[then("no visible projected output or selected-source preview is added")]
fn then_no_projection_or_preview_added(world: &mut ApplicationWorld) {
    h::assert_no_projection_added(world);
    assert!(
        world.state().sketch_selection.entities.is_empty()
            && world.state().selected_edge_outlines.is_empty(),
        "expected no selected-source preview highlight on converted DXF curves"
    );
    assert!(
        matches!(
            world.state().sketch_project_geometry,
            Some(GuiSketchProjectGeometryMode::ProjectDwg(_))
        ),
        "expected Project DWG Geometry command to remain active"
    );
}

#[then("the prompt requests drawing closed or open loops")]
fn then_prompt_requests_loops(world: &mut ApplicationWorld) {
    assert!(
        matches!(
            world.state().sketch_project_geometry,
            Some(GuiSketchProjectGeometryMode::ProjectDwg(status))
                if status.selection_mode == GuiProjectDwgSelectionMode::Loops
        ),
        "expected Loops selection mode"
    );
    world.expect_status("Select drawing closed or open loops");
}

#[then("the prompt requests drawing blocks with click or window selection")]
fn then_prompt_requests_blocks(world: &mut ApplicationWorld) {
    assert!(
        matches!(
            world.state().sketch_project_geometry,
            Some(GuiSketchProjectGeometryMode::ProjectDwg(status))
                if status.selection_mode == GuiProjectDwgSelectionMode::Blocks
        ),
        "expected Blocks selection mode"
    );
    world.expect_status("Select drawing blocks with click or window selection");
}

#[then("the toolbar closes and Ready returns without a visible projection")]
fn then_toolbar_closes_and_ready(world: &mut ApplicationWorld) {
    h::assert_toolbar_closed_without_projection(world);
    world.expect_ready();
}

#[then("Pin Mini-Toolbar Position and Auto Fade are offered")]
fn then_options_menu_items_offered(world: &mut ApplicationWorld) {
    assert!(
        matches!(
            world.state().sketch_project_geometry,
            Some(GuiSketchProjectGeometryMode::ProjectDwg(status)) if status.options_open
        ),
        "expected Project DWG Geometry options menu to be open"
    );
    world.expect_text("Pin Mini-Toolbar Position");
    world.expect_text("Auto Fade");
}

#[then("the options menu and toolbar close")]
fn then_options_menu_and_toolbar_close(world: &mut ApplicationWorld) {
    assert!(
        world.state().sketch_project_geometry.is_none(),
        "expected Project DWG Geometry tool to close"
    );
    assert!(
        diagnostics::window_geometry(PROJECT_DWG_MINI_TOOLBAR_TITLE).is_none(),
        "expected Project DWG Geometry mini-toolbar to close"
    );
    world.expect_no_text("Pin Mini-Toolbar Position");
    world.expect_no_text("Auto Fade");
}

#[then("the sketch returns to Ready without a visible projection")]
fn then_sketch_returns_ready_without_projection(world: &mut ApplicationWorld) {
    h::assert_toolbar_closed_without_projection(world);
    world.expect_ready();
}
