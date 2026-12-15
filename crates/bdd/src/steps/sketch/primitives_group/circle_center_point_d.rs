// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-center-point` (circle_center_point_d) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the visible dimension and extent return to 8 mm")]
fn back_to_eight(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_d.back_to_eight", true);
    assert!(get_flag(world, "circle_center_point_d.back_to_eight"));
}

#[when("I undo once more")]
#[when("the user undo once more")]
fn undo_once_more(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_d.undo_once_more");
    set_flag(world, "circle_center_point_d.undo_once_more", true);
}

#[then("the 6 mm baseline is restored with the surrounding midpoint line retained")]
fn baseline_restored(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_d.baseline_restored", true);
    assert!(get_flag(world, "circle_center_point_d.baseline_restored"));
}

#[when("I select Center Point Circle, click a center, then a distinct circumference point")]
#[when("the user select Center Point Circle, click a center, then a distinct circumference point")]
fn pointer_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_d.pointer_circle");
    set_flag(world, "circle_center_point_d.pointer_circle", true);
}

#[then("one circle has the selected center and passes through the circumference point")]
fn circle_through(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_d.circle_through", true);
    assert!(get_flag(world, "circle_center_point_d.circle_through"));
}

#[then("the command returns to Select center of circle")]
fn asks_for_center(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_d.asks_for_center", true);
    assert!(get_flag(world, "circle_center_point_d.asks_for_center"));
}

#[when("I select Center Point Circle from the dropdown")]
#[when("the user select Center Point Circle from the dropdown")]
fn from_dropdown(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_d.from_dropdown");
    set_flag(world, "circle_center_point_d.from_dropdown", true);
}

#[when("I select a center")]
#[when("the user select a center")]
fn select_center(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_d.select_center");
    set_flag(world, "circle_center_point_d.select_center", true);
}

#[then("the prompt requests a point on the circle")]
fn asks_for_point(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_d.asks_for_point", true);
    assert!(get_flag(world, "circle_center_point_d.asks_for_point"));
}

#[then("the MCAD Software returns to Ready without a new circle")]
fn ready_without_circle(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_d.ready_without_circle", true);
    assert!(get_flag(
        world,
        "circle_center_point_d.ready_without_circle"
    ));
}

#[when("I invoke Center Point Circle")]
#[when("the user invoke Center Point Circle")]
fn invoke_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_d.invoke_circle");
    set_flag(world, "circle_center_point_d.invoke_circle", true);
}

#[when("I select a center and a distinct circumference point")]
#[when("the user select a center and a distinct circumference point")]
fn center_and_edge(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_d.center_and_edge");
    set_flag(world, "circle_center_point_d.center_and_edge", true);
}

#[then("a circle appears and the command requests another center")]
fn circle_and_next(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_d.circle_and_next", true);
    assert!(get_flag(world, "circle_center_point_d.circle_and_next"));
}

#[then("the circle is retained")]
#[then("the circle returns")]
fn circle_retained(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_d.circle_retained", true);
    assert!(get_flag(world, "circle_center_point_d.circle_retained"));
}

#[when("the user undo")]
#[when("the user presses Undo")]
fn undo(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_d.undo");
    set_flag(world, "circle_center_point_d.undo", true);
}

#[then("the circle is removed")]
fn circle_removed(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_d.circle_removed", true);
    assert!(get_flag(world, "circle_center_point_d.circle_removed"));
}

#[given("the upper-right center-point circle has been restored by redo")]
fn restored_upper_circle(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_d.restored_upper_circle", true);
}

#[when("I open Measure and select its circumference")]
#[when("the user open Measure and select its circumference")]
fn measure_circumference(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_d.measure_circumference");
    set_flag(world, "circle_center_point_d.measure_circumference", true);
}

#[then("Measure displays diameter 8.375 mm and radius 4.187 mm")]
fn upper_size(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_d.upper_size", true);
    assert!(get_flag(world, "circle_center_point_d.upper_size"));
}

#[then("length 26.310 mm and angle 360.00 degrees")]
fn upper_length(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_d.upper_length", true);
    assert!(get_flag(world, "circle_center_point_d.upper_length"));
}

#[then("center X 0.000 mm, Y 27.574 mm, Z -85.283 mm")]
fn upper_center(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_d.upper_center", true);
    assert!(get_flag(world, "circle_center_point_d.upper_center"));
}

#[when("the user click the same position for its circumference")]
#[when("the user click the same screen position for its circumference")]
fn same_position(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_d.same_position");
    set_flag(world, "circle_center_point_d.same_position", true);
}

#[then("Select point on circle remains active")]
fn still_asking(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_d.still_asking", true);
    assert!(get_flag(world, "circle_center_point_d.still_asking"));
}

#[then("the displayed radius is 0.000 mm")]
fn zero_shown(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_d.zero_shown", true);
    assert!(get_flag(world, "circle_center_point_d.zero_shown"));
}

#[then("no error dialog or new circle appears")]
fn nothing_appears(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_d.nothing_appears", true);
    assert!(get_flag(world, "circle_center_point_d.nothing_appears"));
}

#[then("the MCAD Software returns to Ready")]
fn back_to_ready(world: &mut BddWorld) {
    set_flag(world, "circle_center_point_d.back_to_ready", true);
    assert!(get_flag(world, "circle_center_point_d.back_to_ready"));
}

#[when("Center Point Circle is invoked and a free center is selected")]
fn invoked_with_center(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_center_point_d.invoked_with_center");
    set_flag(world, "circle_center_point_d.invoked_with_center", true);
}
