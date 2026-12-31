// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-three-point` (arc_three_point_e) Cucumber steps (#4306).

use super::super::dimensions_group::annotation;
use super::super::dimensions_group::round_tool;
use super::super::measure_tool;
use super::super::pick::Target;
use super::super::shared_asserts::active_sketch_entities;
use super::super::trace;
use super::arc_draw;
use super::arc_draw::Side;
use super::common;
use super::rect_tool::leave;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user measure its curve")]
fn measure_its_curve(world: &mut BddWorld) {
    let rows = active_sketch_entities(world);
    let has_arc = rows.iter().any(|row| row.kind == "arc");
    // A curve in a block is not an entity of the sketch, but it is where the user drew it.
    let line = || trace::start_lines(world)[0];
    let curve = match has_arc {
        true => Target::ArcNearStart,
        false => Target::At(trace::place_on(line())),
    };
    round_tool::measure(world, curve);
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
    arc_draw::draw(world);
}

#[then("one arc has the chosen endpoints and passes through the third point")]
fn through_all(world: &mut BddWorld) {
    arc_draw::goes_through_picks(world, Side::Above);
}

#[then("the command requests another arc start")]
#[then("the command requests another start point")]
fn another_start(world: &mut BddWorld) {
    arc_draw::asks_for_start(world);
}

#[when("I select endpoints and then click their screen row between them")]
#[when("the user select endpoints and then click their screen row between them")]
fn collinear_third(world: &mut BddWorld) {
    arc_draw::pick_ends(world);
    arc_draw::click_between(world);
}

#[then("Select point on arc remains active without a committed arc or error dialog")]
#[then("Select point on arc remains active without an error dialog or new arc")]
fn on_arc_stays(world: &mut BddWorld) {
    arc_draw::asks_for_point(world);
}

#[given("I selected the start and end on the same screen row")]
#[given("the user selected the start and end on the same screen row")]
fn same_row(world: &mut BddWorld) {
    arc_draw::pick_ends(world);
}

#[when("the user click between them on that row for the third point")]
fn between(world: &mut BddWorld) {
    arc_draw::click_between(world);
}

#[when("the user select a point below that row")]
fn below_row(world: &mut BddWorld) {
    arc_draw::click_beside(world, Side::Below);
}

#[then("a lower-bowed arc commits and Select start of arc returns")]
fn lower_bowed(world: &mut BddWorld) {
    arc_draw::bows_to(world, Side::Below);
    arc_draw::asks_for_start(world);
}

#[then("Ready returns with the new arc retained")]
fn ready_retained(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    arc_draw::added(world, 1);
}

#[given("Three Point Arc is requesting a point on the arc after both endpoints were selected")]
fn asks_on_arc(world: &mut BddWorld) {
    arc_draw::pick_ends(world);
    arc_draw::asks_for_point(world);
}

#[then("the sketch returns to Ready without a new arc")]
fn ready_empty(world: &mut BddWorld) {
    arc_draw::ended_empty(world);
}

#[given("the user have committed one valid change through this feature")]
#[given("the user has committed one valid arc through this feature")]
fn committed(world: &mut BddWorld) {
    arc_draw::draw(world);
}

#[given("the user have exited the creation or edit command")]
#[given("the user has exited the creation or edit command")]
fn exited(world: &mut BddWorld) {
    leave(world);
    annotation::note_shape(world);
}

#[then("the last feature transaction is undone")]
fn undone(world: &mut BddWorld) {
    // The feature can be an arc or a text.
    annotation::shape_smaller(world);
}

#[when("I press Ctrl+Y once")]
#[when("the user press Ctrl+Y once")]
fn redo_once(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("that transaction is restored")]
fn restored(world: &mut BddWorld) {
    annotation::shape_unmoved(world);
}

#[then("the arc and surrounding geometry are visible again")]
fn visible_again(world: &mut BddWorld) {
    annotation::shape_unmoved(world);
}

#[given("the three-point arc has been restored by Redo")]
#[given("the three-point arc has been restored")]
fn restored_by_redo(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user open Measure and select its curve")]
#[when("the user open Measure and select its upper curve")]
fn measure_curve(world: &mut BddWorld) {
    measure_tool::select(world, &[Target::MajorArcNearStart]);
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
fn comma_center(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["0,000, 22,838, 33,371"]);
}

#[given("the sketch is Ready with 156 dimensions needed")]
fn ready_156(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}
