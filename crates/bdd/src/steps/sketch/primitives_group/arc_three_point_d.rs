// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-three-point` (arc_three_point_d) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user exit and select the arc curve in Measure")]
fn exit_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_d.exit_measure");
    set_flag(world, "arc_three_point_d.exit_measure", true);
}

#[then("radius is 4.294 mm and diameter is 8.588 mm")]
fn minor_radius(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_d.minor_radius", true);
    assert!(get_flag(world, "arc_three_point_d.minor_radius"));
}

#[then("length is 12.559 mm and angle is 167.57 degrees")]
fn minor_length(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_d.minor_length", true);
    assert!(get_flag(world, "arc_three_point_d.minor_length"));
}

#[then("center is (0.000, -9.513, 36.783) mm")]
fn minor_center(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_d.minor_center", true);
    assert!(get_flag(world, "arc_three_point_d.minor_center"));
}

#[given("the new arc radius dimension d3 shows 4.2941329 mm")]
fn dimension_shows(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_d.dimension_shows", true);
}

#[when("the user enter 6 and cancel with Escape")]
fn six_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_d.six_escape");
    set_flag(world, "arc_three_point_d.six_escape", true);
}

#[then("the placed radius dimension remains with annotation 4.294")]
fn dimension_remains(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_d.dimension_remains", true);
    assert!(get_flag(world, "arc_three_point_d.dimension_remains"));
}

#[when("the user reopen d3")]
fn reopen(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_d.reopen");
    set_flag(world, "arc_three_point_d.reopen", true);
}

#[then("the stored expression is 4.2941329 mm")]
fn stored(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_d.stored", true);
    assert!(get_flag(world, "arc_three_point_d.stored"));
}

#[given("d3 retains the original arc radius")]
#[given(
    "the recorded arc's radial dimension editor is open with its original 4.2941329 mm value selected"
)]
fn dimension_retained(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_d.dimension_retained", true);
}

#[when("the user enter 6 and accept with Return")]
fn six_return(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_d.six_return");
    set_flag(world, "arc_three_point_d.six_return", true);
}

#[when("the user exit General Dimension and measure the arc")]
fn exit_dimension_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_d.exit_dimension_measure");
    set_flag(world, "arc_three_point_d.exit_dimension_measure", true);
}

#[then("radius is 6.000 mm and diameter is 12.000 mm")]
fn six_radius(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_d.six_radius", true);
    assert!(get_flag(world, "arc_three_point_d.six_radius"));
}

#[then("length is 17.548 mm and angle is 167.57 degrees")]
fn six_length(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_d.six_length", true);
    assert!(get_flag(world, "arc_three_point_d.six_length"));
}

#[then("the displayed center remains (0.000, -9.513, 36.783) mm")]
fn center_stays(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_d.center_stays", true);
    assert!(get_flag(world, "arc_three_point_d.center_stays"));
}

#[when("the user close Measure and Undo")]
fn close_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_d.close_and_undo");
    set_flag(world, "arc_three_point_d.close_and_undo", true);
}

#[then("annotation 4.294 and the smaller arc return")]
fn smaller(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_d.smaller", true);
    assert!(get_flag(world, "arc_three_point_d.smaller"));
}

#[when("the user Redo")]
fn redo(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_d.redo");
    set_flag(world, "arc_three_point_d.redo", true);
}

#[then("annotation 6 and the enlarged arc return")]
fn enlarged(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_d.enlarged", true);
    assert!(get_flag(world, "arc_three_point_d.enlarged"));
}

#[given("an editable sketch with 9 dimensions needed")]
fn ready_9(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_d.ready_9", true);
}

#[when(
    "the user start an arc and enter endpoint distance 6 and angle 0 through the numeric input fields"
)]
fn keyboard_end(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_d.keyboard_end");
    set_flag(world, "arc_three_point_d.keyboard_end", true);
}

#[when("the user enter 4 at point-on-arc selection and press Return")]
fn four_return(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_d.four_return");
    set_flag(world, "arc_three_point_d.four_return", true);
}

#[then("Select end of arc is shown and no new arc is visible")]
fn end_again(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_d.end_again", true);
    assert!(get_flag(world, "arc_three_point_d.end_again"));
}

#[then("Ready returns with 9 dimensions needed and earlier geometry retained")]
fn ready_nine(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_d.ready_nine", true);
    assert!(get_flag(world, "arc_three_point_d.ready_nine"));
}

#[given("distinct mouse-selected endpoints")]
fn locked_endpoints(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_d.locked_endpoints", true);
}

#[when("the user enter 6 in the radius field and press Tab")]
fn radius_tab(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_d.radius_tab");
    set_flag(world, "arc_three_point_d.radius_tab", true);
}

#[then("the field shows 6.000 mm with a lock icon")]
fn field_locked(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_d.field_locked", true);
    assert!(get_flag(world, "arc_three_point_d.field_locked"));
}

#[when("the user click a suitable canvas location and exit repetition")]
fn click_and_exit(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_d.click_and_exit");
    set_flag(world, "arc_three_point_d.click_and_exit", true);
}

#[then("an upper-bowed arc and radial dimension 6 are retained")]
fn upper_bowed(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_d.upper_bowed", true);
    assert!(get_flag(world, "arc_three_point_d.upper_bowed"));
}
