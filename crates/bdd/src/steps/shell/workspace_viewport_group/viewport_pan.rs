// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_pan` (#4307).

use crate::steps::shell::helpers::{step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a part containing a visible solid is active in the MCAD Software")]
fn given_steps_visible_solid(world: &mut BddWorld) {
    step_op(world, "viewport_pan", "steps.visible_solid");
}

#[given(
    "`fixtures/cad/body-properties-start.opd` is open with its solid visible in the MCAD Software"
)]
fn given_steps_saved_pan_block_visible(world: &mut BddWorld) {
    step_op(world, "viewport_pan", "steps.saved_pan_block_visible");
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with its solid visible in the MCAD Software"
)]
fn given_steps_current_pan_block_visibl(world: &mut BddWorld) {
    step_op(world, "viewport_pan", "steps.current_pan_block_visible");
}

#[given("the viewport navigation bar is visible")]
fn given_steps_bar_visible(world: &mut BddWorld) {
    step_op(world, "viewport_pan", "steps.bar_visible");
}

#[when("I select Pan on the navigation bar")]
#[when("the user selects Pan on the navigation bar")]
fn when_steps_select_pan(world: &mut BddWorld) {
    step_op(world, "viewport_pan", "steps.select_pan");
}

#[given("Pan is active from the viewport navigation bar")]
fn given_steps_pan_active_given(world: &mut BddWorld) {
    step_op(world, "viewport_pan", "steps.pan_active_given");
}

#[then("Pan is active")]
#[then("the status area still indicates Pan is active")]
fn then_steps_pan_active(world: &mut BddWorld) {
    step_check(world, "viewport_pan", "steps.pan_active");
}

#[then(
    "the status area prompts me to pan the current view and indicates cancellation is available"
)]
#[then(
    "the status area prompts the user to pan the current view and indicates cancellation is available"
)]
fn then_steps_pan_prompt(world: &mut BddWorld) {
    step_check(world, "viewport_pan", "steps.pan_prompt");
}

#[then("the active part and solid remain visible")]
#[then("the same part and solid remain visible")]
fn then_steps_part_and_solid(world: &mut BddWorld) {
    step_check(world, "viewport_pan", "steps.part_and_solid");
}

#[then("the status area returns to Ready")]
#[then("the status area displays Ready")]
fn then_steps_status_ready(world: &mut BddWorld) {
    step_check(world, "viewport_pan", "steps.status_ready");
}

#[when("I click an empty area of the viewport without dragging")]
#[when("the user clicks an empty area of the viewport without dragging")]
fn when_steps_click_empty(world: &mut BddWorld) {
    step_op(world, "viewport_pan", "steps.click_empty");
}

#[then("Pan ends and the status area displays Ready")]
fn then_steps_pan_ends(world: &mut BddWorld) {
    step_check(world, "viewport_pan", "steps.pan_ends");
}

#[then("the same part and solid remain visible in their previous view")]
fn then_steps_previous_view(world: &mut BddWorld) {
    step_check(world, "viewport_pan", "steps.previous_view");
}

#[when("I right-click an empty area of the viewport")]
#[when("the user right-clicks an empty area of the viewport")]
fn when_steps_right_click_empty(world: &mut BddWorld) {
    step_op(world, "viewport_pan", "steps.right_click_empty");
}

#[then("a contextual menu offers Done, OK, Home View, Orbit, Zoom and Previous View")]
fn then_steps_pan_menu(world: &mut BddWorld) {
    step_check(world, "viewport_pan", "steps.pan_menu");
}

#[then("the contextual menu closes and the status area displays Ready")]
fn then_steps_menu_closes_ready(world: &mut BddWorld) {
    step_check(world, "viewport_pan", "steps.menu_closes_ready");
}

#[when("I choose Zoom from the contextual menu")]
#[when("the user chooses Zoom from the contextual menu")]
fn when_steps_zoom_from_menu(world: &mut BddWorld) {
    step_op(world, "viewport_pan", "steps.zoom_from_menu");
}

#[then("the contextual menu closes")]
fn then_steps_menu_closes(world: &mut BddWorld) {
    step_check(world, "viewport_pan", "steps.menu_closes");
}

#[then("the status area prompts for zooming and indicates cancellation is available")]
fn then_steps_zoom_prompt(world: &mut BddWorld) {
    step_check(world, "viewport_pan", "steps.zoom_prompt");
}

#[then("the Pan control is highlighted")]
fn then_steps_pan_lit(world: &mut BddWorld) {
    step_check(world, "viewport_pan", "steps.pan_lit");
}
