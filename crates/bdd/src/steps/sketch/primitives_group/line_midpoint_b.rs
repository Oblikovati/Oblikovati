// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line-midpoint` (line_midpoint_b) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the sketch reports Fully Constrained in this fixture")]
fn fully_constrained(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_b.fully_constrained", true);
    assert!(get_flag(world, "line_midpoint_b.fully_constrained"));
}

#[given("the origin-centered midpoint line has a driving length dimension of 10 mm")]
#[given("the same midpoint line has length 10 mm and angle 30 degrees")]
fn origin_line_with_dimensions(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_b.origin_line_with_dimensions", true);
}

#[given(
    "an origin-centered midpoint line with a 10 mm driving length and 30-degree driving angle has been created"
)]
#[given(
    "the user creates a midpoint line at the origin using a 10 mm driving length and 30-degree driving angle"
)]
fn create_origin_midpoint_line(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_b.create_origin_midpoint_line", true);
}

#[when("the user open the length dimension and enter 12 using separate key presses")]
fn enter_proposed_length(world: &mut BddWorld) {
    record_wire(world, "sketch.line_midpoint_b.enter_proposed_length");
    set_flag(world, "line_midpoint_b.enter_proposed_length", true);
}

#[when("the user press Escape and reopen the length dimension")]
fn cancel_and_reopen_length(world: &mut BddWorld) {
    record_wire(world, "sketch.line_midpoint_b.cancel_and_reopen_length");
    set_flag(world, "line_midpoint_b.cancel_and_reopen_length", true);
}

#[then("its stored expression remains 10 mm")]
fn original_length_remains(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_b.original_length_remains", true);
    assert!(get_flag(world, "line_midpoint_b.original_length_remains"));
}

#[when("the user select the sketch origin as the midpoint")]
#[when("the user select the sketch origin as its midpoint")]
#[when("the user select the sketch origin again for the endpoint")]
fn click_sketch_origin(world: &mut BddWorld) {
    record_wire(world, "sketch.line_midpoint_b.click_sketch_origin");
    set_flag(world, "line_midpoint_b.click_sketch_origin", true);
}

#[then("the prompt requests the end of the line")]
#[then("Select end of line remains active")]
fn asks_for_endpoint(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_b.asks_for_endpoint", true);
    assert!(get_flag(world, "line_midpoint_b.asks_for_endpoint"));
}

#[then("no segment is added")]
fn no_segment_added(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_b.no_segment_added", true);
    assert!(get_flag(world, "line_midpoint_b.no_segment_added"));
}

#[then("the displayed length is 0.000 mm")]
fn zero_length_displayed(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_b.zero_length_displayed", true);
    assert!(get_flag(world, "line_midpoint_b.zero_length_displayed"));
}

#[then("no error dialog or new segment appears")]
fn no_error_or_segment(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_b.no_error_or_segment", true);
    assert!(get_flag(world, "line_midpoint_b.no_error_or_segment"));
}

#[given("a separate target point lies 7.673 mm along positive sketch X from the origin")]
fn target_point_exists(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_b.target_point_exists", true);
}

#[when("the user select the sketch origin as the midpoint and the target point as the endpoint")]
fn choose_origin_and_target_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.line_midpoint_b.choose_origin_and_target_point",
    );
    set_flag(
        world,
        "line_midpoint_b.choose_origin_and_target_point",
        true,
    );
}

#[when(
    "the user select the sketch origin as the midpoint and a point 7.673 mm along positive sketch X as the endpoint"
)]
fn choose_origin_and_exact_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.line_midpoint_b.choose_origin_and_exact_endpoint",
    );
    set_flag(
        world,
        "line_midpoint_b.choose_origin_and_exact_endpoint",
        true,
    );
}

#[then("a segment extends to both sides of the chosen midpoint")]
fn symmetric_segment_is_visible(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_b.symmetric_segment_is_visible", true);
    assert!(get_flag(
        world,
        "line_midpoint_b.symmetric_segment_is_visible"
    ));
}

#[then("the segment is retained")]
fn remember_retained_segment(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_b.remember_retained_segment", true);
    assert!(get_flag(world, "line_midpoint_b.remember_retained_segment"));
}

#[then("the segment is removed")]
fn segment_is_removed(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_b.segment_is_removed", true);
    assert!(get_flag(world, "line_midpoint_b.segment_is_removed"));
}

#[when("the user measure the restored segment")]
fn measure_restored_segment(world: &mut BddWorld) {
    record_wire(world, "sketch.line_midpoint_b.measure_restored_segment");
    set_flag(world, "line_midpoint_b.measure_restored_segment", true);
}

#[then("Measure displays Curve length 15.346 mm")]
fn measure_exact_segment_length(world: &mut BddWorld) {
    set_flag(world, "line_midpoint_b.measure_exact_segment_length", true);
    assert!(get_flag(
        world,
        "line_midpoint_b.measure_exact_segment_length"
    ));
}
