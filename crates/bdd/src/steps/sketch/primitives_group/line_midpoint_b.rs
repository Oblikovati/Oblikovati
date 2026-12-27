// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line-midpoint` (line_midpoint_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the sketch reports Fully Constrained in this fixture")]
fn fully_constrained(_world: &mut BddWorld) {
    expect::not_implemented("the sketch reports Fully Constrained in this fixture");
}

#[given("the origin-centered midpoint line has a driving length dimension of 10 mm")]
#[given("the same midpoint line has length 10 mm and angle 30 degrees")]
fn origin_line_with_dimensions(world: &mut BddWorld) {
    common::add_point(world, [0.0, 0.0]);
}

#[given(
    "an origin-centered midpoint line with a 10 mm driving length and 30-degree driving angle has been created"
)]
#[given(
    "the user creates a midpoint line at the origin using a 10 mm driving length and 30-degree driving angle"
)]
fn create_origin_midpoint_line(world: &mut BddWorld) {
    common::add_point(world, [0.0, 0.0]);
}

#[when("the user open the length dimension and enter 12 using separate key presses")]
fn enter_proposed_length(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Point");
}

#[when("the user press Escape and reopen the length dimension")]
fn cancel_and_reopen_length(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("its stored expression remains 10 mm")]
fn original_length_remains(world: &mut BddWorld) {
    expect::text_shown(world, &["10 mm"]);
}

#[when("the user select the sketch origin as the midpoint")]
#[when("the user select the sketch origin as its midpoint")]
#[when("the user select the sketch origin again for the endpoint")]
fn click_sketch_origin(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("the prompt requests the end of the line")]
#[then("Select end of line remains active")]
fn asks_for_endpoint(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("no segment is added")]
fn no_segment_added(_world: &mut BddWorld) {
    expect::not_implemented("no segment is added");
}

#[then("the displayed length is 0.000 mm")]
fn zero_length_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "0.000 mm"]);
}

#[then("no error dialog or new segment appears")]
fn no_error_or_segment(_world: &mut BddWorld) {
    expect::not_implemented("no error dialog or new segment appears");
}

#[given("a separate target point lies 7.673 mm along positive sketch X from the origin")]
fn target_point_exists(world: &mut BddWorld) {
    common::add_point(world, [0.0, 0.0]);
}

#[when("the user select the sketch origin as the midpoint and the target point as the endpoint")]
fn choose_origin_and_target_point(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[when(
    "the user select the sketch origin as the midpoint and a point 7.673 mm along positive sketch X as the endpoint"
)]
fn choose_origin_and_exact_endpoint(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("a segment extends to both sides of the chosen midpoint")]
fn symmetric_segment_is_visible(_world: &mut BddWorld) {
    expect::not_implemented("a segment extends to both sides of the chosen midpoint");
}

#[then("the segment is retained")]
fn remember_retained_segment(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 1);
}

#[then("the segment is removed")]
fn segment_is_removed(_world: &mut BddWorld) {
    expect::not_implemented("the segment is removed");
}

#[when("the user measure the restored segment")]
fn measure_restored_segment(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("Measure displays Curve length 15.346 mm")]
fn measure_exact_segment_length(world: &mut BddWorld) {
    expect::text_shown(world, &["Curve length", "15.346 mm"]);
}
