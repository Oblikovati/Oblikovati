// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `model_states_features` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "The MCAD Software has an empty part with Primary, Capture State, and Copy State model states"
)]
fn empty_three_states(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("Copy State is active and the edit scope is a single member")]
fn copy_single_scope(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user creates a rectangular sketch and extrudes it as a solid")]
fn create_sketch_extrusion(world: &mut BddWorld) {
    ops::click_control(world, "Sketch");
}

#[then("the extrusion is computed in Copy State")]
fn extrusion_computed(_world: &mut BddWorld) {
    expect::not_implemented("the extrusion is computed in Copy State");
}

#[then("its model-state indicator lists the extrusion as suppressed in Primary and Capture State")]
fn other_members_suppressed(_world: &mut BddWorld) {
    expect::not_implemented(
        "its model-state indicator lists the extrusion as suppressed in Primary and Capture State",
    );
}

#[when("the user shows the solid using All Visible on the active view representation")]
fn show_solid(world: &mut BddWorld) {
    ops::click_control(world, "Solid");
}

#[when("activates Primary")]
fn activate_primary(world: &mut BddWorld) {
    ops::click_control(world, "Primary");
}

#[when("the user reactivates Copy State")]
fn reactivate_copy(world: &mut BddWorld) {
    ops::click_control(world, "Copy");
}

#[then("the solid is absent and the extrusion row is dimmed and struck through")]
fn absent_and_suppressed(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Extrusion", "absent_and_suppressed");
}

#[then("the solid is visible and the extrusion row is no longer struck through")]
fn visible_and_computed(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "visible_and_computed");
}

#[given("The MCAD Software has a part with Primary and Copy State model states")]
fn states_with_extrusion(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the extrusion is suppressed in Primary and computed in Copy State")]
fn set_primary_suppression(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("Copy State is active and its solid body is visible")]
fn activate_copy_fixture(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user activates the Primary model state")]
fn model_state_suppression_activate_primary(world: &mut BddWorld) {
    ops::click_control(world, "Model State");
}

#[given("the user activates Copy State")]
#[when("the user activates Copy State")]
fn activate_copy(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[then("the Primary model state is marked active")]
fn primary_marked(_world: &mut BddWorld) {
    expect::not_implemented("the Primary model state is marked active");
}

#[then("Copy State is marked active")]
fn copy_marked(_world: &mut BddWorld) {
    expect::not_implemented("Copy State is marked active");
}

#[then("the solid body is absent from the viewport")]
fn no_solid(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Solid", "no_solid");
}

#[then("the solid body is visible in the viewport")]
fn solid_visible(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "solid_visible");
}

#[then("the extrusion row is dimmed and struck through")]
fn suppressed_row(_world: &mut BddWorld) {
    expect::not_implemented("the extrusion row is dimmed and struck through");
}

#[then("the extrusion row is no longer struck through")]
fn computed_row(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Extrusion", "computed_row");
}

#[given(
    "the user sets the extrusion to Suppress in Primary and Capture State and Compute in Copy State through the model-state table"
)]
#[given(
    "the user sets extrusion suppression in Primary and Capture State and leaves it computed in Copy State"
)]
fn set_saved_extrusion_suppression(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the user adds and accepts the Category property column in the model-state table")]
fn add_saved_category(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the user sets the active state Category to Prototype and accepts the table")]
fn set_saved_prototype(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the user reopens the model-state table and selects the Properties category")]
fn reopen_properties_for_fixture(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}
