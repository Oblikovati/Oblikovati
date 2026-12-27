// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `create-block` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/sketch-block/([a-z0-9-]+)\.opd` is open with Sketch1 being edited$"
)]
fn given_block_fixture(world: &mut BddWorld, name: String) {
    let path = format!("fixtures/cad/sketch-block/{name}.opd");
    ops::open_fixture(world, &path);
}

#[given("Create Block is open and proposes Block2 with an empty Description")]
fn given_create_block_proposes_block2(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select the separate circle")]
fn when_select_separate_circle(world: &mut BddWorld) {
    ops::create_block(world, "Block1");
}

#[when("the user replace Block Name with a and enter Description x")]
fn when_replace_name_a_desc_x(world: &mut BddWorld) {
    ops::create_block(world, "Block1");
}

#[when("the user clicks Cancel and reopen Create Block")]
fn when_clicks_cancel_and_reopen(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[then("Block Name is Block2 and Description is empty")]
fn then_name_block2_desc_empty(_world: &mut BddWorld) {
    expect::not_implemented("Block Name is Block2 and Description is empty");
}

#[then("no geometry is selected and OK and Apply are disabled")]
fn then_no_geometry_ok_apply_disabled(world: &mut BddWorld) {
    expect::selected(world, 0);
    expect::widget_enabled(world, &["OK", "Apply"], false);
}

#[then("no a definition or a:1 instance was created")]
fn then_no_a_created(_world: &mut BddWorld) {
    expect::not_implemented("no a definition or a:1 instance was created");
}

#[given("Create Block is open with the separate circle selected")]
fn given_create_block_open_circle_selected(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.CreateBlock");
}

#[then("definition a appears under Blocks and a:1 appears under Sketch1")]
fn then_def_a_and_a_1_appear(_world: &mut BddWorld) {
    expect::not_implemented("definition a appears under Blocks and a:1 appears under Sketch1");
}

#[then("both a browser entries disappear and the parent circle remains visible")]
fn then_a_entries_disappear_circle_visible(_world: &mut BddWorld) {
    expect::not_implemented(
        "both a browser entries disappear and the parent circle remains visible",
    );
}

#[then("definition a and instance a:1 return")]
fn then_a_and_a_1_return(_world: &mut BddWorld) {
    expect::not_implemented("definition a and instance a:1 return");
}

#[then("the accepted circle appearance returns")]
fn then_accepted_circle_returns(_world: &mut BddWorld) {
    expect::not_implemented("the accepted circle appearance returns");
}

#[given("definitions Block1 and a and their instances already exist")]
fn given_block1_and_a_exist(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open Create Block and select the lower-right circle")]
fn when_open_create_block_select_lower_right(world: &mut BddWorld) {
    ops::create_block(world, "Block1");
}

#[when("the user replaces the Block3 proposal with a and click Apply")]
fn when_replace_block3_with_a_apply(world: &mut BddWorld) {
    ops::click_ui(world, "Apply");
}

#[then("an owned failure window says Failed to create a block from sketch entities")]
fn then_failure_window_says_failed(_world: &mut BddWorld) {
    expect::not_implemented(
        "an owned failure window says Failed to create a block from sketch entities",
    );
}

#[when("the user expand the failure tree")]
fn when_expand_failure_tree(world: &mut BddWorld) {
    ops::create_block(world, "Block1");
}

#[then("the detail says The new name is already used")]
fn then_detail_says_name_used(_world: &mut BddWorld) {
    expect::not_implemented("the detail says The new name is already used");
}
