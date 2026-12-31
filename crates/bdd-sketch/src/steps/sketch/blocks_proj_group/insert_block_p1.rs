// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `insert-block` (#4306).

use super::{
    super::{pick, shared},
    block_tool, ops, placed_block, placed_lines,
};
use crate::steps::expect;
use crate::steps::shell::browser_tree::tree;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The two blocks of the fixture for the edit of a definition.
const INSTANCES: [placed_block::Place; 2] = [[0.0, 0.0], [15.0, 0.0]];
/// The center of the added circle and a place on it, from the insertion point of the block.
const ADDED_CIRCLE: [placed_block::Place; 2] = [[-2.6, 2.4], [-3.9, 2.4]];

#[given(
    "two instances reference Block1 and a separate rectangle and circle are unlinked sketch geometry"
)]
fn given_two_instances_and_unlinked_geometry(world: &mut BddWorld) {
    placed_block::are_at(world, &INSTANCES);
    expect::browser_rows(world, &["Block1:1", "Block1:2"], true);
    assertions::assert_sketch_kind(world, "line", 4);
    assertions::assert_sketch_kind(world, "circle", 1);
    trace::note_start(world);
}

#[when("the user edit Block1's definition by adding a circle and finish editing")]
fn when_edit_block1_definition_add_circle_and_finish(world: &mut BddWorld) {
    pick::look_at_area(world, [-2.0, 3.0], 36.0);
    block_tool::choose_for_definition(world, "Block1", "Edit Block");
    // The note of the start has the sketch without the curves of the open block.
    shared::restart_command(world, "Sketch.Circle");
    for at in ADDED_CIRCLE {
        pick::click(world, pick::Target::At(at));
    }
    ops::tap_key(world, "Escape");
    ops::click_ui(world, "Finish Edit Block");
}

#[then("both instances display the added circle in their corresponding positions")]
fn then_both_instances_display_added_circle(world: &mut BddWorld) {
    let [center, edge] = ADDED_CIRCLE;
    let radius = center[0] - edge[0];
    for [x, y] in INSTANCES {
        let top = [x + center[0], y + center[1] + radius];
        placed_block::are_drawn(world, &[top, [x + edge[0], y + edge[1]]]);
    }
}

#[then("the separate unlinked geometry remains unchanged")]
fn then_unlinked_geometry_unchanged(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[then("the MCAD Software returns to the model environment")]
fn then_returns_to_model_environment(world: &mut BddWorld) {
    expect::text_absent(world, &["Finish Sketch", "Finish Edit Block"]);
    expect::text_shown(world, &["3D Model"]);
}

#[when("the user open the sketch context menu and choose Edit Sketch")]
fn when_open_sketch_context_menu_and_edit_sketch(world: &mut BddWorld) {
    tree::choose_in_menu(world, "Sketch3", "Edit Sketch");
}

#[then("sketch editing resumes")]
fn then_sketch_editing_resumes(world: &mut BddWorld) {
    expect::text_shown(world, &["Finish Sketch"]);
}

#[given("Block1 contains a 206.514 mm line with its local origin at one endpoint")]
fn given_block1_line_206_514(world: &mut BddWorld) {
    placed_lines::has_only_definition(world);
}

#[given("a separate placement target is 101.698 mm above the sketch origin")]
fn given_placement_target_101_698(world: &mut BddWorld) {
    placed_lines::target(world);
}

#[when("the user invoke Place Block and click the sketch origin")]
fn when_invoke_place_block_and_click_origin(world: &mut BddWorld) {
    placed_lines::place_first(world);
}

#[then("Block1:1 appears")]
fn then_block1_1_appears(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1"], true);
}

#[when("the user open its placement context menu")]
fn when_open_placement_context_menu(world: &mut BddWorld) {
    pick::right_click(world, pick::Target::Empty);
    expect::menu_open(world, true);
}

#[then("Point Snaps and checked Autoproject are visible")]
fn then_point_snaps_and_checked_autoproject(world: &mut BddWorld) {
    placed_lines::menu_has_snaps(world);
}

#[when("the user dismiss the menu and place the second instance at the separate placement target")]
fn when_dismiss_menu_and_place_second_at_target(world: &mut BddWorld) {
    placed_lines::dismiss_and_place_second(world);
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
    placed_lines::measure_both(world);
}

#[then("each length is 206.514 mm")]
fn then_each_length_is_206_514(world: &mut BddWorld) {
    placed_lines::both_have(world, "Length 206.514 mm");
}
