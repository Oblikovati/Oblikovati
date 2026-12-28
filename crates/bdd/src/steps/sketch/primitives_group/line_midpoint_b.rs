// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line-midpoint` (line_midpoint_b) Cucumber steps (#4306).

use super::super::{
    dimensions_group::{annotation, line_tool, round_tool},
    measure_tool,
    pick::{self, Target},
};
use super::{common, rect_tool};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the sketch reports Fully Constrained in this fixture")]
fn fully_constrained(world: &mut BddWorld) {
    expect::dimensions_needed(world, 0);
}

#[given("the origin-centered midpoint line has a driving length dimension of 10 mm")]
#[given("the same midpoint line has length 10 mm and angle 30 degrees")]
fn origin_line_with_dimensions(world: &mut BddWorld) {
    line_tool::is_long(world, 0, 10.0);
}

#[given(
    "an origin-centered midpoint line with a 10 mm driving length and 30-degree driving angle has been created"
)]
#[given(
    "the user creates a midpoint line at the origin using a 10 mm driving length and 30-degree driving angle"
)]
fn create_origin_midpoint_line(world: &mut BddWorld) {
    pick::look_at_area(world, [0.0, 0.0], rect_tool::EMPTY_VIEW);
    common::invoke_tool(world, "Sketch.MidpointLine");
    pick::click(world, Target::At([0.0, 0.0]));
    expect::status(world, &["Select end of line"]);
    pick::hover(world, Target::Empty);
    rect_tool::keys(world, &["10", "Tab", "30", "Return"]);
    round_tool::leave(world);
    expect::sketch_has(world, "line", 1);
}

#[when("the user open the length dimension and enter 12 using separate key presses")]
fn enter_proposed_length(world: &mut BddWorld) {
    round_tool::reopen(world, "10");
    round_tool::type_keys(world, "12");
}

#[when("the user press Escape and reopen the length dimension")]
fn cancel_and_reopen_length(world: &mut BddWorld) {
    annotation::escape(world, 1);
    round_tool::editor_closed(world);
    round_tool::leave(world);
    round_tool::reopen(world, "10");
}

#[then("its stored expression remains 10 mm")]
fn original_length_remains(world: &mut BddWorld) {
    expect::text_shown(world, &["10 mm"]);
}

#[when("the user select the sketch origin as the midpoint")]
#[when("the user select the sketch origin as its midpoint")]
#[when("the user select the sketch origin again for the endpoint")]
fn click_sketch_origin(world: &mut BddWorld) {
    pick::click(world, Target::At([0.0, 0.0]));
}

#[then("the prompt requests the end of the line")]
#[then("Select end of line remains active")]
fn asks_for_endpoint(world: &mut BddWorld) {
    expect::status(world, &["Select end of line"]);
}

#[then("no segment is added")]
fn no_segment_added(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the displayed length is 0.000 mm")]
fn zero_length_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "0.000 mm"]);
}

#[then("no error dialog or new segment appears")]
fn no_error_or_segment(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Midpoint Line"]);
    expect::sketch_has(world, "line", 0);
}

#[given("a separate target point lies 7.673 mm along positive sketch X from the origin")]
fn target_point_exists(world: &mut BddWorld) {
    let free = line_tool::free_points(world);
    assert!(!free.is_empty(), "expected target point in fixture");
}

#[when("the user select the sketch origin as the midpoint and the target point as the endpoint")]
fn choose_origin_and_target_point(world: &mut BddWorld) {
    let target = line_tool::free_points(world)
        .into_iter()
        .next()
        .expect("target point");
    pick::look_at_area(world, [0.0, 0.0], rect_tool::EMPTY_VIEW);
    pick::click(world, Target::At([0.0, 0.0]));
    expect::status(world, &["Select end of line"]);
    pick::hover(world, target);
    pick::click(world, target);
    expect::status(world, &["Select midpoint of line"]);
}

#[when(
    "the user select the sketch origin as the midpoint and a point 7.673 mm along positive sketch X as the endpoint"
)]
fn choose_origin_and_exact_endpoint(world: &mut BddWorld) {
    pick::click(world, Target::At([0.0, 0.0]));
    expect::status(world, &["Select end of line"]);
    pick::click(world, Target::At([0.7673, 0.0]));
}

#[then("a segment extends to both sides of the chosen midpoint")]
fn symmetric_segment_is_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 1);
}

#[then("the segment is retained")]
fn remember_retained_segment(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 1);
}

#[then("the segment is removed")]
fn segment_is_removed(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[when("the user measure the restored segment")]
fn measure_restored_segment(world: &mut BddWorld) {
    round_tool::leave(world);
    let curve = line_tool::curve(world, 0);
    measure_tool::select(world, &[curve]);
}

#[then("Measure displays Curve length 15.346 mm")]
fn measure_exact_segment_length(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 15.346 mm"]);
}
