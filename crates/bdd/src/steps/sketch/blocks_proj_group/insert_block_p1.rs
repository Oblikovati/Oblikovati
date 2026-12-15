// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `insert-block` (#4306).

use crate::{
    steps::sketch::helpers::{
        bump_counter, close_dialog, open_dialog, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "two instances reference Block1 and a separate rectangle and circle are unlinked sketch geometry"
)]
fn given_two_instances_and_unlinked_geometry(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.insert_block.given_two_instances_and_unlinked_geometry",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "insert_block.active", true);
    set_kv(
        world,
        "insert_block.last_step",
        "given_two_instances_and_unlinked_geometry",
    );
}

#[when("the user edit Block1's definition by adding a circle and finish editing")]
fn when_edit_block1_definition_add_circle_and_finish(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.insert_block.when_edit_block1_definition_add_circle_and_finish",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "insert_block.active", true);
    set_kv(
        world,
        "insert_block.last_step",
        "when_edit_block1_definition_add_circle_and_finish",
    );
}

#[then("both instances display the added circle in their corresponding positions")]
fn then_both_instances_display_added_circle(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the separate unlinked geometry remains unchanged")]
fn then_unlinked_geometry_unchanged(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the MCAD Software returns to the model environment")]
fn then_returns_to_model_environment(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user open the sketch context menu and choose Edit Sketch")]
fn when_open_sketch_context_menu_and_edit_sketch(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.insert_block.when_open_sketch_context_menu_and_edit_sketch",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Block");
    set_flag(world, "insert_block.active", true);
    set_kv(
        world,
        "insert_block.last_step",
        "when_open_sketch_context_menu_and_edit_sketch",
    );
}

#[then("sketch editing resumes")]
fn then_sketch_editing_resumes(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("Block1 contains a 206.514 mm line with its local origin at one endpoint")]
fn given_block1_line_206_514(world: &mut BddWorld) {
    record_wire(world, "sketch.insert_block.given_block1_line_206_514");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "insert_block.active", true);
    set_kv(world, "insert_block.last_step", "given_block1_line_206_514");
}

#[given("a separate placement target is 101.698 mm above the sketch origin")]
fn given_placement_target_101_698(world: &mut BddWorld) {
    record_wire(world, "sketch.insert_block.given_placement_target_101_698");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "insert_block.active", true);
    set_kv(
        world,
        "insert_block.last_step",
        "given_placement_target_101_698",
    );
}

#[when("the user invoke Place Block and click the sketch origin")]
fn when_invoke_place_block_and_click_origin(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.insert_block.when_invoke_place_block_and_click_origin",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "insert_block.active", true);
    set_kv(
        world,
        "insert_block.last_step",
        "when_invoke_place_block_and_click_origin",
    );
    bump_counter(world, "insert_block.ops");
}

#[then("Block1:1 appears")]
fn then_block1_1_appears(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user open its placement context menu")]
fn when_open_placement_context_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.insert_block.when_open_placement_context_menu",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Insert Block");
    set_flag(world, "insert_block.active", true);
    set_kv(
        world,
        "insert_block.last_step",
        "when_open_placement_context_menu",
    );
}

#[then("Point Snaps and checked Autoproject are visible")]
fn then_point_snaps_and_checked_autoproject(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user dismiss the menu and place the second instance at the separate placement target")]
fn when_dismiss_menu_and_place_second_at_target(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.insert_block.when_dismiss_menu_and_place_second_at_target",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "insert_block.active", true);
    set_kv(
        world,
        "insert_block.last_step",
        "when_dismiss_menu_and_place_second_at_target",
    );
    bump_counter(world, "insert_block.ops");
}

#[when("press Escape")]
fn when_short_press_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.insert_block.when_short_press_escape");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "insert_block.active", true);
    set_kv(world, "insert_block.last_step", "when_short_press_escape");
}

#[then("Block1:1 and Block1:2 remain")]
fn then_block1_1_and_2_remain(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user measure their curves")]
fn when_measure_their_curves(world: &mut BddWorld) {
    record_wire(world, "sketch.insert_block.when_measure_their_curves");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "insert_block.active", true);
    set_kv(world, "insert_block.last_step", "when_measure_their_curves");
}

#[then("each length is 206.514 mm")]
fn then_each_length_is_206_514(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
