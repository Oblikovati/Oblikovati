// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-center-point` (circle_center_point_d) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the visible dimension and extent return to 8 mm")]
fn back_to_eight(_world: &mut BddWorld) {
    expect::not_implemented("the visible dimension and extent return to 8 mm");
}

#[when("I undo once more")]
#[when("the user undo once more")]
fn undo_once_more(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the 6 mm baseline is restored with the surrounding midpoint line retained")]
fn baseline_restored(_world: &mut BddWorld) {
    expect::not_implemented(
        "the 6 mm baseline is restored with the surrounding midpoint line retained",
    );
}

#[when("I select Center Point Circle, click a center, then a distinct circumference point")]
#[when("the user select Center Point Circle, click a center, then a distinct circumference point")]
fn pointer_circle(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[then("one circle has the selected center and passes through the circumference point")]
fn circle_through(_world: &mut BddWorld) {
    expect::not_implemented(
        "one circle has the selected center and passes through the circumference point",
    );
}

#[then("the command returns to Select center of circle")]
fn asks_for_center(world: &mut BddWorld) {
    expect::status(world, &["Select center of circle"]);
}

#[when("I select Center Point Circle from the dropdown")]
#[when("the user select Center Point Circle from the dropdown")]
fn from_dropdown(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("I select a center")]
#[when("the user select a center")]
fn select_center(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[then("the prompt requests a point on the circle")]
fn asks_for_point(_world: &mut BddWorld) {
    expect::not_implemented("the prompt requests a point on the circle");
}

#[then("the MCAD Software returns to Ready without a new circle")]
fn ready_without_circle(_world: &mut BddWorld) {
    expect::not_implemented("the MCAD Software returns to Ready without a new circle");
}

#[when("I invoke Center Point Circle")]
#[when("the user invoke Center Point Circle")]
fn invoke_circle(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Circle");
}

#[when("I select a center and a distinct circumference point")]
#[when("the user select a center and a distinct circumference point")]
fn center_and_edge(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[then("a circle appears and the command requests another center")]
fn circle_and_next(_world: &mut BddWorld) {
    expect::not_implemented("a circle appears and the command requests another center");
}

#[then("the circle is retained")]
fn circle_retained(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 1);
}

#[then("the circle returns")]
fn circle_retained_2(_world: &mut BddWorld) {
    expect::not_implemented("the circle returns");
}

#[when("the user undo")]
#[when("the user presses Undo")]
fn undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the circle is removed")]
fn circle_removed(_world: &mut BddWorld) {
    expect::not_implemented("the circle is removed");
}

#[given("the upper-right center-point circle has been restored by redo")]
fn restored_upper_circle(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("I open Measure and select its circumference")]
#[when("the user open Measure and select its circumference")]
fn measure_circumference(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[then("Measure displays diameter 8.375 mm and radius 4.187 mm")]
fn upper_size(world: &mut BddWorld) {
    expect::text_shown(world, &["diameter", "8.375 mm", "radius", "4.187 mm"]);
}

#[then("length 26.310 mm and angle 360.00 degrees")]
fn upper_length(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "26.310 mm", "angle", "360.00"]);
}

#[then("center X 0.000 mm, Y 27.574 mm, Z -85.283 mm")]
fn upper_center(_world: &mut BddWorld) {
    expect::not_implemented("center X 0.000 mm, Y 27.574 mm, Z -85.283 mm");
}

#[when("the user click the same position for its circumference")]
#[when("the user click the same screen position for its circumference")]
fn same_position(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("Select point on circle remains active")]
fn still_asking(_world: &mut BddWorld) {
    expect::not_implemented("Select point on circle remains active");
}

#[then("the displayed radius is 0.000 mm")]
fn zero_shown(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "0.000 mm"]);
}

#[then("no error dialog or new circle appears")]
fn nothing_appears(_world: &mut BddWorld) {
    expect::not_implemented("no error dialog or new circle appears");
}

#[then("the MCAD Software returns to Ready")]
fn back_to_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[when("Center Point Circle is invoked and a free center is selected")]
fn invoked_with_center(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}
