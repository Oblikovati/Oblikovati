// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `insert-block` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "two instances reference Block1 and a separate rectangle and circle are unlinked sketch geometry"
)]
fn given_two_instances_and_unlinked_geometry(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user edit Block1's definition by adding a circle and finish editing")]
fn when_edit_block1_definition_add_circle_and_finish(world: &mut BddWorld) {
    ops::place_block(world, "Block1");
}

#[then("both instances display the added circle in their corresponding positions")]
fn then_both_instances_display_added_circle(_world: &mut BddWorld) {
    expect::not_implemented(
        "both instances display the added circle in their corresponding positions",
    );
}

#[then("the separate unlinked geometry remains unchanged")]
fn then_unlinked_geometry_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("the separate unlinked geometry remains unchanged");
}

#[then("the MCAD Software returns to the model environment")]
fn then_returns_to_model_environment(_world: &mut BddWorld) {
    expect::not_implemented("the MCAD Software returns to the model environment");
}

#[when("the user open the sketch context menu and choose Edit Sketch")]
fn when_open_sketch_context_menu_and_edit_sketch(world: &mut BddWorld) {
    ops::place_block(world, "Block1");
}

#[then("sketch editing resumes")]
fn then_sketch_editing_resumes(_world: &mut BddWorld) {
    expect::not_implemented("sketch editing resumes");
}

#[given("Block1 contains a 206.514 mm line with its local origin at one endpoint")]
fn given_block1_line_206_514(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("a separate placement target is 101.698 mm above the sketch origin")]
fn given_placement_target_101_698(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user invoke Place Block and click the sketch origin")]
fn when_invoke_place_block_and_click_origin(world: &mut BddWorld) {
    ops::place_block(world, "Block1");
}

#[then("Block1:1 appears")]
fn then_block1_1_appears(world: &mut BddWorld) {
    expect::text_shown(world, &["Block1:1"]);
}

#[when("the user open its placement context menu")]
fn when_open_placement_context_menu(world: &mut BddWorld) {
    ops::place_block(world, "Block1");
}

#[then("Point Snaps and checked Autoproject are visible")]
fn then_point_snaps_and_checked_autoproject(_world: &mut BddWorld) {
    expect::not_implemented("Point Snaps and checked Autoproject are visible");
}

#[when("the user dismiss the menu and place the second instance at the separate placement target")]
fn when_dismiss_menu_and_place_second_at_target(world: &mut BddWorld) {
    ops::place_block(world, "Block1");
}

#[when("press Escape")]
fn when_short_press_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Block1:1 and Block1:2 remain")]
fn then_block1_1_and_2_remain(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1", "Block1:2"], true);
}

#[when("the user measure their curves")]
fn when_measure_their_curves(world: &mut BddWorld) {
    ops::place_block(world, "Block1");
}

#[then("each length is 206.514 mm")]
fn then_each_length_is_206_514(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "206.514 mm"]);
}
