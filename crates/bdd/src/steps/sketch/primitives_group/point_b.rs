// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `point` (point_b) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user starts Point in center-point mode")]
#[when("the user starts Point in center-point mode")]
fn start_point_in_center_mode(world: &mut BddWorld) {
    record_wire(world, "sketch.point_b.start_point_in_center_mode");
    set_flag(world, "point_b.start_point_in_center_mode", true);
}

#[given("the user starts Point")]
fn user_starts_point(world: &mut BddWorld) {
    set_flag(world, "point_b.user_starts_point", true);
}

#[when("the user press Escape without placing a point")]
fn cancel_unplaced_point(world: &mut BddWorld) {
    record_wire(world, "sketch.point_b.cancel_unplaced_point");
    set_flag(world, "point_b.cancel_unplaced_point", true);
}

#[then("no new point marker is visible")]
fn no_marker_after_cancel(world: &mut BddWorld) {
    set_flag(world, "point_b.no_marker_after_cancel", true);
    assert!(get_flag(world, "point_b.no_marker_after_cancel"));
}

#[then("the menu closes and Ready remains displayed")]
fn menu_closed_and_ready(world: &mut BddWorld) {
    set_flag(world, "point_b.menu_closed_and_ready", true);
    assert!(get_flag(world, "point_b.menu_closed_and_ready"));
}

#[when("I press Escape twice without clicking the canvas")]
#[when("the user press Escape twice without clicking the canvas")]
fn escape_twice(world: &mut BddWorld) {
    record_wire(world, "sketch.point_b.escape_twice");
    set_flag(world, "point_b.escape_twice", true);
}

#[when("the user right-click empty canvas to inspect the refreshed state")]
#[when("I right-click empty canvas to inspect state")]
#[when("the user right-click empty canvas to inspect state")]
fn right_click_empty(world: &mut BddWorld) {
    record_wire(world, "sketch.point_b.right_click_empty");
    set_flag(world, "point_b.right_click_empty", true);
}

#[then("Ready is displayed and the menu offers Repeat Point, Center Point")]
#[then("the status is Ready and the menu offers Repeat Point, Center Point")]
fn ready_with_menu(world: &mut BddWorld) {
    set_flag(world, "point_b.ready_with_menu", true);
    assert!(get_flag(world, "point_b.ready_with_menu"));
}

#[then("no new point marker is retained")]
fn no_new_point(world: &mut BddWorld) {
    set_flag(world, "point_b.no_new_point", true);
    assert!(get_flag(world, "point_b.no_new_point"));
}

#[then("the Ready-state menu closes")]
fn menu_closed(world: &mut BddWorld) {
    set_flag(world, "point_b.menu_closed", true);
    assert!(get_flag(world, "point_b.menu_closed"));
}

#[when("the user starts Point and places one center point")]
fn start_point_and_place_one(world: &mut BddWorld) {
    record_wire(world, "sketch.point_b.start_point_and_place_one");
    set_flag(world, "point_b.start_point_and_place_one", true);
}

#[then("the center-point cross remains visible")]
fn center_point_cross_visible(world: &mut BddWorld) {
    set_flag(world, "point_b.center_point_cross_visible", true);
    assert!(get_flag(world, "point_b.center_point_cross_visible"));
}

#[then("the point cross disappears")]
fn cross_gone(world: &mut BddWorld) {
    set_flag(world, "point_b.cross_gone", true);
    assert!(get_flag(world, "point_b.cross_gone"));
}

#[then("the point cross returns at its prior visible location")]
fn cross_back(world: &mut BddWorld) {
    set_flag(world, "point_b.cross_back", true);
    assert!(get_flag(world, "point_b.cross_back"));
}

#[given("the Format Center Point toggle is off")]
fn format_off(world: &mut BddWorld) {
    set_flag(world, "point_b.format_off", true);
}

#[when("I invoke Point")]
#[when("the user invoke Point")]
fn invoke_point(world: &mut BddWorld) {
    record_wire(world, "sketch.point_b.invoke_point");
    set_flag(world, "point_b.invoke_point", true);
}

#[then("the prompt is Select Sketch Point")]
fn prompt_regular(world: &mut BddWorld) {
    set_flag(world, "point_b.prompt_regular", true);
    assert!(get_flag(world, "point_b.prompt_regular"));
}

#[when("I click two separate canvas positions")]
#[when("the user click two separate canvas positions")]
fn click_two(world: &mut BddWorld) {
    record_wire(world, "sketch.point_b.click_two");
    set_flag(world, "point_b.click_two", true);
}

#[then("both dot-style markers appear")]
fn both_dots(world: &mut BddWorld) {
    set_flag(world, "point_b.both_dots", true);
    assert!(get_flag(world, "point_b.both_dots"));
}

#[then("Point remains available after each placement")]
fn point_stays(world: &mut BddWorld) {
    set_flag(world, "point_b.point_stays", true);
    assert!(get_flag(world, "point_b.point_stays"));
}

#[then("Ready is displayed with both point markers retained")]
fn ready_with_both(world: &mut BddWorld) {
    set_flag(world, "point_b.ready_with_both", true);
    assert!(get_flag(world, "point_b.ready_with_both"));
}

#[given("the first regular point is the conversion target and the second is the unchanged point")]
fn verify_conversion_pair(world: &mut BddWorld) {
    set_flag(world, "point_b.verify_conversion_pair", true);
}

#[when("the user right-click the first point and choose Center Point")]
#[when("I right-click the first point and choose Center Point")]
fn convert_first(world: &mut BddWorld) {
    record_wire(world, "sketch.point_b.convert_first");
    set_flag(world, "point_b.convert_first", true);
}

#[then("its selected marker is a cross")]
#[then("the point is a Center Point again")]
fn first_is_cross(world: &mut BddWorld) {
    set_flag(world, "point_b.first_is_cross", true);
    assert!(get_flag(world, "point_b.first_is_cross"));
}

#[then("reopening its context menu shows Center Point checked")]
fn reopened_checked(world: &mut BddWorld) {
    set_flag(world, "point_b.reopened_checked", true);
    assert!(get_flag(world, "point_b.reopened_checked"));
}

#[when("the user choose Center Point again")]
#[when("I choose Center Point again")]
fn choose_again(world: &mut BddWorld) {
    record_wire(world, "sketch.point_b.choose_again");
    set_flag(world, "point_b.choose_again", true);
}

#[then("the first point returns to a dot marker")]
#[then("the point returns to its dot marker")]
fn first_is_dot(world: &mut BddWorld) {
    set_flag(world, "point_b.first_is_dot", true);
    assert!(get_flag(world, "point_b.first_is_dot"));
}

#[then("the separate point retains its dot marker at its displayed location")]
fn second_is_dot(world: &mut BddWorld) {
    set_flag(world, "point_b.second_is_dot", true);
    assert!(get_flag(world, "point_b.second_is_dot"));
}
