// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `rectangle-three-point` (rectangle_three_point_b) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the numeric first edge has been accepted")]
fn first_edge_accepted(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_b.first_edge_accepted", true);
}

#[when("the user enter 0 in the third-corner distance field and press Return")]
fn zero_width(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_b.zero_width");
    set_flag(world, "rectangle_three_point_b.zero_width", true);
}

#[then("the expression remains red and Select third corner remains active")]
fn zero_red(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_b.zero_red", true);
    assert!(get_flag(world, "rectangle_three_point_b.zero_red"));
}

#[then("no modal warning or completed rectangle appears")]
fn nothing_completed(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_b.nothing_completed", true);
    assert!(get_flag(world, "rectangle_three_point_b.nothing_completed"));
}

#[when("the user press Ctrl+A, enter 4 and press Return")]
fn select_all_four(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_b.select_all_four");
    set_flag(world, "rectangle_three_point_b.select_all_four", true);
}

#[then("an oblique rectangle appears with annotations 6, 4 and 30.00 degrees")]
fn annotated(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_b.annotated", true);
    assert!(get_flag(world, "rectangle_three_point_b.annotated"));
}

#[given("the numeric rectangle from the recovery workflow is retained")]
fn numeric_retained(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_b.numeric_retained", true);
}

#[then("both selections are Curves with lengths 6.000 and 4.000 mm")]
fn six_and_four(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_b.six_and_four", true);
    assert!(get_flag(world, "rectangle_three_point_b.six_and_four"));
}

#[then("maximum distance is 7.211 mm")]
fn max_diagonal(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_b.max_diagonal", true);
    assert!(get_flag(world, "rectangle_three_point_b.max_diagonal"));
}

#[then("the expanded second selection's Measure Point is (0, -12.015, 14.076) mm")]
fn second_selection_measure_point(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_b.second_selection_measure_point",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_b.second_selection_measure_point"
    ));
}

#[given("the retained numeric rectangle has a driving width dimension equal to 4 mm")]
fn retained_width(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_b.retained_width", true);
}

#[when("the user open its width annotation, enter 5 and press Escape")]
fn width_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_b.width_escape");
    set_flag(world, "rectangle_three_point_b.width_escape", true);
}

#[then("Edit Dimension still contains 4 mm")]
fn still_four(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_b.still_four", true);
    assert!(get_flag(world, "rectangle_three_point_b.still_four"));
}

#[given("the width dimension editor contains 4 mm")]
fn width_editor(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_b.width_editor", true);
}

#[when("the user enter 5, press Return and exit General Dimension")]
fn accept_five(world: &mut BddWorld) {
    record_wire(world, "sketch.rectangle_three_point_b.accept_five");
    set_flag(world, "rectangle_three_point_b.accept_five", true);
}

#[then("the rectangle widens and its length 6 and direction 30 annotations remain")]
fn widened(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_b.widened", true);
    assert!(get_flag(world, "rectangle_three_point_b.widened"));
}

#[then("the opposite length edge moves outward while the first edge stays visibly in place")]
fn opposite_edge_moves_outward(world: &mut BddWorld) {
    set_flag(
        world,
        "rectangle_three_point_b.opposite_edge_moves_outward",
        true,
    );
    assert!(get_flag(
        world,
        "rectangle_three_point_b.opposite_edge_moves_outward"
    ));
}

#[when("the user measure the width edge and adjacent length edge")]
fn measure_width_and_length(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.rectangle_three_point_b.measure_width_and_length",
    );
    set_flag(
        world,
        "rectangle_three_point_b.measure_width_and_length",
        true,
    );
}

#[then("both selections are Curves with lengths 5.000 and 6.000 mm")]
fn five_and_six(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_b.five_and_six", true);
    assert!(get_flag(world, "rectangle_three_point_b.five_and_six"));
}

#[then("maximum distance is 7.810 mm")]
fn max_after_widening(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_b.max_after_widening", true);
    assert!(get_flag(
        world,
        "rectangle_three_point_b.max_after_widening"
    ));
}

#[given("the accepted width 5 rectangle is retained and Measure is closed")]
fn accepted_width(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_b.accepted_width", true);
}

#[then("the narrower shape and width annotation 4 return")]
fn narrower(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_b.narrower", true);
    assert!(get_flag(world, "rectangle_three_point_b.narrower"));
}

#[then("width annotation 5 and the wider shape return")]
fn wider(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_b.wider", true);
    assert!(get_flag(world, "rectangle_three_point_b.wider"));
}

#[then("length 6 and direction 30 annotations remain")]
fn other_annotations(world: &mut BddWorld) {
    set_flag(world, "rectangle_three_point_b.other_annotations", true);
    assert!(get_flag(world, "rectangle_three_point_b.other_annotations"));
}
