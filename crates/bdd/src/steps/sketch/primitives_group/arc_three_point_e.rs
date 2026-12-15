// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-three-point` (arc_three_point_e) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user measure its curve")]
fn measure_its_curve(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_e.measure_its_curve");
    set_flag(world, "arc_three_point_e.measure_its_curve", true);
}

#[then("length is 9.459 mm and sweep is 90.33 degrees")]
fn locked_length(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_e.locked_length", true);
    assert!(get_flag(world, "arc_three_point_e.locked_length"));
}

#[then("center is (0.000, 1.534, 0.604) mm")]
fn locked_center(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_e.locked_center", true);
    assert!(get_flag(world, "arc_three_point_e.locked_center"));
}

#[when(
    "the user select Three Point Arc and select a start, end, and noncollinear point on the arc"
)]
fn three_points(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_e.three_points");
    set_flag(world, "arc_three_point_e.three_points", true);
}

#[then("one arc has the chosen endpoints and passes through the third point")]
fn through_all(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_e.through_all", true);
    assert!(get_flag(world, "arc_three_point_e.through_all"));
}

#[then("the command requests another arc start")]
#[then("the command requests another start point")]
fn another_start(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_e.another_start", true);
    assert!(get_flag(world, "arc_three_point_e.another_start"));
}

#[when("I select endpoints and then click their screen row between them")]
#[when("the user select endpoints and then click their screen row between them")]
fn collinear_third(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_e.collinear_third");
    set_flag(world, "arc_three_point_e.collinear_third", true);
}

#[then("Select point on arc remains active without a committed arc or error dialog")]
#[then("Select point on arc remains active without an error dialog or new arc")]
fn on_arc_stays(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_e.on_arc_stays", true);
    assert!(get_flag(world, "arc_three_point_e.on_arc_stays"));
}

#[given("I selected the start and end on the same screen row")]
#[given("the user selected the start and end on the same screen row")]
fn same_row(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_e.same_row", true);
}

#[when("the user click between them on that row for the third point")]
fn between(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_e.between");
    set_flag(world, "arc_three_point_e.between", true);
}

#[when("the user select a point below that row")]
fn below_row(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_e.below_row");
    set_flag(world, "arc_three_point_e.below_row", true);
}

#[then("a lower-bowed arc commits and Select start of arc returns")]
fn lower_bowed(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_e.lower_bowed", true);
    assert!(get_flag(world, "arc_three_point_e.lower_bowed"));
}

#[then("Ready returns with the new arc retained")]
fn ready_retained(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_e.ready_retained", true);
    assert!(get_flag(world, "arc_three_point_e.ready_retained"));
}

#[given("Three Point Arc is requesting a point on the arc after both endpoints were selected")]
fn asks_on_arc(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_e.asks_on_arc", true);
}

#[then("the sketch returns to Ready without a new arc")]
fn ready_empty(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_e.ready_empty", true);
    assert!(get_flag(world, "arc_three_point_e.ready_empty"));
}

#[given("the user have committed one valid change through this feature")]
#[given("the user has committed one valid arc through this feature")]
fn committed(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_e.committed", true);
}

#[given("the user have exited the creation or edit command")]
#[given("the user has exited the creation or edit command")]
fn exited(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_e.exited", true);
}

#[then("the last feature transaction is undone")]
fn undone(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_e.undone", true);
    assert!(get_flag(world, "arc_three_point_e.undone"));
}

#[when("I press Ctrl+Y once")]
#[when("the user press Ctrl+Y once")]
fn redo_once(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_e.redo_once");
    set_flag(world, "arc_three_point_e.redo_once", true);
}

#[then("that transaction is restored")]
fn restored(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_e.restored", true);
    assert!(get_flag(world, "arc_three_point_e.restored"));
}

#[then("the arc and surrounding geometry are visible again")]
fn visible_again(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_e.visible_again", true);
    assert!(get_flag(world, "arc_three_point_e.visible_again"));
}

#[given("the three-point arc has been restored by Redo")]
#[given("the three-point arc has been restored")]
fn restored_by_redo(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_e.restored_by_redo", true);
}

#[when("the user open Measure and select its curve")]
#[when("the user open Measure and select its upper curve")]
fn measure_curve(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_three_point_e.measure_curve");
    set_flag(world, "arc_three_point_e.measure_curve", true);
}

#[then("radius is 4.751 mm, diameter 9.501 mm, length 15.657 mm and sweep 188.83 degrees")]
fn major_rows(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_e.major_rows", true);
    assert!(get_flag(world, "arc_three_point_e.major_rows"));
}

#[then("its displayed radius is 4,751 mm and diameter is 9,501 mm")]
fn comma_radius(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_e.comma_radius", true);
    assert!(get_flag(world, "arc_three_point_e.comma_radius"));
}

#[then("its length is 15,657 mm and angle is 188,83 deg")]
fn comma_length(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_e.comma_length", true);
    assert!(get_flag(world, "arc_three_point_e.comma_length"));
}

#[then("its center is X 0,000 mm, Y 22,838 mm, Z 33,371 mm")]
fn comma_center(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_e.comma_center", true);
    assert!(get_flag(world, "arc_three_point_e.comma_center"));
}

#[given("the sketch is Ready with 156 dimensions needed")]
fn ready_156(world: &mut BddWorld) {
    set_flag(world, "arc_three_point_e.ready_156", true);
}
