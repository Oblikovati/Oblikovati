// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `workspace_layout_07` (#4307).

use crate::steps::shell::helpers::{step_check, step_op};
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
    step_op(
        world,
        "workspace_layout",
        "native_part.open_named_extrusion",
    );
}

#[given("`fixtures/cad/workspace-layout-points.opd` is open in the MCAD Software")]
#[given(
    "`fixtures/cad/workspace-layout-points.opd` is open in the MCAD Software with multiple work points and other features"
)]
fn given_native_part_open_named_points(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "native_part.open_named_points");
}

#[given("Sketch1 is being edited")]
fn given_native_part_edit_named_sketch(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "native_part.edit_named_sketch");
}

#[then("InspectionPointA, InspectionPointB and InspectionPointC are shown in the browser")]
fn then_native_part_filtered_point_rows(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "native_part.filtered_point_rows");
}

#[then("the axis row retains a focus outline")]
fn then_origin_focus_nativ_axis_focus_outline(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "origin_focus_native.axis_focus_outline",
    );
}

#[then("the Center Point row retains a focus outline")]
fn then_origin_focus_nativ_center_focus_outline(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "origin_focus_native.center_focus_outline",
    );
}

#[given("a part document is open in the MCAD Software")]
fn given_steps_part_open(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "steps.part_open");
}

#[given("the 3D Model ribbon is active")]
#[given("the 3D Model ribbon tab is active")]
fn given_steps_model_tab_active(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "steps.model_tab_active");
}

#[when("I select the View ribbon tab")]
fn when_steps_select_view(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "steps.select_view");
}

#[then("the ribbon displays view, appearance, window and navigation controls")]
#[then("the ribbon displays Visibility, Appearance and Windows panels")]
fn then_steps_view_groups(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "steps.view_groups");
}

#[then("the viewport navigation controls remain at the right edge")]
fn then_steps_navigation_controls_on_r(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "steps.navigation_controls_on_right",
    );
}

#[then("the active document remains displayed")]
fn then_steps_document_displayed(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "steps.document_displayed");
}

#[given("the model browser is visible at the left of the workspace")]
#[given("the model browser is docked to the left edge of the workspace")]
fn given_steps_browser_left(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "steps.browser_left");
}

#[when("I open the User Interface menu from the View ribbon tab")]
#[when("the user opens the User Interface menu from the View ribbon tab")]
fn when_steps_open_user_interface(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "steps.open_user_interface");
}

#[when("I reopen the User Interface menu")]
#[when("the user reopens the User Interface menu")]
fn when_steps_reopen_user_interface(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "steps.reopen_user_interface");
}

#[when("I clear the Model Browser option")]
#[when("the user clears the Model Browser option")]
#[when("I select the Model Browser option again")]
#[when("the user selects the Model Browser option again")]
fn when_steps_toggle_browser(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "steps.toggle_browser");
}

#[then("the model browser is hidden")]
fn then_steps_browser_hidden(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "steps.browser_hidden");
}

#[then("the viewport extends into the space it occupied")]
#[then("the drawing area extends into the space it occupied")]
#[then("the viewport occupies the space previously used by the docked browser")]
fn then_steps_left_space_free(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "steps.left_space_free");
}

#[then("the sketch viewport extends into the freed space")]
fn then_steps_sketch_left_space_free(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "steps.sketch_left_space_free");
}

#[then("the Model Browser option is unchecked")]
fn then_steps_option_unchecked(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "steps.option_unchecked");
}

#[then("the Model Browser option is checked")]
fn then_steps_option_checked(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "steps.option_checked");
}

#[then("the model browser returns to the left of the workspace")]
#[then("the model browser docks at the left edge")]
fn then_steps_browser_returned(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "steps.browser_returned");
}

#[when("the user drags the model browser by its header into the viewport")]
#[when("I drag the model browser by its header into the viewport")]
fn when_steps_drag_into_viewport(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "steps.drag_into_viewport");
}

#[then("the model browser becomes a floating panel over the viewport")]
fn then_steps_browser_floating(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "steps.browser_floating");
}

#[when("the user drags the floating browser by its header to the left edge of the workspace")]
#[when("the user drags its header to the left edge of the workspace")]
#[when("I drag the floating browser by its header to the left edge of the workspace")]
#[when("I drag its header to the left edge of the workspace")]
#[when("I drag the floating browser header to the left edge of the workspace")]
#[when("the user drags the floating browser header to the left edge of the workspace")]
fn when_steps_drag_left(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "steps.drag_left");
}

#[when("the user drags its header to the right edge of the workspace")]
#[when("I drag its header to the right edge of the workspace")]
fn when_steps_drag_right(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "steps.drag_right");
}

#[then("the viewport occupies the remaining workspace")]
fn then_steps_right_space_free(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "steps.right_space_free");
}

#[then("the model browser docks at the right edge")]
fn then_steps_browser_right(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "steps.browser_right");
}

#[then("the viewport occupies the workspace to its left")]
fn then_steps_view_left_of_browser(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "steps.view_left_of_browser");
}

#[given("the model browser is docked to the left of the viewport")]
fn given_steps_docked_left_of_viewport(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "steps.docked_left_of_viewport");
}

#[when("I drag the boundary between the model browser and viewport to the right")]
#[when("the user drags the boundary between the model browser and viewport to the right")]
fn when_steps_drag_right_boundary(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "steps.drag_right_boundary");
}

#[then("the model browser becomes wider")]
fn then_steps_browser_wider(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "steps.browser_wider");
}

#[then("the viewport becomes narrower")]
fn then_steps_viewport_narrower(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "steps.viewport_narrower");
}

#[then("the document and model tree remain displayed")]
fn then_steps_tree_remains(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "steps.tree_remains");
}

#[when("I drag the boundary back to its original position")]
#[when("the user drags the boundary back to its original position")]
fn when_steps_drag_back(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "steps.drag_back");
}

#[then("the model browser and viewport return to their previous widths")]
fn then_steps_widths_back(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "steps.widths_back");
}

#[then("the application controls occupy the top row")]
fn then_wireframe_ribbon_application_controls_top(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_ribbon.application_controls_top",
    );
}
