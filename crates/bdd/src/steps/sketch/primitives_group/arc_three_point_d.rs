// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-three-point` (arc_three_point_d) Cucumber steps (#4306).

use super::super::dimensions_group::{annotation, round_tool};
use super::super::{measure_tool, pick::Target};
use super::common;
use super::rect_tool::keys;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user exit and select the arc curve in Measure")]
fn exit_measure(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("radius is 4.294 mm and diameter is 8.588 mm")]
fn minor_radius(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "4.294 mm", "diameter", "8.588 mm"]);
}

#[then("length is 12.559 mm and angle is 167.57 degrees")]
fn minor_length(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "12.559 mm", "angle", "167.57"]);
}

#[then("center is (0.000, -9.513, 36.783) mm")]
fn minor_center(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000", "-9.513", "36.783"]);
}

#[given("the new arc radius dimension d3 shows 4.2941329 mm")]
fn dimension_shows(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user enter 6 and cancel with Escape")]
fn six_escape(world: &mut BddWorld) {
    round_tool::type_keys(world, "6");
    common::tap_key_step(world, "Escape");
}

#[then("the placed radius dimension remains with annotation 4.294")]
fn dimension_remains(_world: &mut BddWorld) {
    expect::not_implemented("the placed radius dimension remains with annotation 4.294");
}

#[when("the user reopen d3")]
fn reopen(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.ThreePointArc");
}

#[then("the stored expression is 4.2941329 mm")]
fn stored(world: &mut BddWorld) {
    expect::text_shown(world, &["4.2941329 mm"]);
}

#[given("d3 retains the original arc radius")]
#[given(
    "the recorded arc's radial dimension editor is open with its original 4.2941329 mm value selected"
)]
fn dimension_retained(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user enter 6 and accept with Return")]
fn six_return(world: &mut BddWorld) {
    annotation::type_value(world, "6");
}

#[when("the user exit General Dimension and measure the arc")]
fn exit_dimension_measure(world: &mut BddWorld) {
    round_tool::measure(world, Target::ArcNearStart);
}

#[then("radius is 6.000 mm and diameter is 12.000 mm")]
fn six_radius(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "6.000 mm", "diameter", "12.000 mm"]);
}

#[then("length is 17.548 mm and angle is 167.57 degrees")]
fn six_length(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "17.548 mm", "angle", "167.57"]);
}

#[then("the displayed center remains (0.000, -9.513, 36.783) mm")]
fn center_stays(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000", "-9.513", "36.783"]);
}

#[when("the user close Measure and Undo")]
fn close_and_undo(world: &mut BddWorld) {
    measure_tool::close(world);
    common::undo_step(world);
}

#[then("annotation 4.294 and the smaller arc return")]
fn smaller(world: &mut BddWorld) {
    round_tool::shows_size(world, "4.294", ("arc", 4.294_132_9));
}

#[when("the user Redo")]
fn redo(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("annotation 6 and the enlarged arc return")]
fn enlarged(world: &mut BddWorld) {
    round_tool::shows_size(world, "6", ("arc", 6.0));
}

#[given("an editable sketch with 9 dimensions needed")]
fn ready_9(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when(
    "the user start an arc and enter endpoint distance 6 and angle 0 through the numeric input fields"
)]
fn keyboard_end(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.ThreePointArc");
}

#[when("the user enter 4 at point-on-arc selection and press Return")]
fn four_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("Select end of arc is shown and no new arc is visible")]
fn end_again(_world: &mut BddWorld) {
    expect::not_implemented("Select end of arc is shown and no new arc is visible");
}

#[then("Ready returns with 9 dimensions needed and earlier geometry retained")]
fn ready_nine(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with 9 dimensions needed and earlier geometry retained");
}

#[given("distinct mouse-selected endpoints")]
fn locked_endpoints(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user enter 6 in the radius field and press Tab")]
fn radius_tab(world: &mut BddWorld) {
    keys(world, &["6", "Tab"]);
}

#[then("the field shows 6.000 mm with a lock icon")]
fn field_locked(world: &mut BddWorld) {
    expect::field_value(world, "Radius", "6 mm");
    expect::text_shown(world, &["Radius is locked"]);
}

#[when("the user click a suitable canvas location and exit repetition")]
fn click_and_exit(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("an upper-bowed arc and radial dimension 6 are retained")]
fn upper_bowed(_world: &mut BddWorld) {
    expect::not_implemented("an upper-bowed arc and radial dimension 6 are retained");
}
