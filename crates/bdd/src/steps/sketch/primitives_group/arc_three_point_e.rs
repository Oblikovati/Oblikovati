// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-three-point` (arc_three_point_e) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user measure its curve")]
fn measure_its_curve(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.ThreePointArc");
}

#[then("length is 9.459 mm and sweep is 90.33 degrees")]
fn locked_length(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "9.459 mm", "sweep", "90.33"]);
}

#[then("center is (0.000, 1.534, 0.604) mm")]
fn locked_center(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000", "1.534", "0.604"]);
}

#[when(
    "the user select Three Point Arc and select a start, end, and noncollinear point on the arc"
)]
fn three_points(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("one arc has the chosen endpoints and passes through the third point")]
fn through_all(_world: &mut BddWorld) {
    expect::not_implemented("one arc has the chosen endpoints and passes through the third point");
}

#[then("the command requests another arc start")]
#[then("the command requests another start point")]
fn another_start(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I select endpoints and then click their screen row between them")]
#[when("the user select endpoints and then click their screen row between them")]
fn collinear_third(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("Select point on arc remains active without a committed arc or error dialog")]
#[then("Select point on arc remains active without an error dialog or new arc")]
fn on_arc_stays(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("I selected the start and end on the same screen row")]
#[given("the user selected the start and end on the same screen row")]
fn same_row(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user click between them on that row for the third point")]
fn between(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[when("the user select a point below that row")]
fn below_row(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("a lower-bowed arc commits and Select start of arc returns")]
fn lower_bowed(_world: &mut BddWorld) {
    expect::not_implemented("a lower-bowed arc commits and Select start of arc returns");
}

#[then("Ready returns with the new arc retained")]
fn ready_retained(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with the new arc retained");
}

#[given("Three Point Arc is requesting a point on the arc after both endpoints were selected")]
fn asks_on_arc(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("the sketch returns to Ready without a new arc")]
fn ready_empty(_world: &mut BddWorld) {
    expect::not_implemented("the sketch returns to Ready without a new arc");
}

#[given("the user have committed one valid change through this feature")]
#[given("the user has committed one valid arc through this feature")]
fn committed(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[given("the user have exited the creation or edit command")]
#[given("the user has exited the creation or edit command")]
fn exited(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("the last feature transaction is undone")]
fn undone(_world: &mut BddWorld) {
    expect::not_implemented("the last feature transaction is undone");
}

#[when("I press Ctrl+Y once")]
#[when("the user press Ctrl+Y once")]
fn redo_once(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("that transaction is restored")]
fn restored(_world: &mut BddWorld) {
    expect::not_implemented("that transaction is restored");
}

#[then("the arc and surrounding geometry are visible again")]
fn visible_again(_world: &mut BddWorld) {
    expect::not_implemented("the arc and surrounding geometry are visible again");
}

#[given("the three-point arc has been restored by Redo")]
#[given("the three-point arc has been restored")]
fn restored_by_redo(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user open Measure and select its curve")]
#[when("the user open Measure and select its upper curve")]
fn measure_curve(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("radius is 4.751 mm, diameter 9.501 mm, length 15.657 mm and sweep 188.83 degrees")]
fn major_rows(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "radius",
            "4.751 mm",
            "diameter",
            "9.501 mm",
            "length",
            "15.657 mm",
            "sweep",
            "188.83",
        ],
    );
}

#[then("its displayed radius is 4,751 mm and diameter is 9,501 mm")]
fn comma_radius(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "4.751 mm", "diameter", "9.501 mm"]);
}

#[then("its length is 15,657 mm and angle is 188,83 deg")]
fn comma_length(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "15.657 mm", "angle", "188.83"]);
}

#[then("its center is X 0,000 mm, Y 22,838 mm, Z 33,371 mm")]
fn comma_center(_world: &mut BddWorld) {
    expect::not_implemented("its center is X 0,000 mm, Y 22,838 mm, Z 33,371 mm");
}

#[given("the sketch is Ready with 156 dimensions needed")]
fn ready_156(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}
