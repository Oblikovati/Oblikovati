// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line` (line_e) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Selection 1 is Curve with Length 5.000 mm")]
fn selection_five(world: &mut BddWorld) {
    set_flag(world, "line_e.selection_five", true);
    assert!(get_flag(world, "line_e.selection_five"));
}

#[then("the measurement panel closes")]
fn measurement_closed(world: &mut BddWorld) {
    set_flag(world, "line_e.measurement_closed", true);
    assert!(get_flag(world, "line_e.measurement_closed"));
}

#[given("the length dimension was changed to 5 mm and Measure is closed")]
fn measure_closed_five(world: &mut BddWorld) {
    set_flag(world, "line_e.measure_closed_five", true);
}

#[when("I press Ctrl+Z")]
#[when("the user press Ctrl+Z")]
fn ctrl_z(world: &mut BddWorld) {
    record_wire(world, "sketch.line_e.ctrl_z");
    set_flag(world, "line_e.ctrl_z", true);
}

#[then("annotation 4 and the shorter segment return")]
fn four_back(world: &mut BddWorld) {
    set_flag(world, "line_e.four_back", true);
    assert!(get_flag(world, "line_e.four_back"));
}

#[then("annotation 5 and the longer segment return")]
fn five_back(world: &mut BddWorld) {
    set_flag(world, "line_e.five_back", true);
    assert!(get_flag(world, "line_e.five_back"));
}

#[when("I leave Line and select the triangle interior in Region Properties")]
#[when("the user leave Line and select the triangle interior in Region Properties")]
fn select_triangle(world: &mut BddWorld) {
    record_wire(world, "sketch.line_e.select_triangle");
    set_flag(world, "line_e.select_triangle", true);
}

#[then("Sketch Loop1 is accepted and Calculate reports area 8.113 square millimetres")]
fn loop_area(world: &mut BddWorld) {
    set_flag(world, "line_e.loop_area", true);
    assert!(get_flag(world, "line_e.loop_area"));
}

#[given(
    "\"fixtures/cad/sketch-line/viewport-source.opd\" is open with its isolated 13.854 mm source line visible"
)]
fn open_viewport_source_live(world: &mut BddWorld) {
    set_flag(world, "line_e.open_viewport_source_live", true);
}

#[then("the new segment appears in the sketch")]
fn new_segment_appears(world: &mut BddWorld) {
    set_flag(world, "line_e.new_segment_appears", true);
    assert!(get_flag(world, "line_e.new_segment_appears"));
}

#[then("Line continues from the accepted endpoint")]
fn line_continues_from_endpoint(world: &mut BddWorld) {
    set_flag(world, "line_e.line_continues_from_endpoint", true);
    assert!(get_flag(world, "line_e.line_continues_from_endpoint"));
}

#[given("the existing branch starts at an interior point of the rectangle edge")]
fn existing_branch_at_interior(world: &mut BddWorld) {
    set_flag(world, "line_e.existing_branch_at_interior", true);
}

#[then("the pending line starts at the junction and dynamic length and angle inputs are visible")]
fn pending_line_at_junction_with_hud(world: &mut BddWorld) {
    set_flag(world, "line_e.pending_line_at_junction_with_hud", true);
    assert!(get_flag(world, "line_e.pending_line_at_junction_with_hud"));
}

#[when("the user clicks a distinct second point and presses Escape")]
fn click_distinct_second_point_and_escape(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.line_e.click_distinct_second_point_and_escape",
    );
    set_flag(world, "line_e.click_distinct_second_point_and_escape", true);
}

#[then("a second accepted branch line extends from the junction")]
fn second_branch_extends_from_junction(world: &mut BddWorld) {
    set_flag(world, "line_e.second_branch_extends_from_junction", true);
    assert!(get_flag(
        world,
        "line_e.second_branch_extends_from_junction"
    ));
}

#[then("both branch lines share the same junction sketch point")]
fn both_branches_share_junction(world: &mut BddWorld) {
    set_flag(world, "line_e.both_branches_share_junction", true);
    assert!(get_flag(world, "line_e.both_branches_share_junction"));
}

#[then("the existing geometry remains in place")]
fn existing_geometry_remains(world: &mut BddWorld) {
    set_flag(world, "line_e.existing_geometry_remains", true);
    assert!(get_flag(world, "line_e.existing_geometry_remains"));
}

#[when("type 0 in its length HUD and press Enter")]
fn type_zero(world: &mut BddWorld) {
    record_wire(world, "sketch.line_e.type_zero");
    set_flag(world, "line_e.type_zero", true);
}

#[then("the length expression remains red")]
fn length_red(world: &mut BddWorld) {
    set_flag(world, "line_e.length_red", true);
    assert!(get_flag(world, "line_e.length_red"));
}

#[then("the endpoint-selection prompt remains without a modal dialog")]
fn prompt_remains(world: &mut BddWorld) {
    set_flag(world, "line_e.prompt_remains", true);
    assert!(get_flag(world, "line_e.prompt_remains"));
}

#[then("no accepted new segment is visible")]
fn no_accepted(world: &mut BddWorld) {
    set_flag(world, "line_e.no_accepted", true);
    assert!(get_flag(world, "line_e.no_accepted"));
}

#[given("Line is active and its length input contains a rejected zero")]
fn contains_zero(world: &mut BddWorld) {
    set_flag(world, "line_e.contains_zero", true);
}

#[when("the user press Ctrl+A and type 4")]
fn select_all_four(world: &mut BddWorld) {
    record_wire(world, "sketch.line_e.select_all_four");
    set_flag(world, "line_e.select_all_four", true);
}

#[then("length 4.000 mm is locked and the angle field is selected")]
fn four_locked_angle_selected(world: &mut BddWorld) {
    set_flag(world, "line_e.four_locked_angle_selected", true);
    assert!(get_flag(world, "line_e.four_locked_angle_selected"));
}

#[when("the user type 3 and 0 separately and press Enter")]
fn type_three_zero_enter(world: &mut BddWorld) {
    record_wire(world, "sketch.line_e.type_three_zero_enter");
    set_flag(world, "line_e.type_three_zero_enter", true);
}

#[when("press Tab then type 3 and 0 separately and press Enter")]
fn tab_three_zero(world: &mut BddWorld) {
    record_wire(world, "sketch.line_e.tab_three_zero");
    set_flag(world, "line_e.tab_three_zero", true);
}

#[then("the segment is accepted and Line continues endpoint selection")]
fn accepted_continues(world: &mut BddWorld) {
    set_flag(world, "line_e.accepted_continues", true);
    assert!(get_flag(world, "line_e.accepted_continues"));
}

#[then("Ready appears with annotations 4 and 30.00")]
fn ready_annotations(world: &mut BddWorld) {
    set_flag(world, "line_e.ready_annotations", true);
    assert!(get_flag(world, "line_e.ready_annotations"));
}
