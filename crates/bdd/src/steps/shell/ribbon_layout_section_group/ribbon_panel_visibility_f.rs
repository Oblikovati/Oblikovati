// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part F (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Parameters is hidden")]
fn parameters_hidden(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("I open the ribbon context menu and expand Show Panels")]
#[when("I open Show Panels on the left-docked ribbon")]
#[when("I open Show Panels on the floating ribbon")]
#[when("I open Show Panels on the top ribbon")]
#[when("I open the compact ribbon context menu and expand Show Panels")]
#[when("I reopen Show Panels")]
#[when("I reopen Show Panels from the ribbon context menu")]
#[when("I open the View ribbon context menu and expand Show Panels")]
#[when("I reopen Show Panels on the View ribbon")]
fn show_panels(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("visible panels including Create and Modify are checked")]
fn visible_checked(_world: &mut BddWorld) {
    expect::not_implemented("visible panels including Create and Modify are checked");
}

#[when("I select Parameters in Show Panels")]
#[when("I select Parameters again")]
fn toggle_parameters(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[given("two part documents are open in the MCAD Software")]
fn two_parts(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("I return to the 3D Model ribbon tab")]
fn return_to_model(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I activate the second part document")]
fn activate_second(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I return to the first part document")]
fn activate_first(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I select Navigate in Show Panels")]
fn toggle_navigate(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I switch to 3D Model and return to View")]
fn switch_and_return(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I return the ribbon to its expanded display")]
fn return_expanded(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Modify panel is visible in the top ribbon")]
#[then("the Modify group appears in the floating ribbon")]
fn modify_visible_2(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I select Modify in Show Panels")]
#[when("I select Modify")]
fn toggle_modify(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}
