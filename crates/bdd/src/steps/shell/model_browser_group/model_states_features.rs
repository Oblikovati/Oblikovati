// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `model_states_features` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given(
    "The MCAD Software has an empty part with Primary, Capture State, and Copy State model states"
)]
fn empty_three_states(world: &mut BddWorld) {
    step_op(world, "mb.states_feat", "empty_three_states");
}

#[given("Copy State is active and the edit scope is a single member")]
fn copy_single_scope(world: &mut BddWorld) {
    step_op(world, "mb.states_feat", "copy_single_scope");
}

#[when("the user creates a rectangular sketch and extrudes it as a solid")]
fn create_sketch_extrusion(world: &mut BddWorld) {
    step_op(world, "mb.states_feat", "create_sketch_extrusion");
}

#[then("the extrusion is computed in Copy State")]
fn extrusion_computed(world: &mut BddWorld) {
    step_check(world, "mb.states_feat", "extrusion_computed");
}

#[then("its model-state indicator lists the extrusion as suppressed in Primary and Capture State")]
fn other_members_suppressed(world: &mut BddWorld) {
    step_check(world, "mb.states_feat", "other_members_suppressed");
}

#[when("the user shows the solid using All Visible on the active view representation")]
fn show_solid(world: &mut BddWorld) {
    step_op(world, "mb.states_feat", "show_solid");
}

#[when("activates Primary")]
fn activate_primary(world: &mut BddWorld) {
    step_op(world, "mb.states_feat", "activate_primary");
}

#[when("the user reactivates Copy State")]
fn reactivate_copy(world: &mut BddWorld) {
    step_op(world, "mb.states_feat", "reactivate_copy");
}

#[then("the solid is absent and the extrusion row is dimmed and struck through")]
fn absent_and_suppressed(world: &mut BddWorld) {
    step_check(world, "mb.states_feat", "absent_and_suppressed");
}

#[then("the solid is visible and the extrusion row is no longer struck through")]
fn visible_and_computed(world: &mut BddWorld) {
    step_check(world, "mb.states_feat", "visible_and_computed");
}

#[given("The MCAD Software has a part with Primary and Copy State model states")]
fn states_with_extrusion(world: &mut BddWorld) {
    step_op(world, "mb.states_feat", "states_with_extrusion");
}

#[given("the extrusion is suppressed in Primary and computed in Copy State")]
fn set_primary_suppression(world: &mut BddWorld) {
    step_op(world, "mb.states_feat", "set_primary_suppression");
}

#[given("Copy State is active and its solid body is visible")]
fn activate_copy_fixture(world: &mut BddWorld) {
    step_op(world, "mb.states_feat", "activate_copy_fixture");
}

#[when("the user activates the Primary model state")]
fn model_state_suppression_activate_primary(world: &mut BddWorld) {
    step_op(
        world,
        "mb.states_feat",
        "model_state_suppression_activate_primary",
    );
}

#[given("the user activates Copy State")]
#[when("the user activates Copy State")]
fn activate_copy(world: &mut BddWorld) {
    step_op(world, "mb.states_feat", "activate_copy");
}

#[then("the Primary model state is marked active")]
fn primary_marked(world: &mut BddWorld) {
    step_check(world, "mb.states_feat", "primary_marked");
}

#[then("Copy State is marked active")]
fn copy_marked(world: &mut BddWorld) {
    step_check(world, "mb.states_feat", "copy_marked");
}

#[then("the solid body is absent from the viewport")]
fn no_solid(world: &mut BddWorld) {
    step_check(world, "mb.states_feat", "no_solid");
}

#[then("the solid body is visible in the viewport")]
fn solid_visible(world: &mut BddWorld) {
    step_check(world, "mb.states_feat", "solid_visible");
}

#[then("the extrusion row is dimmed and struck through")]
fn suppressed_row(world: &mut BddWorld) {
    step_check(world, "mb.states_feat", "suppressed_row");
}

#[then("the extrusion row is no longer struck through")]
fn computed_row(world: &mut BddWorld) {
    step_check(world, "mb.states_feat", "computed_row");
}

#[given(
    "the user sets the extrusion to Suppress in Primary and Capture State and Compute in Copy State through the model-state table"
)]
#[given(
    "the user sets extrusion suppression in Primary and Capture State and leaves it computed in Copy State"
)]
fn set_saved_extrusion_suppression(world: &mut BddWorld) {
    step_op(world, "mb.states_feat", "set_saved_extrusion_suppression");
}

#[given("the user adds and accepts the Category property column in the model-state table")]
fn add_saved_category(world: &mut BddWorld) {
    step_op(world, "mb.states_feat", "add_saved_category");
}

#[given("the user sets the active state Category to Prototype and accepts the table")]
fn set_saved_prototype(world: &mut BddWorld) {
    step_op(world, "mb.states_feat", "set_saved_prototype");
}

#[given("the user reopens the model-state table and selects the Properties category")]
fn reopen_properties_for_fixture(world: &mut BddWorld) {
    step_op(world, "mb.states_feat", "reopen_properties_for_fixture");
}
