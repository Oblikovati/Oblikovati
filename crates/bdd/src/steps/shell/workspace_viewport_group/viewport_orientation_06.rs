// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orientation_06` (#4307).

use crate::steps::shell::helpers::{step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the navigation bar appears on the left side of the viewport")]
fn then_steps_bar_left(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "steps.bar_left");
}

#[then("the part remains in its existing view")]
fn then_steps_existing_view(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "steps.existing_view");
}

#[then("the orientation control and navigation bar return to the right side")]
fn then_steps_returned_right(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "steps.returned_right");
}

#[given("the orientation control is visible with its size set to Automatic")]
fn given_steps_automatic_size(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "steps.automatic_size");
}

#[when("I open the orientation control options and expand the size list")]
#[when("the user opens the orientation control options and expands the size list")]
fn when_steps_expand_size(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "steps.expand_size");
}

#[then("the list offers Automatic, Tiny, Small, Normal and Large")]
fn then_steps_size_rows(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "steps.size_rows");
}

#[when("I choose Large and confirm the options")]
#[when("the user chooses Large and confirms the options")]
fn when_steps_choose_large(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "steps.choose_large");
}

#[then("the orientation control is visibly larger in the viewport")]
fn then_steps_is_larger(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "steps.is_larger");
}

#[then("the orientation control returns to its earlier size in this viewport")]
fn then_steps_earlier_size(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "steps.earlier_size");
}

#[when("I reopen the options")]
#[when("the user reopens the options")]
fn when_steps_reopen_options(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "steps.reopen_options");
}

#[then("the on-screen position displays Top Left")]
fn then_steps_position_top_left(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "steps.position_top_left");
}

#[when("I choose Top Right and confirm")]
#[when("the user chooses Top Right and confirms")]
fn when_steps_choose_top_right(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "steps.choose_top_right");
}

#[then("the size displays Large")]
fn then_steps_size_large(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "steps.size_large");
}

#[when("I choose Automatic and confirm")]
#[when("the user chooses Automatic and confirms")]
fn when_steps_choose_automatic(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "steps.choose_automatic");
}

#[given("the viewport orientation control displays the Front view")]
fn given_wireframe_front_view(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "wireframe.front_view");
}

#[when("the user inspects the visible orientation face")]
#[when("the user inspects the viewport corners")]
fn when_wireframe_inspect_viewport(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "wireframe.inspect_viewport");
}

#[then("the square face is labeled FRONT in uppercase")]
fn then_wireframe_uppercase_front(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "wireframe.uppercase_front");
}

#[then("no diagonal stroke crosses the face")]
fn then_wireframe_no_diagonal(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "wireframe.no_diagonal");
}

#[then("the block and model browser remain visible")]
fn then_wireframe_block_and_browser(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "wireframe.block_and_browser");
}

#[then("an axis triad appears at the lower-left of the viewport")]
fn then_wireframe_triad_lower_left(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "wireframe.triad_lower_left");
}

#[then("the X axis points right and is red")]
fn then_wireframe_red_x(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "wireframe.red_x");
}

#[then("the Y axis points up and is green")]
fn then_wireframe_green_y(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "wireframe.green_y");
}

#[then("the Z axis is indicated in blue at the triad origin")]
fn then_wireframe_blue_z(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "wireframe.blue_z");
}

#[then("the orientation control remains at the upper-right of the viewport")]
fn then_wireframe_control_upper_right(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_orientation",
        "wireframe.control_upper_right",
    );
}
