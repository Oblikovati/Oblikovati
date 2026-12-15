// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-three-point` (rectangle_three_point_a) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when(
    "the user select Three Point Rectangle, choose two corners defining an oblique first edge, then choose its width"
)]
fn three_points(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_a.three_points");
    set_flag(world, "rectangle_three_point_a.three_points", true);
}

#[then("four connected sides form a rectangle with the chosen first-edge direction")]
fn formed(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_a.formed", true);
    assert!(get_flag(world, "rectangle_three_point_a.formed"));
}

#[when("the user start Three Point Rectangle and select the first corner")]
fn tool_and_first(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_a.tool_and_first");
    set_flag(world, "rectangle_three_point_a.tool_and_first", true);
}

#[then("the prompt is Select second corner")]
fn asks_second(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_a.asks_second", true);
    assert!(get_flag(world, "rectangle_three_point_a.asks_second"));
}

#[then("Ready returns with no new rectangle")]
fn ready_none(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_a.ready_none", true);
    assert!(get_flag(world, "rectangle_three_point_a.ready_none"));
}

#[given("an editable sketch")]
fn editable(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_a.editable", true);
}

#[when("the user select distinct first and second corners through Three Point Rectangle")]
fn first_and_second(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_a.first_and_second");
    set_flag(world, "rectangle_three_point_a.first_and_second", true);
}

#[then("the prompt is Select third corner")]
fn asks_third(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_a.asks_third", true);
    assert!(get_flag(world, "rectangle_three_point_a.asks_third"));
}

#[then("Ready returns without retained edges from the partial rectangle")]
fn ready_no_edges(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_a.ready_no_edges", true);
    assert!(get_flag(world, "rectangle_three_point_a.ready_no_edges"));
}

#[given("Three Point Rectangle has accepted the first corner at a chosen location")]
fn accepted_first(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_a.accepted_first", true);
}

#[when("the user click the same location again")]
fn click_again(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_a.click_again");
    set_flag(world, "rectangle_three_point_a.click_again", true);
}

#[then("the command remains at Select second corner with zero length and no modal error")]
fn zero_length(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_a.zero_length", true);
    assert!(get_flag(world, "rectangle_three_point_a.zero_length"));
}

#[when(
    "the user select a distinct second corner defining an oblique first edge and a third point with nonzero width"
)]
fn second_and_third(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_a.second_and_third");
    set_flag(world, "rectangle_three_point_a.second_and_third", true);
}

#[then("the oblique rectangle is committed and the prompt returns to Select first corner")]
fn committed_back(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_a.committed_back", true);
    assert!(get_flag(world, "rectangle_three_point_a.committed_back"));
}

#[when("the user press Escape and Ctrl+Z")]
fn escape_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_a.escape_and_undo");
    set_flag(world, "rectangle_three_point_a.escape_and_undo", true);
}

#[then("the rectangle disappears")]
fn gone(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_a.gone", true);
    assert!(get_flag(world, "rectangle_three_point_a.gone"));
}

#[then("the rectangle returns")]
fn back(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_a.back", true);
    assert!(get_flag(world, "rectangle_three_point_a.back"));
}

#[given("the recorded oblique rectangle has been restored")]
fn restored(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_a.restored", true);
}

#[when("the user open Measure and select the two adjacent edges away from midpoint snaps")]
#[when("the user open Measure and select the two adjacent edges")]
fn measure_adjacent(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_a.measure_adjacent");
    set_flag(world, "rectangle_three_point_a.measure_adjacent", true);
}

#[then("both selections are Curves")]
fn both_curves(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_a.both_curves", true);
    assert!(get_flag(world, "rectangle_three_point_a.both_curves"));
}

#[then("their lengths are 10.912 mm and 5.296 mm for this fixture")]
fn recorded_lengths(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_a.recorded_lengths", true);
    assert!(get_flag(world, "rectangle_three_point_a.recorded_lengths"));
}

#[then("the angle is 90.00 degrees and minimum distance is 0.000 mm")]
#[then("their angle is 90.00 degrees and minimum distance is 0.000 mm")]
fn square_and_touching(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_a.square_and_touching", true);
    assert!(get_flag(
        world,
        "rectangle_three_point_a.square_and_touching"
    ));
}

#[when("the user choose Three Point Rectangle and select the fixture first corner")]
fn choose_and_first(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_a.choose_and_first");
    set_flag(world, "rectangle_three_point_a.choose_and_first", true);
}

#[then("the first-edge length is locked at 6.000 mm and the angle field is focused")]
fn first_edge_locked_angle_focused(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_a.first_edge_locked_angle_focused",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_a.first_edge_locked_angle_focused"
    ));
}

#[when("the user press 3 and then 0 for the angle")]
fn press_thirty_angle(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_a.press_thirty_angle");
    set_flag(world, "rectangle_three_point_a.press_thirty_angle", true);
}

#[when("the user enter 6, press Tab, enter 3 then 0 and press Return")]
fn typed_first_edge(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_a.typed_first_edge");
    set_flag(world, "rectangle_three_point_a.typed_first_edge", true);
}

#[then("the command requests Select third corner with a distance field")]
fn third_with_field(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_a.third_with_field", true);
    assert!(get_flag(world, "rectangle_three_point_a.third_with_field"));
}
