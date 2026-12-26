// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line` (line_e) Cucumber steps (#4306).

use super::super::{
    dimensions_group::{annotation, line_tool},
    measure_tool,
    pick::{self, Target},
    shared::{click_ui, open_folded_tool, press_ctrl, tap_key},
};
use super::{
    common, line_draw, line_fixture, rect_measure,
    rect_tool::{self, keys},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Selection 1 is Curve with Length 5.000 mm")]
fn selection_five(world: &mut BddWorld) {
    measure_tool::reports(world, &["Selection 1: Curve", "Length 5.000 mm"]);
}

#[then("the measurement panel closes")]
fn measurement_closed(world: &mut BddWorld) {
    rect_measure::measure_closed(world);
}

#[given("the length dimension was changed to 5 mm and Measure is closed")]
fn measure_closed_five(world: &mut BddWorld) {
    rect_measure::measure_closed(world);
    annotation::shown(world, &["5", "30.00"]);
}

#[when("I press Ctrl+Z")]
#[when("the user press Ctrl+Z")]
fn ctrl_z(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("annotation 4 and the shorter segment return")]
fn four_back(world: &mut BddWorld) {
    annotation::shown(world, &["4", "30.00"]);
    line_tool::is_long(world, line_draw::newest(world), 4.0);
}

#[then("annotation 5 and the longer segment return")]
fn five_back(world: &mut BddWorld) {
    annotation::shown(world, &["5", "30.00"]);
    line_tool::is_long(world, line_draw::newest(world), 5.0);
}

#[when("I leave Line and select the triangle interior in Region Properties")]
#[when("the user leave Line and select the triangle interior in Region Properties")]
fn select_triangle(world: &mut BddWorld) {
    rect_tool::leave(world);
    open_folded_tool(world, "Format", "Region Properties");
    pick::click(world, line_draw::inside_triangle(world));
}

#[then("Sketch Loop1 is accepted and Calculate reports area 8.113 square millimetres")]
fn loop_area(world: &mut BddWorld) {
    expect::text_shown(world, &["Sketch Loop1"]);
    click_ui(world, "Calculate");
    expect::text_shown(world, &["8.113"]);
}

#[given(
    "\"fixtures/cad/sketch-line/viewport-source.opd\" is open with its isolated 13.854 mm source line visible"
)]
fn open_viewport_source_live(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/sketch-line/viewport-source.opd");
    line_tool::is_long(world, 0, 13.854);
}

#[then("the new segment appears in the sketch")]
fn new_segment_appears(world: &mut BddWorld) {
    line_draw::added(world, 1);
}

#[then("Line continues from the accepted endpoint")]
fn line_continues_from_endpoint(world: &mut BddWorld) {
    line_draw::asks_for_next(world);
    line_draw::point_away(world);
}

#[given("the existing branch starts at an interior point of the rectangle edge")]
fn existing_branch_at_interior(world: &mut BddWorld) {
    line_fixture::branch_starts_inside_an_edge(world);
}

#[then("the pending line starts at the junction and dynamic length and angle inputs are visible")]
fn pending_line_at_junction_with_hud(world: &mut BddWorld) {
    pick::hover(world, Target::Empty);
    line_draw::pending(world);
}

#[when("the user clicks a distinct second point and presses Escape")]
fn click_distinct_second_point_and_escape(world: &mut BddWorld) {
    pick::click(world, Target::Empty);
    tap_key(world, "Escape");
}

#[then("a second accepted branch line extends from the junction")]
fn second_branch_extends_from_junction(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    line_draw::added(world, 1);
    line_fixture::shares_the_junction(world);
}

#[then("both branch lines share the same junction sketch point")]
fn both_branches_share_junction(world: &mut BddWorld) {
    line_fixture::shares_the_junction(world);
}

#[then("the existing geometry remains in place")]
fn existing_geometry_remains(world: &mut BddWorld) {
    line_fixture::old_lines_stayed(world);
}

#[when("type 0 in its length HUD and press Enter")]
fn type_zero(world: &mut BddWorld) {
    keys(world, &["0", "Return"]);
}

#[then("the length expression remains red")]
fn length_red(world: &mut BddWorld) {
    rect_tool::typed_zero_is_red(world, "Length");
}

#[then("the endpoint-selection prompt remains without a modal dialog")]
fn prompt_remains(world: &mut BddWorld) {
    expect::text_shown(world, &["Select end of line"]);
    rect_tool::no_warning(world);
}

#[then("no accepted new segment is visible")]
fn no_accepted(world: &mut BddWorld) {
    line_draw::added(world, 0);
}

#[given("Line is active and its length input contains a rejected zero")]
fn contains_zero(world: &mut BddWorld) {
    rect_tool::typed_zero_is_red(world, "Length");
}

#[when("the user press Ctrl+A and type 4")]
fn select_all_four(world: &mut BddWorld) {
    press_ctrl(world, 'a');
    keys(world, &["4"]);
}

#[then("length 4.000 mm is locked and the angle field is selected")]
fn four_locked_angle_selected(world: &mut BddWorld) {
    rect_tool::locked_then(world, ("Length", "4"), "Angle");
}

#[when("the user type 3 and 0 separately and press Enter")]
fn type_three_zero_enter(world: &mut BddWorld) {
    keys(world, &["3", "0", "Return"]);
}

#[when("press Tab then type 3 and 0 separately and press Enter")]
fn tab_three_zero(world: &mut BddWorld) {
    keys(world, &["Tab", "3", "0", "Return"]);
}

#[then("the segment is accepted and Line continues endpoint selection")]
fn accepted_continues(world: &mut BddWorld) {
    line_draw::added(world, 1);
    line_draw::asks_for_next(world);
}

#[then("Ready appears with annotations 4 and 30.00")]
fn ready_annotations(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    annotation::shown(world, &["4", "30.00"]);
}
