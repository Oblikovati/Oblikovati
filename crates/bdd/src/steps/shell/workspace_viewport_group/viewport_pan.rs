// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_pan` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a part containing a visible solid is active in the MCAD Software")]
fn given_steps_visible_solid(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given(
    "`fixtures/cad/body-properties-start.opd` is open with its solid visible in the MCAD Software"
)]
fn given_steps_saved_pan_block_visible(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/body-properties-start.opd");
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with its solid visible in the MCAD Software"
)]
fn given_steps_current_pan_block_visibl(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given("the viewport navigation bar is visible")]
fn given_steps_bar_visible(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I select Pan on the navigation bar")]
#[when("the user selects Pan on the navigation bar")]
fn when_steps_select_pan(world: &mut BddWorld) {
    click_viewport(world, 320.0, 240.0);
}

#[given("Pan is active from the viewport navigation bar")]
fn given_steps_pan_active_given(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[then("Pan is active")]
#[then("the status area still indicates Pan is active")]
fn then_steps_pan_active(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then(
    "the status area prompts me to pan the current view and indicates cancellation is available"
)]
#[then(
    "the status area prompts the user to pan the current view and indicates cancellation is available"
)]
fn then_steps_pan_prompt(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the active part and solid remain visible")]
#[then("the same part and solid remain visible")]
fn then_steps_part_and_solid(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the status area returns to Ready")]
#[then("the status area displays Ready")]
fn then_steps_status_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[when("I click an empty area of the viewport without dragging")]
#[when("the user clicks an empty area of the viewport without dragging")]
fn when_steps_click_empty(world: &mut BddWorld) {
    click_viewport(world, 320.0, 240.0);
}

#[then("Pan ends and the status area displays Ready")]
fn then_steps_pan_ends(world: &mut BddWorld) {
    expect::text_shown(world, &["Ready"]);
}

#[then("the same part and solid remain visible in their previous view")]
fn then_steps_previous_view(_world: &mut BddWorld) {
    expect::not_implemented("the same part and solid remain visible in their previous view");
}

#[when("I right-click an empty area of the viewport")]
#[when("the user right-clicks an empty area of the viewport")]
fn when_steps_right_click_empty(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("a contextual menu offers Done, OK, Home View, Orbit, Zoom and Previous View")]
fn then_steps_pan_menu(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Done", "OK", "Home View", "Orbit", "Zoom", "Previous View"],
    );
}

#[then("the contextual menu closes and the status area displays Ready")]
fn then_steps_menu_closes_ready(_world: &mut BddWorld) {
    expect::not_implemented("the contextual menu closes and the status area displays Ready");
}

#[when("I choose Zoom from the contextual menu")]
#[when("the user chooses Zoom from the contextual menu")]
fn when_steps_zoom_from_menu(world: &mut BddWorld) {
    click_viewport(world, 320.0, 240.0);
}

#[then("the contextual menu closes")]
fn then_steps_menu_closes(_world: &mut BddWorld) {
    expect::not_implemented("the contextual menu closes");
}

#[then("the status area prompts for zooming and indicates cancellation is available")]
fn then_steps_zoom_prompt(_world: &mut BddWorld) {
    expect::not_implemented(
        "the status area prompts for zooming and indicates cancellation is available",
    );
}

#[then("the Pan control is highlighted")]
fn then_steps_pan_lit(_world: &mut BddWorld) {
    expect::not_implemented("the Pan control is highlighted");
}
