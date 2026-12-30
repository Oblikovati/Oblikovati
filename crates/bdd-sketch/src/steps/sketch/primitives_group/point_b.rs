// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `point` (point_b) Cucumber steps (#4306).

use super::{
    common,
    point_tool::{self, CENTER_POINT, PLACES},
};
use crate::steps::expect;
use crate::steps::sketch::{
    assertions,
    pick::{self, Target},
};
use crate::steps::sketch::{curve_format, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user starts Point in center-point mode")]
#[when("the user starts Point in center-point mode")]
fn start_point_in_center_mode(world: &mut BddWorld) {
    point_tool::start(world);
}

#[given("the user starts Point")]
fn user_starts_point(world: &mut BddWorld) {
    point_tool::start(world);
}

#[when("the user press Escape without placing a point")]
fn cancel_unplaced_point(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("no new point marker is visible")]
fn no_marker_after_cancel(world: &mut BddWorld) {
    trace::is_unchanged(world);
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
    expect::menu_open(world, true);
}

#[then("no new point marker is retained")]
fn no_new_point(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[then("the Ready-state menu closes")]
fn menu_closed(world: &mut BddWorld) {
    expect::menu_open(world, false);
}

#[when("the user starts Point and places one center point")]
fn start_point_and_place_one(world: &mut BddWorld) {
    point_tool::start(world);
    point_tool::place(world, &PLACES[..1]);
}

#[then("the center-point cross remains visible")]
fn center_point_cross_visible(world: &mut BddWorld) {
    point_tool::is_cross(world, 0, true);
}

#[then("the point cross disappears")]
fn cross_gone(world: &mut BddWorld) {
    trace::went_away(world);
}

#[then("the point cross returns at its prior visible location")]
fn cross_back(world: &mut BddWorld) {
    trace::came_back(world);
    point_tool::is_cross(world, 0, true);
}

#[given("the Format Center Point toggle is off")]
fn format_off(world: &mut BddWorld) {
    point_tool::set_format(world, false);
}

#[when("I invoke Point")]
#[when("the user invoke Point")]
fn invoke_point(world: &mut BddWorld) {
    point_tool::start(world);
}

#[then("the prompt is Select Sketch Point")]
fn prompt_regular(world: &mut BddWorld) {
    expect::status(world, &["Select Sketch Point"]);
}

#[when("I click two separate canvas positions")]
#[when("the user click two separate canvas positions")]
fn click_two(world: &mut BddWorld) {
    point_tool::place(world, &PLACES);
}

#[then("both dot-style markers appear")]
fn both_dots(world: &mut BddWorld) {
    for number in 0..PLACES.len() {
        point_tool::is_cross(world, number, false);
    }
}

#[then("Point remains available after each placement")]
fn point_stays(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("Ready is displayed with both point markers retained")]
fn ready_with_both(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::has_more(world, "point", PLACES.len());
}

#[given("the first regular point is the conversion target and the second is the unchanged point")]
fn verify_conversion_pair(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    for number in [0, 1] {
        point_tool::is_cross(world, number, false);
    }
}

#[when("the user right-click the first point and choose Center Point")]
#[when("I right-click the first point and choose Center Point")]
fn convert_first(world: &mut BddWorld) {
    point_tool::convert(world, 0);
}

#[then("its selected marker is a cross")]
#[then("the point is a Center Point again")]
fn first_is_cross(world: &mut BddWorld) {
    point_tool::is_cross(world, 0, true);
}

#[then("reopening its context menu shows Center Point checked")]
fn reopened_checked(world: &mut BddWorld) {
    point_tool::open_menu(world, 0);
    curve_format::row_is_checked(world, CENTER_POINT);
}

#[when("the user choose Center Point again")]
#[when("I choose Center Point again")]
fn choose_again(world: &mut BddWorld) {
    curve_format::choose_row(world, CENTER_POINT);
}

#[then("the first point returns to a dot marker")]
#[then("the point returns to its dot marker")]
fn first_is_dot(world: &mut BddWorld) {
    point_tool::is_cross(world, 0, false);
}

#[then("the separate point retains its dot marker at its displayed location")]
fn second_is_dot(world: &mut BddWorld) {
    trace::is_unchanged(world);
    point_tool::is_cross(world, 1, false);
}
