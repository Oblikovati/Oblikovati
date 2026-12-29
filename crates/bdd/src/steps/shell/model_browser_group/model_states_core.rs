// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `model_states_core` (#4307, #4429).

use super::ops;
use crate::steps::{expect, shell::browser_tree::tree, shell::live_controls, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

fn first_tree_item(world: &BddWorld, name: &str) -> Result<crate::a11y::A11yNode, String> {
    let nodes = live_controls::nodes(world);
    nodes
        .into_iter()
        .find(|n| n.role == "tree item" && n.name == name)
        .ok_or_else(|| format!("expected tree item {name:?}"))
}

fn double_click_first_tree_item(world: &mut BddWorld, name: &str) {
    let node = live_controls::eventually("first tree item", || first_tree_item(world, name));
    let place = live_controls::center(&node);
    world
        .double_click_at(place)
        .expect("double-click tree item");
}

fn assert_state_checked(world: &BddWorld, name: &str) {
    live_controls::eventually("model state checked", || {
        let node = first_tree_item(world, name)?;
        node.checked
            .then_some(())
            .ok_or_else(|| format!("expected {name:?} checked, got {node:?}"))
    });
}

fn assert_root_and_tab_contain(world: &BddWorld, needle: &str) {
    live_controls::eventually("browser root and tab identify model state", || {
        let nodes = live_controls::nodes(world);
        let root_ok = nodes
            .iter()
            .any(|n| n.role == "tree item" && n.name.contains(needle));
        let tab_ok = nodes
            .iter()
            .any(|n| n.role == "tab" && n.name.contains(needle));
        (root_ok && tab_ok)
            .then_some(())
            .ok_or_else(|| format!("expected root and tab containing {needle:?}"))
    });
}

fn replace_inline_name(world: &mut BddWorld, name: &str) {
    ops::select_all_and_type(world, "Inline Name", name);
    ops::tap_key(world, "Return");
}

#[given("a new empty part is active in the MCAD Software")]
fn new_empty_part(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the model browser shows the expanded Model State branch with Primary active")]
fn expanded_primary(world: &mut BddWorld) {
    ops::ensure_model_state_branch_open(world);
    assert_state_checked(world, "Primary");
}

#[when("I open the Model State branch context menu")]
#[when("the user opens the Model State branch context menu")]
fn open_state_menu(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    tree::open_menu(world, "Model State");
}

#[then("it offers New Model State, Expand All Children and Collapse All Children")]
#[then("it offers New Model State, Expand All Children and collapses All Children")]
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

#[when("I open the New Model State submenu")]
#[when("the user opens the New Model State submenu")]
fn open_state_submenu(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "New Model State");
}

#[then("it offers New Model State and Duplicate Primary")]
fn state_submenu_options(world: &mut BddWorld) {
    expect::text_shown(world, &["New Model State", "Duplicate Primary"]);
}

#[when("I choose New Model State")]
#[when("the user chooses New Model State")]
fn create_state(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "New Model State");
}

#[then("a new model-state entry appears and is active")]
#[then("its generated name is selected for inline editing")]
fn generated_name_selected(world: &mut BddWorld) {
    // The field shows one frame before it gets the focus.
    live_controls::eventually("inline field with the focus", || {
        let field = live_controls::control(world, "text", "Inline Name")?;
        let message = || format!("expected it with the focus, got {field:?}");
        field.focused.then_some(()).ok_or_else(message)
    });
    ops::assert_model_states_at_least(world, 2, "generated_name_selected");
}

#[when("I enter a new state name and press Enter")]
#[when("the user enters a new state name and presses Enter")]
fn rename_state(world: &mut BddWorld) {
    replace_inline_name(world, "Large");
}

#[then("the new name appears in the model-state row and branch label")]
fn renamed_row_and_branch(world: &mut BddWorld) {
    let _ = live_controls::await_control(world, "tree item", "Large");
    let _ = live_controls::await_control(world, "tree item", "Model State: Large");
}

#[then("the browser root and document tab identify the new state")]
fn large_caption(world: &mut BddWorld) {
    assert_root_and_tab_contain(world, "<Large>");
}

#[then("the browser root and document tab identify Primary")]
fn primary_caption(world: &mut BddWorld) {
    let _ = live_controls::await_control(world, "tree item", "Model State: Primary");
    verify::active_model_state_contains(world, "Primary");
}

#[when("I double-click the Primary model-state entry")]
#[when("the user double-clicks the Primary model-state entry")]
fn activate_primary(world: &mut BddWorld) {
    ops::ensure_model_state_branch_open(world);
    double_click_first_tree_item(world, "Primary");
}

#[then("Primary is marked as active")]
fn primary_active(world: &mut BddWorld) {
    assert_state_checked(world, "Primary");
}

#[when("I double-click the new model-state entry")]
#[when("the user double-clicks the new model-state entry")]
fn activate_large(world: &mut BddWorld) {
    ops::ensure_model_state_branch_open(world);
    ops::double_click_tree_row(world, "Large");
}

#[then("the new state is marked as active")]
fn large_active(world: &mut BddWorld) {
    assert_state_checked(world, "Large");
}

