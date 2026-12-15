// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `model_states_core` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("a new empty part is active in the MCAD Software")]
fn new_empty_part(world: &mut BddWorld) {
    step_op(world, "mb.states", "new_empty_part");
}

#[given("the model browser shows the expanded Model State branch with Primary active")]
fn expanded_primary(world: &mut BddWorld) {
    step_op(world, "mb.states", "expanded_primary");
}

#[when("I open the Model State branch context menu")]
#[when("the user opens the Model State branch context menu")]
fn open_state_menu(world: &mut BddWorld) {
    step_op(world, "mb.states", "open_state_menu");
}

#[then("it offers New Model State, Expand All Children and Collapse All Children")]
#[then("it offers New Model State, Expand All Children and collapses All Children")]
fn state_menu_options(world: &mut BddWorld) {
    step_check(world, "mb.states", "state_menu_options");
}

#[when("I open the New Model State submenu")]
#[when("the user opens the New Model State submenu")]
fn open_state_submenu(world: &mut BddWorld) {
    step_op(world, "mb.states", "open_state_submenu");
}

#[then("it offers New Model State and Duplicate Primary")]
fn state_submenu_options(world: &mut BddWorld) {
    step_check(world, "mb.states", "state_submenu_options");
}

#[when("I choose New Model State")]
#[when("the user chooses New Model State")]
fn create_state(world: &mut BddWorld) {
    step_op(world, "mb.states", "create_state");
}

#[then("a new model-state entry appears and is active")]
#[then("its generated name is selected for inline editing")]
fn generated_name_selected(world: &mut BddWorld) {
    step_check(world, "mb.states", "generated_name_selected");
}

#[when("I enter a new state name and press Enter")]
#[when("the user enters a new state name and presses Enter")]
fn rename_state(world: &mut BddWorld) {
    step_op(world, "mb.states", "rename_state");
}

#[then("the new name appears in the model-state row and branch label")]
fn renamed_row_and_branch(world: &mut BddWorld) {
    step_check(world, "mb.states", "renamed_row_and_branch");
}

#[then("the browser root and document tab identify the new state")]
fn large_caption(world: &mut BddWorld) {
    step_check(world, "mb.states", "large_caption");
}

#[then("the browser root and document tab identify Primary")]
fn primary_caption(world: &mut BddWorld) {
    step_check(world, "mb.states", "primary_caption");
}

#[when("I double-click the Primary model-state entry")]
#[when("the user double-clicks the Primary model-state entry")]
fn activate_primary(world: &mut BddWorld) {
    step_op(world, "mb.states", "activate_primary");
}

#[then("Primary is marked as active")]
fn primary_active(world: &mut BddWorld) {
    step_check(world, "mb.states", "primary_active");
}

#[when("I double-click the new model-state entry")]
#[when("the user double-clicks the new model-state entry")]
fn activate_large(world: &mut BddWorld) {
    step_op(world, "mb.states", "activate_large");
}

#[then("the new state is marked as active")]
fn large_active(world: &mut BddWorld) {
    step_check(world, "mb.states", "large_active");
}

#[then("the viewport remains empty")]
fn viewport_empty(world: &mut BddWorld) {
    step_check(world, "mb.states", "viewport_empty");
}

#[given("a named non-primary model state is active")]
fn active_named_state(world: &mut BddWorld) {
    step_op(world, "mb.states", "active_named_state");
}

#[given("the user creates and activates a named non-primary model state in this session")]
fn prepare_named_source(world: &mut BddWorld) {
    step_op(world, "mb.states", "prepare_named_source");
}

#[given("the Model State branch is expanded")]
fn expanded_state_branch(world: &mut BddWorld) {
    step_op(world, "mb.states", "expanded_state_branch");
}

#[then("the duplicate action identifies the active state by name")]
fn duplicate_named(world: &mut BddWorld) {
    step_check(world, "mb.states", "duplicate_named");
}

#[when("I choose to duplicate the active state")]
#[when("the user chooses to duplicate the active state")]
fn duplicate_active(world: &mut BddWorld) {
    step_op(world, "mb.states", "duplicate_active");
}

#[then("a new model-state row appears with its generated name selected for editing")]
fn copy_selected(world: &mut BddWorld) {
    step_check(world, "mb.states", "copy_selected");
}

#[then("the source model state remains marked active")]
fn source_active(world: &mut BddWorld) {
    step_check(world, "mb.states", "source_active");
}

#[when("I enter a distinct name and press Enter")]
#[when("the user enters a distinct name and presses Enter")]
fn rename_copy(world: &mut BddWorld) {
    step_op(world, "mb.states", "rename_copy");
}

#[then("the source and renamed duplicate both remain in the tree")]
fn both_members(world: &mut BddWorld) {
    step_check(world, "mb.states", "both_members");
}

#[when("I double-click the duplicate")]
#[when("the user double-clicks the duplicate")]
fn activate_copy(world: &mut BddWorld) {
    step_op(world, "mb.states", "activate_copy");
}

#[then("the duplicate is marked active")]
fn copy_active(world: &mut BddWorld) {
    step_check(world, "mb.states", "copy_active");
}

#[then("the Model State branch, browser root and document tab identify the duplicate")]
fn copy_identified(world: &mut BddWorld) {
    step_check(world, "mb.states", "copy_identified");
}

#[given("the user creates model states Capture State and Copy State")]
#[given("the user creates model states Capture State and Copy State and activates Copy State")]
fn create_named_states(world: &mut BddWorld) {
    step_op(world, "mb.states", "create_named_states");
}

#[given("an empty part with Primary and a second model state is active in the MCAD Software")]
fn active_variant(world: &mut BddWorld) {
    step_op(world, "mb.states", "active_variant");
}

#[given("the second state is active and the edit scope is Single Member")]
fn single_scope(world: &mut BddWorld) {
    step_op(world, "mb.states", "single_scope");
}

#[when("I click the edit-scope control on the Model State branch")]
#[when("the user clicks the edit-scope control on the Model State branch")]
#[when("I click the edit-scope control again")]
#[when("the user clicks the edit-scope control again")]
fn toggle_scope(world: &mut BddWorld) {
    step_op(world, "mb.states", "toggle_scope");
}

#[then("its tooltip identifies All Members as the edit scope")]
fn all_scope_tooltip(world: &mut BddWorld) {
    step_check(world, "mb.states", "all_scope_tooltip");
}

#[then("its tooltip identifies Single Member as the edit scope")]
fn single_scope_tooltip(world: &mut BddWorld) {
    step_check(world, "mb.states", "single_scope_tooltip");
}

#[then("the browser root indicates All")]
fn root_all(world: &mut BddWorld) {
    step_check(world, "mb.states", "root_all");
}

#[then("the All indicator is removed from the browser root")]
fn root_single(world: &mut BddWorld) {
    step_check(world, "mb.states", "root_single");
}

#[then("the second model state remains active")]
fn variant_remains_active(world: &mut BddWorld) {
    step_check(world, "mb.states", "variant_remains_active");
}
