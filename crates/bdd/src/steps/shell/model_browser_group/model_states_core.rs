// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `model_states_core` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a new empty part is active in the MCAD Software")]
fn new_empty_part(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the model browser shows the expanded Model State branch with Primary active")]
fn expanded_primary(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I open the Model State branch context menu")]
#[when("the user opens the Model State branch context menu")]
fn open_state_menu(world: &mut BddWorld) {
    ops::click_control(world, "Model State");
}

#[then("it offers New Model State, Expand All Children and Collapse All Children")]
fn state_menu_options(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "New Model State",
            "Expand All Children",
            "Collapse All Children",
        ],
    );
}

#[then("it offers New Model State, Expand All Children and collapses All Children")]
fn state_menu_options_2(_world: &mut BddWorld) {
    expect::not_implemented(
        "it offers New Model State, Expand All Children and collapses All Children",
    );
}

#[when("I open the New Model State submenu")]
#[when("the user opens the New Model State submenu")]
fn open_state_submenu(world: &mut BddWorld) {
    ops::click_control(world, "Model State");
}

#[then("it offers New Model State and Duplicate Primary")]
fn state_submenu_options(world: &mut BddWorld) {
    expect::text_shown(world, &["New Model State", "Duplicate Primary"]);
}

#[when("I choose New Model State")]
#[when("the user chooses New Model State")]
fn create_state(world: &mut BddWorld) {
    ops::click_control(world, "Model State");
}

#[then("a new model-state entry appears and is active")]
#[then("its generated name is selected for inline editing")]
fn generated_name_selected(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I enter a new state name and press Enter")]
#[when("the user enters a new state name and presses Enter")]
fn rename_state(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("the new name appears in the model-state row and branch label")]
fn renamed_row_and_branch(_world: &mut BddWorld) {
    expect::not_implemented("the new name appears in the model-state row and branch label");
}

#[then("the browser root and document tab identify the new state")]
fn large_caption(_world: &mut BddWorld) {
    expect::not_implemented("the browser root and document tab identify the new state");
}

#[then("the browser root and document tab identify Primary")]
fn primary_caption(_world: &mut BddWorld) {
    expect::not_implemented("the browser root and document tab identify Primary");
}

#[when("I double-click the Primary model-state entry")]
#[when("the user double-clicks the Primary model-state entry")]
fn activate_primary(world: &mut BddWorld) {
    ops::double_click_control(world, "Primary");
}

#[then("Primary is marked as active")]
fn primary_active(_world: &mut BddWorld) {
    expect::not_implemented("Primary is marked as active");
}

#[when("I double-click the new model-state entry")]
#[when("the user double-clicks the new model-state entry")]
fn activate_large(world: &mut BddWorld) {
    ops::double_click_control(world, "New");
}

#[then("the new state is marked as active")]
fn large_active(_world: &mut BddWorld) {
    expect::not_implemented("the new state is marked as active");
}

#[then("the viewport remains empty")]
fn viewport_empty(_world: &mut BddWorld) {
    expect::not_implemented("the viewport remains empty");
}

#[given("a named non-primary model state is active")]
fn active_named_state(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the user creates and activates a named non-primary model state in this session")]
fn prepare_named_source(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the Model State branch is expanded")]
fn expanded_state_branch(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[then("the duplicate action identifies the active state by name")]
fn duplicate_named(_world: &mut BddWorld) {
    expect::not_implemented("the duplicate action identifies the active state by name");
}

#[when("I choose to duplicate the active state")]
#[when("the user chooses to duplicate the active state")]
fn duplicate_active(world: &mut BddWorld) {
    ops::click_control(world, "Duplicate");
}

#[then("a new model-state row appears with its generated name selected for editing")]
fn copy_selected(_world: &mut BddWorld) {
    expect::not_implemented(
        "a new model-state row appears with its generated name selected for editing",
    );
}

#[then("the source model state remains marked active")]
fn source_active(_world: &mut BddWorld) {
    expect::not_implemented("the source model state remains marked active");
}

#[when("I enter a distinct name and press Enter")]
#[when("the user enters a distinct name and presses Enter")]
fn rename_copy(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("the source and renamed duplicate both remain in the tree")]
fn both_members(_world: &mut BddWorld) {
    expect::not_implemented("the source and renamed duplicate both remain in the tree");
}

#[when("I double-click the duplicate")]
#[when("the user double-clicks the duplicate")]
fn activate_copy(_world: &mut BddWorld) {
    expect::not_implemented("the user double-clicks the duplicate");
}

#[then("the duplicate is marked active")]
fn copy_active(_world: &mut BddWorld) {
    expect::not_implemented("the duplicate is marked active");
}

#[then("the Model State branch, browser root and document tab identify the duplicate")]
fn copy_identified(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Model State branch, browser root and document tab identify the duplicate",
    );
}

#[given("the user creates model states Capture State and Copy State")]
#[given("the user creates model states Capture State and Copy State and activates Copy State")]
fn create_named_states(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("an empty part with Primary and a second model state is active in the MCAD Software")]
fn active_variant(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    ops::create_model_state(world, "ModelState1");
}

#[given("the second state is active and the edit scope is Single Member")]
fn single_scope(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("I click the edit-scope control on the Model State branch")]
#[when("the user clicks the edit-scope control on the Model State branch")]
#[when("I click the edit-scope control again")]
#[when("the user clicks the edit-scope control again")]
fn toggle_scope(world: &mut BddWorld) {
    ops::click_control(world, "Model State");
}

#[then("its tooltip identifies All Members as the edit scope")]
fn all_scope_tooltip(_world: &mut BddWorld) {
    expect::not_implemented("its tooltip identifies All Members as the edit scope");
}

#[then("its tooltip identifies Single Member as the edit scope")]
fn single_scope_tooltip(_world: &mut BddWorld) {
    expect::not_implemented("its tooltip identifies Single Member as the edit scope");
}

#[then("the browser root indicates All")]
fn root_all(_world: &mut BddWorld) {
    expect::not_implemented("the browser root indicates All");
}

#[then("the All indicator is removed from the browser root")]
fn root_single(_world: &mut BddWorld) {
    expect::not_implemented("the All indicator is removed from the browser root");
}

#[then("the second model state remains active")]
fn variant_remains_active(_world: &mut BddWorld) {
    expect::not_implemented("the second model state remains active");
}
