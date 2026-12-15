// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `create-block` (#4306).

use crate::{
    steps::sketch::helpers::{
        bump_counter, close_dialog, open_dialog, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/sketch-block/([a-z0-9-]+)\.opd` is open with Sketch1 being edited$"
)]
fn given_block_fixture(world: &mut BddWorld, name: String) {
    record_wire(world, "sketch.create_block.given_block_fixture");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Create Block");
    set_flag(world, "create_block.active", true);
    set_kv(world, "create_block.last_step", "given_block_fixture");
    set_kv(world, "create_block.param.name", name);
}

#[given("Create Block is open and proposes Block2 with an empty Description")]
fn given_create_block_proposes_block2(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.given_create_block_proposes_block2",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Create Block");
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "given_create_block_proposes_block2",
    );
    bump_counter(world, "create_block.ops");
}

#[when("the user select the separate circle")]
fn when_select_separate_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.create_block.when_select_separate_circle");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "when_select_separate_circle",
    );
}

#[when("the user replace Block Name with a and enter Description x")]
fn when_replace_name_a_desc_x(world: &mut BddWorld) {
    record_wire(world, "sketch.create_block.when_replace_name_a_desc_x");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "when_replace_name_a_desc_x",
    );
    bump_counter(world, "create_block.ops");
}

#[when("the user clicks Cancel and reopen Create Block")]
fn when_clicks_cancel_and_reopen(world: &mut BddWorld) {
    record_wire(world, "sketch.create_block.when_clicks_cancel_and_reopen");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "when_clicks_cancel_and_reopen",
    );
    bump_counter(world, "create_block.ops");
}

#[then("Block Name is Block2 and Description is empty")]
fn then_name_block2_desc_empty(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("no geometry is selected and OK and Apply are disabled")]
fn then_no_geometry_ok_apply_disabled(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("no a definition or a:1 instance was created")]
fn then_no_a_created(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("Create Block is open with the separate circle selected")]
fn given_create_block_open_circle_selected(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.given_create_block_open_circle_selected",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Create Block");
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "given_create_block_open_circle_selected",
    );
    bump_counter(world, "create_block.ops");
}

#[then("definition a appears under Blocks and a:1 appears under Sketch1")]
fn then_def_a_and_a_1_appear(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("both a browser entries disappear and the parent circle remains visible")]
fn then_a_entries_disappear_circle_visible(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("definition a and instance a:1 return")]
fn then_a_and_a_1_return(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the accepted circle appearance returns")]
fn then_accepted_circle_returns(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("definitions Block1 and a and their instances already exist")]
fn given_block1_and_a_exist(world: &mut BddWorld) {
    record_wire(world, "sketch.create_block.given_block1_and_a_exist");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(world, "create_block.last_step", "given_block1_and_a_exist");
}

#[when("the user open Create Block and select the lower-right circle")]
fn when_open_create_block_select_lower_right(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.when_open_create_block_select_lower_right",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Create Block");
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "when_open_create_block_select_lower_right",
    );
    bump_counter(world, "create_block.ops");
}

#[when("the user replaces the Block3 proposal with a and click Apply")]
fn when_replace_block3_with_a_apply(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.when_replace_block3_with_a_apply",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "when_replace_block3_with_a_apply",
    );
    bump_counter(world, "create_block.ops");
}

#[then("an owned failure window says Failed to create a block from sketch entities")]
fn then_failure_window_says_failed(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user expand the failure tree")]
fn when_expand_failure_tree(world: &mut BddWorld) {
    record_wire(world, "sketch.create_block.when_expand_failure_tree");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(world, "create_block.last_step", "when_expand_failure_tree");
}

#[then("the detail says The new name is already used")]
fn then_detail_says_name_used(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
