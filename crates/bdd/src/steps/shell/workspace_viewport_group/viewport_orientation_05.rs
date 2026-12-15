// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orientation_05` (#4307).

use crate::steps::shell::helpers::{step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the block is displayed obliquely with its top, front and right faces visible")]
fn then_navigation_block_oblique(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "navigation.block_oblique");
}

#[then("the orientation control shows the Top, Front and Right faces")]
fn then_navigation_three_faces(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "navigation.three_faces");
}

#[given("the orientation control options are open")]
fn given_option_rows_options_open(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "option_rows.options_open");
}

#[given("showing the orientation control on window creation is enabled")]
fn given_option_rows_shows_on_new(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "option_rows.shows_on_new");
}

#[given("Only in Current View is selected")]
fn given_option_rows_current_selected(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_orientation",
        "option_rows.current_selected",
    );
}

#[then("Only in Current View remains selected")]
fn then_option_rows_current_selected_check(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_orientation",
        "option_rows.current_selected_check",
    );
}

#[when("I clear the show-on-window-creation option")]
#[when("the user clears the show-on-window-creation option")]
#[when("I enable the show-on-window-creation option")]
#[when("the user enables the show-on-window-creation option")]
fn when_option_rows_toggle_new_window(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_orientation",
        "option_rows.toggle_new_window",
    );
}

#[then("the All 3D Views and Only in Current View choices are unavailable")]
fn then_option_rows_scope_off(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "option_rows.scope_off");
}

#[then("the position, size and inactive opacity controls remain available")]
fn then_option_rows_placement_on(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "option_rows.placement_on");
}

#[then("both visibility scope choices are available")]
fn then_option_rows_scope_on(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "option_rows.scope_on");
}

#[when("I select All 3D Views")]
#[when("the user selects All 3D Views")]
fn when_option_rows_select_all(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "option_rows.select_all");
}

#[then("All 3D Views is selected and Only in Current View is cleared")]
fn then_option_rows_all_selected(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "option_rows.all_selected");
}

#[when("I select Only in Current View")]
#[when("the user selects Only in Current View")]
fn when_option_rows_select_current(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "option_rows.select_current");
}

#[then("Only in Current View is selected and All 3D Views is cleared")]
fn then_option_rows_current_only(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "option_rows.current_only");
}

#[when("I cancel the options")]
#[when("the user cancels the options")]
fn when_option_rows_cancel_options(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "option_rows.cancel_options");
}

#[then("the options close and the part view remains displayed")]
fn then_option_rows_options_closed(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "option_rows.options_closed");
}

#[given("the Front View Plane is XY(+Z) and the Top View Plane is XZ(+Y)")]
fn given_option_rows_starting_planes(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "option_rows.starting_planes");
}

#[when("I open the Front View Plane list")]
#[when("the user opens the Front View Plane list")]
fn when_option_rows_open_front_list(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "option_rows.open_front_list");
}

#[then("it offers XY(+Z), XY(-Z), XZ(+Y), XZ(-Y), YZ(+X) and YZ(-X)")]
fn then_option_rows_plane_rows(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "option_rows.plane_rows");
}

#[when("I select XZ(+Y) as the Front View Plane")]
#[when("the user selects XZ(+Y) as the Front View Plane")]
fn when_option_rows_select_front_plane(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_orientation",
        "option_rows.select_front_plane",
    );
}

#[then("the Front View Plane displays XZ(+Y)")]
fn then_option_rows_front_now_top(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "option_rows.front_now_top");
}

#[then("the Top View Plane displays XY(+Z)")]
fn then_option_rows_top_now_front(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "option_rows.top_now_front");
}

#[when("I cancel the options and reopen them")]
#[when("the user cancels the options and reopens them")]
fn when_option_rows_cancel_and_reopen(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_orientation",
        "option_rows.cancel_and_reopen",
    );
}

#[then("the Front View Plane displays XY(+Z)")]
fn then_option_rows_front_restored(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "option_rows.front_restored");
}

#[then("the Top View Plane displays XZ(+Y)")]
fn then_option_rows_top_restored(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "option_rows.top_restored");
}

#[then("the active part remains visible")]
fn then_steps_visible_active_part(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "steps.visible_active_part");
}

#[given("its compass preference is off")]
fn given_steps_compass_off(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "steps.compass_off");
}

#[when("I open the orientation control context menu and choose Options")]
#[when("the user opens the orientation control context menu and chooses Options")]
#[when("I open the orientation control options")]
#[when("the user opens the orientation control options")]
fn when_steps_context_options(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "steps.context_options");
}

#[then("the options dialog displays controls for position, size and inactive opacity")]
fn then_steps_placement_controls(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "steps.placement_controls");
}

#[then("it displays view transition and orientation settings")]
fn then_steps_behavior_controls(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "steps.behavior_controls");
}

#[then("the compass option is unchecked and the north angle field is unavailable")]
#[then("the compass option is unchecked")]
fn then_steps_compass_unchecked(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "steps.compass_unchecked");
}

#[then("the north angle field is unavailable")]
fn then_steps_north_off(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "steps.north_off");
}

#[when("I enable the compass option")]
#[when("the user enables the compass option")]
fn when_steps_enable_compass(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "steps.enable_compass");
}

#[then("the north angle field becomes available")]
fn then_steps_north_on(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "steps.north_on");
}

#[when("I cancel the options dialog and reopen it")]
#[when("the user cancels the options dialog and reopens it")]
fn when_steps_cancel_reopen(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "steps.cancel_reopen");
}

#[given("the orientation control and navigation bar are at the upper right of the viewport")]
fn given_steps_at_upper_right(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "steps.at_upper_right");
}

#[when("I open the on-screen position list")]
#[when("the user opens the on-screen position list")]
fn when_steps_open_position_list(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "steps.open_position_list");
}

#[then("the list offers Top Right, Bottom Right, Top Left and Bottom Left")]
fn then_steps_position_rows(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "steps.position_rows");
}

#[when("I choose Top Left and confirm the options")]
#[when("the user chooses Top Left and confirms the options")]
fn when_steps_choose_top_left(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "steps.choose_top_left");
}

#[then("the orientation control appears at the upper left of the viewport")]
fn then_steps_at_upper_left(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "steps.at_upper_left");
}