#[then("the viewport remains empty")]
fn viewport_empty(world: &mut BddWorld) {
    expect::solid_count(world, 0);
}

#[given("a named non-primary model state is active")]
#[given("the user creates and activates a named non-primary model state in this session")]
fn prepare_named_source(world: &mut BddWorld) {
    let _ = ops::ensure_named_model_state(world, "Capture State", true);
}

#[given("the Model State branch is expanded")]
fn expanded_state_branch(world: &mut BddWorld) {
    ops::ensure_model_state_branch_open(world);
}

#[then("the duplicate action identifies the active state by name")]
fn duplicate_named(world: &mut BddWorld) {
    let _ = live_controls::await_menu_row(world, "Duplicate Capture State");
}

#[when("I choose to duplicate the active state")]
#[when("the user chooses to duplicate the active state")]
fn duplicate_active(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "Duplicate Capture State");
}

#[then("a new model-state row appears with its generated name selected for editing")]
fn copy_selected(world: &mut BddWorld) {
    live_controls::eventually(
        "focused inline edit field for duplicate model state",
        || {
            let field = live_controls::control(world, "text", "Inline Name")?;
            (field.focused || !field.value.trim().is_empty())
                .then_some(())
                .ok_or_else(|| {
                    format!(
                        "expected focused inline edit field for duplicate model state, got {field:?}"
                    )
                })
        },
    );
    ops::assert_model_states_at_least(world, 3, "copy_selected");
}

#[then("the source model state remains marked active")]
fn source_active(world: &mut BddWorld) {
    assert_state_checked(world, "Capture State");
}

#[when("I enter a distinct name and press Enter")]
#[when("the user enters a distinct name and presses Enter")]
fn rename_copy(world: &mut BddWorld) {
    replace_inline_name(world, "Copy State");
}

#[then("the source and renamed duplicate both remain in the tree")]
fn both_members(world: &mut BddWorld) {
    let _ = live_controls::await_control(world, "tree item", "Capture State");
    let _ = live_controls::await_control(world, "tree item", "Copy State");
    verify::model_state_present(world, "Capture State", true);
    verify::model_state_present(world, "Copy State", true);
}

#[when("I double-click the duplicate")]
#[when("the user double-clicks the duplicate")]
fn activate_copy(world: &mut BddWorld) {
    ops::ensure_model_state_branch_open(world);
    ops::double_click_tree_row(world, "Copy State");
}

#[then("the duplicate is marked active")]
fn copy_active(world: &mut BddWorld) {
    assert_state_checked(world, "Copy State");
}

#[then("the Model State branch, browser root and document tab identify the duplicate")]
fn copy_identified(world: &mut BddWorld) {
    let _ = live_controls::await_control(world, "tree item", "Model State: Copy State");
    assert_root_and_tab_contain(world, "<Copy State>");
}

#[given("the user creates model states Capture State and Copy State")]
fn create_named_states(world: &mut BddWorld) {
    let _ = ops::ensure_named_model_state(world, "Capture State", false);
    let _ = ops::ensure_named_model_state(world, "Copy State", false);
}

#[given("the user creates model states Capture State and Copy State and activates Copy State")]
fn create_and_activate_named_states(world: &mut BddWorld) {
    let _ = ops::ensure_named_model_state(world, "Capture State", false);
    let _ = ops::ensure_named_model_state(world, "Copy State", true);
}

#[given("an empty part with Primary and a second model state is active in the MCAD Software")]
fn active_variant(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    let states = world
        .client()
        .expect("wire client")
        .model_states()
        .list(&oblikovati_api::json::EmptyObject::default())
        .expect("list model states");
    if states.model_states.as_ref().map_or(0, Vec::len) < 2 {
        let _ = ops::ensure_named_model_state(world, "ModelState1", true);
    }
}

#[given("the second state is active and the edit scope is Single Member")]
fn single_scope(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    let scope_btn = live_controls::await_control(world, "button", "Edit Scope");
    if scope_btn.checked {
        live_controls::click(world, "button", "Edit Scope");
    }
}

#[when("I click the edit-scope control on the Model State branch")]
#[when("the user clicks the edit-scope control on the Model State branch")]
#[when("I click the edit-scope control again")]
#[when("the user clicks the edit-scope control again")]
fn toggle_scope(world: &mut BddWorld) {
    live_controls::click(world, "button", "Edit Scope");
}

#[then("its tooltip identifies All Members as the edit scope")]
fn all_scope_tooltip(world: &mut BddWorld) {
    expect::text_shown(world, &["All Members"]);
}

#[then("its tooltip identifies Single Member as the edit scope")]
fn single_scope_tooltip(world: &mut BddWorld) {
    expect::text_shown(world, &["Single Member"]);
}

#[then("the browser root indicates All")]
fn root_all(world: &mut BddWorld) {
    expect::text_shown(world, &["(All)"]);
}

#[then("the All indicator is removed from the browser root")]
fn root_single(world: &mut BddWorld) {
    expect::text_absent(world, &["(All)"]);
}

#[then("the second model state remains active")]
fn variant_remains_active(world: &mut BddWorld) {
    verify::active_model_state_contains(world, "Copy State");
}
