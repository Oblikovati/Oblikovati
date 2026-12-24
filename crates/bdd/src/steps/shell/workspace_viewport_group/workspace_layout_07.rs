// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `workspace_layout_07` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/workspace-layout-native.opd` is open in the MCAD Software")]
#[given("`fixtures/cad/workspace-layout-native.opd` is active in the MCAD Software")]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open in the MCAD Software with nested model browser branches"
)]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is active in the MCAD Software with a 20 mm new-solid extrusion"
)]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is active in the MCAD Software with an extrusion and its underlying dimensioned sketch"
)]
fn given_native_part_open_named_extrusion(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/workspace-layout-native.opd");
}

#[given("`fixtures/cad/workspace-layout-points.opd` is open in the MCAD Software")]
#[given(
    "`fixtures/cad/workspace-layout-points.opd` is open in the MCAD Software with multiple work points and other features"
)]
fn given_native_part_open_named_points(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/workspace-layout-points.opd");
}

#[given("Sketch1 is being edited")]
fn given_native_part_edit_named_sketch(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[then("InspectionPointA, InspectionPointB and InspectionPointC are shown in the browser")]
fn then_native_part_filtered_point_rows(world: &mut BddWorld) {
    expect::browser_rows(
        world,
        &["InspectionPointA", "InspectionPointB", "InspectionPointC"],
        true,
    );
}

#[then("the axis row retains a focus outline")]
fn then_origin_focus_nativ_axis_focus_outline(_world: &mut BddWorld) {
    expect::not_implemented("the axis row retains a focus outline");
}

#[then("the Center Point row retains a focus outline")]
fn then_origin_focus_nativ_center_focus_outline(_world: &mut BddWorld) {
    expect::not_implemented("the Center Point row retains a focus outline");
}

#[given("a part document is open in the MCAD Software")]
fn given_steps_part_open(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[given("the 3D Model ribbon is active")]
#[given("the 3D Model ribbon tab is active")]
fn given_steps_model_tab_active(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when("I select the View ribbon tab")]
fn when_steps_select_view(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the ribbon displays view, appearance, window and navigation controls")]
fn then_steps_view_groups(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon displays view, appearance, window and navigation controls");
}

#[then("the ribbon displays Visibility, Appearance and Windows panels")]
fn then_steps_view_groups_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Visibility", "Appearance", "Windows"]);
}

#[then("the viewport navigation controls remain at the right edge")]
fn then_steps_navigation_controls_on_r(_world: &mut BddWorld) {
    expect::not_implemented("the viewport navigation controls remain at the right edge");
}

#[then("the active document remains displayed")]
fn then_steps_document_displayed(_world: &mut BddWorld) {
    expect::not_implemented("the active document remains displayed");
}

#[given("the model browser is visible at the left of the workspace")]
#[given("the model browser is docked to the left edge of the workspace")]
fn given_steps_browser_left(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when("I open the User Interface menu from the View ribbon tab")]
#[when("the user opens the User Interface menu from the View ribbon tab")]
fn when_steps_open_user_interface(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[when("I reopen the User Interface menu")]
#[when("the user reopens the User Interface menu")]
fn when_steps_reopen_user_interface(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[when("I clear the Model Browser option")]
#[when("the user clears the Model Browser option")]
#[when("I select the Model Browser option again")]
#[when("the user selects the Model Browser option again")]
fn when_steps_toggle_browser(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the model browser is hidden")]
fn then_steps_browser_hidden(_world: &mut BddWorld) {
    expect::not_implemented("the model browser is hidden");
}

#[then("the viewport extends into the space it occupied")]
#[then("the drawing area extends into the space it occupied")]
#[then("the viewport occupies the space previously used by the docked browser")]
fn then_steps_left_space_free(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the sketch viewport extends into the freed space")]
fn then_steps_sketch_left_space_free(_world: &mut BddWorld) {
    expect::not_implemented("the sketch viewport extends into the freed space");
}

#[then("the Model Browser option is unchecked")]
fn then_steps_option_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Model Browser"], false);
}

#[then("the Model Browser option is checked")]
fn then_steps_option_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Model Browser"], true);
}

#[then("the model browser returns to the left of the workspace")]
#[then("the model browser docks at the left edge")]
fn then_steps_browser_returned(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user drags the model browser by its header into the viewport")]
#[when("I drag the model browser by its header into the viewport")]
fn when_steps_drag_into_viewport(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the model browser becomes a floating panel over the viewport")]
fn then_steps_browser_floating(_world: &mut BddWorld) {
    expect::not_implemented("the model browser becomes a floating panel over the viewport");
}

#[when("the user drags the floating browser by its header to the left edge of the workspace")]
#[when("the user drags its header to the left edge of the workspace")]
#[when("I drag the floating browser by its header to the left edge of the workspace")]
#[when("I drag its header to the left edge of the workspace")]
#[when("I drag the floating browser header to the left edge of the workspace")]
#[when("the user drags the floating browser header to the left edge of the workspace")]
fn when_steps_drag_left(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[when("the user drags its header to the right edge of the workspace")]
#[when("I drag its header to the right edge of the workspace")]
fn when_steps_drag_right(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the viewport occupies the remaining workspace")]
fn then_steps_right_space_free(_world: &mut BddWorld) {
    expect::not_implemented("the viewport occupies the remaining workspace");
}

#[then("the model browser docks at the right edge")]
fn then_steps_browser_right(_world: &mut BddWorld) {
    expect::not_implemented("the model browser docks at the right edge");
}

#[then("the viewport occupies the workspace to its left")]
fn then_steps_view_left_of_browser(_world: &mut BddWorld) {
    expect::not_implemented("the viewport occupies the workspace to its left");
}

#[given("the model browser is docked to the left of the viewport")]
fn given_steps_docked_left_of_viewport(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when("I drag the boundary between the model browser and viewport to the right")]
#[when("the user drags the boundary between the model browser and viewport to the right")]
fn when_steps_drag_right_boundary(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the model browser becomes wider")]
fn then_steps_browser_wider(_world: &mut BddWorld) {
    expect::not_implemented("the model browser becomes wider");
}

#[then("the viewport becomes narrower")]
fn then_steps_viewport_narrower(_world: &mut BddWorld) {
    expect::not_implemented("the viewport becomes narrower");
}

#[then("the document and model tree remain displayed")]
fn then_steps_tree_remains(_world: &mut BddWorld) {
    expect::not_implemented("the document and model tree remain displayed");
}

#[when("I drag the boundary back to its original position")]
#[when("the user drags the boundary back to its original position")]
fn when_steps_drag_back(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the model browser and viewport return to their previous widths")]
fn then_steps_widths_back(_world: &mut BddWorld) {
    expect::not_implemented("the model browser and viewport return to their previous widths");
}

#[then("the application controls occupy the top row")]
fn then_wireframe_ribbon_application_controls_top(_world: &mut BddWorld) {
    expect::not_implemented("the application controls occupy the top row");
}
