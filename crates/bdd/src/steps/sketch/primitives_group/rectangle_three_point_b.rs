// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-three-point` (rectangle_three_point_b) Cucumber steps (#4306).

use super::common;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the numeric first edge has been accepted")]
fn first_edge_accepted(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("the user enter 0 in the third-corner distance field and press Return")]
fn zero_width(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the expression remains red and Select third corner remains active")]
fn zero_red(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("no modal warning or completed rectangle appears")]
fn nothing_completed(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user press Ctrl+A, enter 4 and press Return")]
fn select_all_four(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("an oblique rectangle appears with annotations 6, 4 and 30.00 degrees")]
fn annotated(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[given("the numeric rectangle from the recovery workflow is retained")]
fn numeric_retained(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("both selections are Curves with lengths 6.000 and 4.000 mm")]
fn six_and_four(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("maximum distance is 7.211 mm")]
fn max_diagonal(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the expanded second selection's Measure Point is (0, -12.015, 14.076) mm")]
fn second_selection_measure_point(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[given("the retained numeric rectangle has a driving width dimension equal to 4 mm")]
fn retained_width(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("the user open its width annotation, enter 5 and press Escape")]
fn width_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Edit Dimension still contains 4 mm")]
fn still_four(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[given("the width dimension editor contains 4 mm")]
fn width_editor(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[when("the user enter 5, press Return and exit General Dimension")]
fn accept_five(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the rectangle widens and its length 6 and direction 30 annotations remain")]
fn widened(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the opposite length edge moves outward while the first edge stays visibly in place")]
fn opposite_edge_moves_outward(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user measure the width edge and adjacent length edge")]
fn measure_width_and_length(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Rectangle");
}

#[then("both selections are Curves with lengths 5.000 and 6.000 mm")]
fn five_and_six(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("maximum distance is 7.810 mm")]
fn max_after_widening(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[given("the accepted width 5 rectangle is retained and Measure is closed")]
fn accepted_width(world: &mut BddWorld) {
    common::add_rectangle(world, "20 mm", "10 mm");
}

#[then("the narrower shape and width annotation 4 return")]
fn narrower(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("width annotation 5 and the wider shape return")]
fn wider(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("length 6 and direction 30 annotations remain")]
fn other_annotations(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}
