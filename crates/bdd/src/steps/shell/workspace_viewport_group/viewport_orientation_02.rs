// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orientation_02` (#4307).

use crate::steps::shell::helpers::{step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I confirm the options")]
#[when("the user confirms the options")]
fn when_behaviour_confirm_options(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.confirm_options");
}

#[then("the compass is visible around the orientation control")]
fn then_behaviour_compass_visible(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.compass_visible");
}

#[then("its north indicator appears to the right of the Top face")]
fn then_behaviour_north_right(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.north_right");
}

#[then("the block remains in Top view")]
fn then_behaviour_block_stays_top(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.block_stays_top");
}

#[then("the compass is enabled and the north angle is 90 degrees")]
fn then_behaviour_ninety_shown(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.ninety_shown");
}

#[when("I change the north angle to 0 degrees and confirm")]
#[when("the user changes the north angle to 0 degrees and confirms")]
fn when_behaviour_change_to_zero(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.change_to_zero");
}

#[then("the compass north indicator appears above the Top face")]
fn then_behaviour_north_above(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.north_above");
}

#[when("I disable the compass in the orientation control options and confirm")]
#[when("the user disables the compass in the orientation control options and confirms")]
fn when_behaviour_disable_compass(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.disable_compass");
}

#[then("the compass is hidden and the block remains visible")]
fn then_behaviour_compass_hidden(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.compass_hidden");
}

#[given("fit to view on orientation change is enabled")]
fn given_behaviour_fit_enabled(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.fit_enabled");
}

#[given("the block is magnified until its face extends beyond the viewport")]
#[when("I magnify the Front view until the block extends beyond the viewport")]
#[when("the user magnifies the Front view until the block extends beyond the viewport")]
fn given_behaviour_magnified(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.magnified");
}

#[when("I use the orientation control to change to Front view")]
#[when("the user uses the orientation control to change to Front view")]
fn when_behaviour_change_to_front(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.change_to_front");
}

#[when("I use the orientation control to change to Top view")]
#[when("the user uses the orientation control to change to Top view")]
fn when_behaviour_change_to_top(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.change_to_top");
}

#[then("the whole block is visible within the viewport")]
fn then_behaviour_whole_visible(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.whole_visible");
}

#[when("I disable fit to view on orientation change in the orientation control options")]
#[when("the user disables fit to view on orientation change in the orientation control options")]
#[when("I re-enable fit to view on orientation change")]
#[when("the user re-enables fit to view on orientation change")]
fn when_behaviour_toggle_fit(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.toggle_fit");
}

#[then("the block remains magnified beyond the viewport")]
fn then_behaviour_stays_magnified(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.stays_magnified");
}

#[given("a rectangular block is active in the MCAD Software in upright Front view")]
fn given_behaviour_block_upright_front(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_orientation",
        "behaviour.block_upright_front",
    );
}

#[given("the orientation control option to keep the model upright is disabled")]
fn given_behaviour_upright_off(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.upright_off");
}

#[when("I enable keep model upright and confirm the options")]
#[when("the user enables keep model upright and confirms the options")]
fn when_behaviour_enable_upright(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.enable_upright");
}

#[then("the Front view and its label rotate by a quarter turn in the screen plane")]
fn then_behaviour_turned_with_upright(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_orientation",
        "behaviour.turned_with_upright",
    );
}

#[then("the rectangular block remains visible")]
fn then_behaviour_block_visible(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.block_visible");
}

#[then("keep model upright is checked")]
fn then_behaviour_upright_checked(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.upright_checked");
}

#[when("I clear keep model upright and confirm the options")]
#[when("the user clears keep model upright and confirms the options")]
fn when_behaviour_clear_upright(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.clear_upright");
}

#[given("the orientation control is in the Top Right position")]
fn given_behaviour_in_top_right(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.in_top_right");
}

#[when("I set the orientation control position to Bottom Right and confirm")]
#[when("the user sets the orientation control position to Bottom Right and confirms")]
fn when_behaviour_to_bottom_right(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.to_bottom_right");
}

#[then("the orientation control appears near the lower-right viewport corner")]
#[then("the navigation bar appears above it on the right")]
fn then_behaviour_lower_right(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.lower_right");
}

#[then("the part view remains visible")]
fn then_behaviour_view_remains(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.view_remains");
}

#[then("the position is Bottom Right")]
fn then_behaviour_position_shown(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.position_shown");
}

#[when("I set the position to Bottom Left and confirm")]
#[when("the user sets the position to Bottom Left and confirms")]
fn when_behaviour_to_bottom_left(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.to_bottom_left");
}

#[then("the orientation control appears near the lower-left viewport corner")]
#[then("the navigation bar appears above it on the left")]
fn then_behaviour_lower_left(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.lower_left");
}

#[when("I restore the position to Top Right and confirm")]
#[when("the user restores the position to Top Right and confirms")]
fn when_behaviour_restore_top_right(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.restore_top_right");
}

#[given("no model geometry is selected")]
fn given_behaviour_nothing_selected(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.nothing_selected");
}

#[then("Lock to Current Selection is unavailable")]
fn then_behaviour_lock_off(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.lock_off");
}

#[when("I close the menu and select a visible face of the block")]
#[when("the user closes the menu and selects a visible face of the block")]
fn when_behaviour_select_a_face(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.select_a_face");
}

#[then("Lock to Current Selection is available")]
fn then_behaviour_lock_on(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.lock_on");
}

#[when("I choose Lock to Current Selection")]
#[when("the user chooses Lock to Current Selection")]
#[when("I choose Lock to Current Selection again")]
#[when("the user chooses Lock to Current Selection again")]
fn when_behaviour_choose_lock(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.choose_lock");
}

#[then("a lock indicator appears beside the orientation control")]
fn then_behaviour_lock_shown(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.lock_shown");
}

#[then("Lock to Current Selection is checked")]
fn then_behaviour_lock_checked(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.lock_checked");
}

#[then("the lock indicator disappears")]
fn then_behaviour_lock_gone(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "behaviour.lock_gone");
}
