// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_nav_wheel_03` (#4307).

use crate::steps::shell::helpers::{step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I open the big wheel size list")]
#[when("the user opens the big wheel size list")]
fn when_steps_open_big_list(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.open_big_list");
}

#[then("it offers Small, Normal and Large")]
fn then_steps_big_sizes(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.big_sizes");
}

#[when("I dismiss that list and open the wheel opacity list")]
#[when("the user dismisses that list and opens the wheel opacity list")]
fn when_steps_open_opacity_list(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.open_opacity_list");
}

#[then("it offers 25%, 50%, 75% and 90%")]
fn then_steps_opacity_rows(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.opacity_rows");
}

#[when("I dismiss the list and click Cancel")]
#[when("the user dismisses the list and clicks Cancel")]
fn when_steps_dismiss_cancel(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.dismiss_cancel");
}

#[then("the options dialog closes and the navigation wheel remains visible")]
fn then_steps_dialog_closed_wheel_up(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.dialog_closed_wheel_up");
}

#[given("a single rectangular block appears small in an active part in the MCAD Software")]
fn given_steps_small_block(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.small_block");
}

#[given("the full navigation wheel is open")]
fn given_steps_wheel_is_open(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.wheel_is_open");
}

#[when("I right-click the wheel and choose Fit to Window")]
#[when("the user right-clicks the wheel and chooses Fit to Window")]
fn when_steps_choose_fit(world: &mut BddWorld) {
    step_op(world, "viewport_nav_wheel", "steps.choose_fit");
}

#[then("the wheel remains open")]
#[then("the navigation wheel remains open")]
fn then_steps_stays_open(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.stays_open");
}

#[then("the wheel closes and the status area displays Ready")]
fn then_steps_closes_ready(world: &mut BddWorld) {
    step_check(world, "viewport_nav_wheel", "steps.closes_ready");
}
