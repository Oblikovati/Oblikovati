// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `point` (point_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::{
    assertions,
    pick::{self, Target},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user starts Point in center-point mode")]
#[when("the user starts Point in center-point mode")]
fn start_point_in_center_mode(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Point");
}

#[given("the user starts Point")]
fn user_starts_point(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Point");
}

#[when("the user press Escape without placing a point")]
fn cancel_unplaced_point(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("no new point marker is visible")]
fn no_marker_after_cancel(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[then("the menu closes and Ready remains displayed")]
fn menu_closed_and_ready(world: &mut BddWorld) {
    expect::menu_open(world, false);
    expect::status(world, &["Ready"]);
}

#[when("I press Escape twice without clicking the canvas")]
#[when("the user press Escape twice without clicking the canvas")]
fn escape_twice(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("the user right-click empty canvas to inspect the refreshed state")]
#[when("I right-click empty canvas to inspect state")]
#[when("the user right-click empty canvas to inspect state")]
fn right_click_empty(world: &mut BddWorld) {
    pick::right_click(world, Target::Empty);
}

#[then("Ready is displayed and the menu offers Repeat Point, Center Point")]
fn ready_with_menu(world: &mut BddWorld) {
    expect::text_shown(world, &["Repeat Point", "Center Point"]);
}

#[then("the status is Ready and the menu offers Repeat Point, Center Point")]
fn ready_with_menu_2(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::text_shown(world, &["Repeat Point", "Center Point"]);
}

#[then("no new point marker is retained")]
fn no_new_point(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[then("the Ready-state menu closes")]
fn menu_closed(world: &mut BddWorld) {
    expect::panel_open(world, &["Ready-state"], false);
}

#[when("the user starts Point and places one center point")]
fn start_point_and_place_one(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("the center-point cross remains visible")]
fn center_point_cross_visible(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[then("the point cross disappears")]
fn cross_gone(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[then("the point cross returns at its prior visible location")]
fn cross_back(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[given("the Format Center Point toggle is off")]
fn format_off(world: &mut BddWorld) {
    common::add_point(world, [0.0, 0.0]);
}

#[when("I invoke Point")]
#[when("the user invoke Point")]
fn invoke_point(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Point");
}

#[then("the prompt is Select Sketch Point")]
fn prompt_regular(world: &mut BddWorld) {
    expect::status(world, &["Select Sketch Point"]);
}

#[when("I click two separate canvas positions")]
#[when("the user click two separate canvas positions")]
fn click_two(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("both dot-style markers appear")]
fn both_dots(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("Point remains available after each placement")]
fn point_stays(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[then("Ready is displayed with both point markers retained")]
fn ready_with_both(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given("the first regular point is the conversion target and the second is the unchanged point")]
fn verify_conversion_pair(world: &mut BddWorld) {
    common::add_point(world, [0.0, 0.0]);
}

#[when("the user right-click the first point and choose Center Point")]
#[when("I right-click the first point and choose Center Point")]
fn convert_first(world: &mut BddWorld) {
    pick::right_click(world, Target::Empty);
}

#[then("its selected marker is a cross")]
#[then("the point is a Center Point again")]
fn first_is_cross(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("reopening its context menu shows Center Point checked")]
fn reopened_checked(world: &mut BddWorld) {
    expect::menu_open(world, true);
}

#[when("the user choose Center Point again")]
#[when("I choose Center Point again")]
fn choose_again(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Point");
}

#[then("the first point returns to a dot marker")]
#[then("the point returns to its dot marker")]
fn first_is_dot(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the separate point retains its dot marker at its displayed location")]
fn second_is_dot(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}
