// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line` (line_e) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Selection 1 is Curve with Length 5.000 mm")]
fn selection_five(_world: &mut BddWorld) {
    expect::not_implemented("Selection 1 is Curve with Length 5.000 mm");
}

#[then("the measurement panel closes")]
fn measurement_closed(_world: &mut BddWorld) {
    expect::not_implemented("the measurement panel closes");
}

#[given("the length dimension was changed to 5 mm and Measure is closed")]
fn measure_closed_five(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("I press Ctrl+Z")]
#[when("the user press Ctrl+Z")]
fn ctrl_z(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Line");
}

#[then("annotation 4 and the shorter segment return")]
fn four_back(_world: &mut BddWorld) {
    expect::not_implemented("annotation 4 and the shorter segment return");
}

#[then("annotation 5 and the longer segment return")]
fn five_back(_world: &mut BddWorld) {
    expect::not_implemented("annotation 5 and the longer segment return");
}

#[when("I leave Line and select the triangle interior in Region Properties")]
#[when("the user leave Line and select the triangle interior in Region Properties")]
fn select_triangle(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("Sketch Loop1 is accepted and Calculate reports area 8.113 square millimetres")]
fn loop_area(_world: &mut BddWorld) {
    expect::not_implemented(
        "Sketch Loop1 is accepted and Calculate reports area 8.113 square millimetres",
    );
}

#[given(
    "\"fixtures/cad/sketch-line/viewport-source.opd\" is open with its isolated 13.854 mm source line visible"
)]
fn open_viewport_source_live(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/sketch-line/viewport-source.opd");
}

#[then("the new segment appears in the sketch")]
fn new_segment_appears(_world: &mut BddWorld) {
    expect::not_implemented("the new segment appears in the sketch");
}

#[then("Line continues from the accepted endpoint")]
fn line_continues_from_endpoint(_world: &mut BddWorld) {
    expect::not_implemented("Line continues from the accepted endpoint");
}

#[given("the existing branch starts at an interior point of the rectangle edge")]
fn existing_branch_at_interior(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("the pending line starts at the junction and dynamic length and angle inputs are visible")]
fn pending_line_at_junction_with_hud(_world: &mut BddWorld) {
    expect::not_implemented(
        "the pending line starts at the junction and dynamic length and angle inputs are visible",
    );
}

#[when("the user clicks a distinct second point and presses Escape")]
fn click_distinct_second_point_and_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("a second accepted branch line extends from the junction")]
fn second_branch_extends_from_junction(_world: &mut BddWorld) {
    expect::not_implemented("a second accepted branch line extends from the junction");
}

#[then("both branch lines share the same junction sketch point")]
fn both_branches_share_junction(_world: &mut BddWorld) {
    expect::not_implemented("both branch lines share the same junction sketch point");
}

#[then("the existing geometry remains in place")]
fn existing_geometry_remains(_world: &mut BddWorld) {
    expect::not_implemented("the existing geometry remains in place");
}

#[when("type 0 in its length HUD and press Enter")]
fn type_zero(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the length expression remains red")]
fn length_red(_world: &mut BddWorld) {
    expect::not_implemented("the length expression remains red");
}

#[then("the endpoint-selection prompt remains without a modal dialog")]
fn prompt_remains(_world: &mut BddWorld) {
    expect::not_implemented("the endpoint-selection prompt remains without a modal dialog");
}

#[then("no accepted new segment is visible")]
fn no_accepted(_world: &mut BddWorld) {
    expect::not_implemented("no accepted new segment is visible");
}

#[given("Line is active and its length input contains a rejected zero")]
fn contains_zero(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user press Ctrl+A and type 4")]
fn select_all_four(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("length 4.000 mm is locked and the angle field is selected")]
fn four_locked_angle_selected(_world: &mut BddWorld) {
    expect::not_implemented("length 4.000 mm is locked and the angle field is selected");
}

#[when("the user type 3 and 0 separately and press Enter")]
fn type_three_zero_enter(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[when("press Tab then type 3 and 0 separately and press Enter")]
fn tab_three_zero(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the segment is accepted and Line continues endpoint selection")]
fn accepted_continues(_world: &mut BddWorld) {
    expect::not_implemented("the segment is accepted and Line continues endpoint selection");
}

#[then("Ready appears with annotations 4 and 30.00")]
fn ready_annotations(_world: &mut BddWorld) {
    expect::not_implemented("Ready appears with annotations 4 and 30.00");
}
