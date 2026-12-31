// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `insert-block` (#4306): the window of the application does the
//! work, and the steps look at its result (#4430).

use super::{
    super::{measure_tool, pick, trace},
    block_tool, ops,
    placed_block::{self, BLOCK_AT_CORNER, Place},
    placed_lines,
};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then, when};
use pick::Target;

/// Free places for the insertion point.
const LOCATIONS: [Place; 2] = [[3.3, -4.1], [16.4, 1.9]];
/// The view shows both blocks.
const VIEW: (Place, f64) = ([5.0, 2.0], 34.0);
/// A click is as near to its place as one pixel of this view, or one step of the grid.
const CLICK_ERROR: f64 = 0.15;

fn start_placement(world: &mut BddWorld) {
    pick::look_at_area(world, VIEW.0, VIEW.1);
    trace::note_start(world);
    block_tool::choose_for_definition(world, "Block1", "Place Block");
    expect::status(world, &["Specify block placement point"]);
}

fn place_at(world: &mut BddWorld, places: &[Place]) {
    let start = placed_block::origins(world);
    for count in 1..=places.len() {
        pick::click(world, Target::At(places[count - 1]));
        let wanted: Vec<Place> = [&start[..], &places[..count]].concat();
        placed_block::are_near(world, &wanted, CLICK_ERROR);
    }
}

#[then("minimum spacing is 101.698 mm and angle is 0.00 degrees")]
fn then_spacing_and_angle(world: &mut BddWorld) {
    measure_tool::reports(world, &["Minimum Distance 101.698 mm", "Angle 0.00 deg"]);
}

#[given(
    "Block1 contains the reconstructed rectangle and inner circle with its local origin at the bottom-right corner"
)]
fn given_block1_rectangle_and_circle(world: &mut BddWorld) {
    placed_lines::has_only_definition(world);
}

#[given("no Block1 instances are placed")]
fn given_no_block1_instances(world: &mut BddWorld) {
    placed_block::are_at(world, &[]);
}

#[when("the user choose Place Block from Block1's definition context menu")]
#[when("the user invoke insertion of Block1")]
fn when_choose_place_block(world: &mut BddWorld) {
    start_placement(world);
}

#[then("placement starts without a dialog")]
fn then_placement_starts_without_dialog(world: &mut BddWorld) {
    expect::status(world, &["Specify block placement point"]);
    expect::panel_open(world, &["Place Block"], false);
    expect::dialog_open(world, false);
}

#[when("the user choose a location in the active sketch")]
fn when_choose_location_in_active_sketch(world: &mut BddWorld) {
    place_at(world, &LOCATIONS[..1]);
}

#[then("a new Block1 instance appears at that location")]
fn then_new_block1_instance_appears(world: &mut BddWorld) {
    placed_block::are_near(world, &LOCATIONS[..1], CLICK_ERROR);
    expect::browser_rows(world, &["Block1:1"], true);
}

#[then("the configured bottom-right insertion corner follows the placement click")]
fn then_bottom_right_corner_follows_click(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    placed_block::are_drawn(
        world,
        &BLOCK_AT_CORNER.outline(placed_block::origins(world)[0]),
    );
}

#[then("the rectangle and inner circle are targeted as one instance")]
fn then_rectangle_and_circle_targeted_as_one(world: &mut BddWorld) {
    let places = BLOCK_AT_CORNER.outline(placed_block::origins(world)[0]);
    placed_block::places_are_selected(world, &places, false);
    pick::click(world, Target::At(places[0]));
    placed_block::places_are_selected(world, &places[1..], true);
}

#[when("the user choose Place Block and choose two distinct insertion locations")]
fn when_place_two_instances(world: &mut BddWorld) {
    start_placement(world);
    place_at(world, &LOCATIONS);
}

#[then("two separately named instances appear")]
fn then_two_separately_named_instances(world: &mut BddWorld) {
    expect::browser_rows(world, &["Block1:1", "Block1:2"], true);
}

#[then("both contain the definition geometry")]
fn then_both_contain_definition_geometry(world: &mut BddWorld) {
    for at in placed_block::origins(world) {
        placed_block::are_drawn(world, &BLOCK_AT_CORNER.outline(at));
    }
}

#[then("repeated placement ends and both instances remain")]
#[then("two separately named instances appear and placement has ended")]
fn then_repeated_placement_ends_both_remain(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::browser_rows(world, &["Block1:1", "Block1:2"], true);
    placed_block::are_near(world, &LOCATIONS, CLICK_ERROR);
}

#[when("the user press Escape before placing an instance")]
fn when_press_escape_before_placing(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("no new instance appears in the active sketch")]
fn then_no_new_instance_appears(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::browser_rows(world, &["Block1:1"], false);
    placed_block::are_at(world, &[]);
    trace::is_unchanged(world);
}

#[when("the user place two instances of Block1 in one command and press Escape")]
fn when_place_two_and_escape(world: &mut BddWorld) {
    start_placement(world);
    place_at(world, &LOCATIONS);
    ops::tap_key(world, "Escape");
}
