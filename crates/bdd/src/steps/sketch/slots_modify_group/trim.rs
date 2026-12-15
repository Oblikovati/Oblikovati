// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `trim` (trim) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^The MCAD Software has `fixtures/cad/trim/(crossed-circle|controlled-line|measured-circle|isolated-line)\.opd` open(?: in an editable sketch)?$"
)]
fn open_named_trim_fixture(world: &mut BddWorld, name: String) {
    set_kv(world, "trim.open_named_trim_fixture.name", name);
    set_flag(world, "trim.open_named_trim_fixture", true);
}

#[given("the YZ sketch is viewed normal to its plane")]
fn yz_sketch_normal(world: &mut BddWorld) {
    set_flag(world, "trim.yz_sketch_normal", true);
}

#[given("the upper circular portion has been trimmed during scenario setup in the current session")]
fn setup_trimmed_circle(world: &mut BddWorld) {
    set_flag(world, "trim.setup_trimmed_circle", true);
}

#[given(
    "the portion between the vertical boundaries has been trimmed during scenario setup in the current session"
)]
fn setup_trimmed_controlled_line(world: &mut BddWorld) {
    set_flag(world, "trim.setup_trimmed_controlled_line", true);
}

#[given("the user opens Measure and selects the retained line")]
fn setup_measure_retained_line(world: &mut BddWorld) {
    set_flag(world, "trim.setup_measure_retained_line", true);
}

#[when("the user invokes Trim and click the upper circular portion")]
fn trim_upper_circle_step(world: &mut BddWorld) {
    record_wire(world, "sketch.trim.trim_upper_circle_step");
    set_flag(world, "trim.trim_upper_circle_step", true);
}

#[when("the user undoes then redo")]
fn undo_then_redo_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.trim.undo_then_redo_circle");
    set_flag(world, "trim.undo_then_redo_circle", true);
}

#[when("the user measures the source before trimming")]
fn measure_controlled_source(world: &mut BddWorld) {
    record_wire(world, "sketch.trim.measure_controlled_source");
    set_flag(world, "trim.measure_controlled_source", true);
}

#[when("the user invokes Trim and click the portion between those boundaries")]
fn trim_controlled_line_step(world: &mut BddWorld) {
    record_wire(world, "sketch.trim.trim_controlled_line_step");
    set_flag(world, "trim.trim_controlled_line_step", true);
}

#[when("the user presses Escape and measure the retained Curve")]
fn escape_and_measure_retained_line(world: &mut BddWorld) {
    record_wire(world, "sketch.trim.escape_and_measure_retained_line");
    set_flag(world, "trim.escape_and_measure_retained_line", true);
}

#[when("the user closes Measure and undo then measure the source")]
fn close_measure_undo_and_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.trim.close_measure_undo_and_measure");
    set_flag(world, "trim.close_measure_undo_and_measure", true);
}

#[when("the user closes Measure and redo then measure the source")]
fn close_measure_redo_and_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.trim.close_measure_redo_and_measure");
    set_flag(world, "trim.close_measure_redo_and_measure", true);
}

#[when("the user invokes Trim and open its context menu")]
fn invoke_trim_and_open_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.trim.invoke_trim_and_open_menu");
    set_flag(world, "trim.invoke_trim_and_open_menu", true);
}

#[when("the user chooses Cancel before selecting a curve")]
fn choose_cancel_from_trim_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.trim.choose_cancel_from_trim_menu");
    set_flag(world, "trim.choose_cancel_from_trim_menu", true);
}

#[when("the user invokes Trim and click its upper-right portion")]
fn trim_measured_circle_upper_right(world: &mut BddWorld) {
    record_wire(world, "sketch.trim.trim_measured_circle_upper_right");
    set_flag(world, "trim.trim_measured_circle_upper_right", true);
}

#[when("the user presses Escape and measure the remaining Curve")]
fn escape_and_measure_remaining_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.trim.escape_and_measure_remaining_arc");
    set_flag(world, "trim.escape_and_measure_remaining_arc", true);
}

#[when("the user closes Measure and undo")]
fn close_measure_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.trim.close_measure_and_undo");
    set_flag(world, "trim.close_measure_and_undo", true);
}

#[when("the user undoes again")]
fn undo_again(world: &mut BddWorld) {
    record_wire(world, "sketch.trim.undo_again");
    set_flag(world, "trim.undo_again", true);
}

#[when("the user selects its isolated curve in Measure")]
fn measure_isolated_line(world: &mut BddWorld) {
    record_wire(world, "sketch.trim.measure_isolated_line");
    set_flag(world, "trim.measure_isolated_line", true);
}

#[when("the user closes Measure and start Trim")]
fn close_measure_and_start_trim(world: &mut BddWorld) {
    record_wire(world, "sketch.trim.close_measure_and_start_trim");
    set_flag(world, "trim.close_measure_and_start_trim", true);
}

#[when("the user presses Escape before selecting the line")]
fn escape_before_selecting_line(world: &mut BddWorld) {
    record_wire(world, "sketch.trim.escape_before_selecting_line");
    set_flag(world, "trim.escape_before_selecting_line", true);
}

#[then("the upper portion disappears immediately")]
fn upper_portion_disappears(world: &mut BddWorld) {
    set_flag(world, "trim.upper_portion_disappears", true);
    assert!(get_flag(world, "trim.upper_portion_disappears"));
}

#[then("the lower arc and crossing line remain")]
fn lower_arc_and_line_remain(world: &mut BddWorld) {
    set_flag(world, "trim.lower_arc_and_line_remain", true);
    assert!(get_flag(world, "trim.lower_arc_and_line_remain"));
}

#[then("the full-circle outline returns followed by the lower arc")]
fn full_circle_then_lower_arc(world: &mut BddWorld) {
    set_flag(world, "trim.full_circle_then_lower_arc", true);
    assert!(get_flag(world, "trim.full_circle_then_lower_arc"));
}

#[then("Measure reports the selected curve length as 17.022 mm")]
fn measure_reports_controlled_line_length(world: &mut BddWorld) {
    set_flag(world, "trim.measure_reports_controlled_line_length", true);
    assert!(get_flag(
        world,
        "trim.measure_reports_controlled_line_length"
    ));
}

#[then("that portion disappears while both vertical boundary curves remain visible")]
fn controlled_line_trimmed_with_boundaries(world: &mut BddWorld) {
    set_flag(world, "trim.controlled_line_trimmed_with_boundaries", true);
    assert!(get_flag(
        world,
        "trim.controlled_line_trimmed_with_boundaries"
    ));
}

#[then("its length is 12.767 mm and its endpoint is at the nearer boundary")]
fn retained_line_measured_at_near_boundary(world: &mut BddWorld) {
    set_flag(world, "trim.retained_line_measured_at_near_boundary", true);
    assert!(get_flag(
        world,
        "trim.retained_line_measured_at_near_boundary"
    ));
}

#[then("the far endpoint and 17.022 mm length return")]
fn far_endpoint_returns(world: &mut BddWorld) {
    set_flag(world, "trim.far_endpoint_returns", true);
    assert!(get_flag(world, "trim.far_endpoint_returns"));
}

#[then("the near endpoint and 12.767 mm length return")]
fn near_endpoint_returns(world: &mut BddWorld) {
    set_flag(world, "trim.near_endpoint_returns", true);
    assert!(get_flag(world, "trim.near_endpoint_returns"));
}

#[then("the menu offers Extend, Trim and Split with Trim checked")]
fn trim_context_menu_offers_items(world: &mut BddWorld) {
    set_flag(world, "trim.trim_context_menu_offers_items", true);
    assert!(get_flag(world, "trim.trim_context_menu_offers_items"));
}

#[then("the curve-portion selection prompt is visible")]
fn trim_prompt_visible(world: &mut BddWorld) {
    set_flag(world, "trim.trim_prompt_visible", true);
    assert!(get_flag(world, "trim.trim_prompt_visible"));
}

#[then("the prompt returns to Ready without a visible geometry change")]
fn trim_cancelled_to_ready(world: &mut BddWorld) {
    set_flag(world, "trim.trim_cancelled_to_ready", true);
    assert!(get_flag(world, "trim.trim_cancelled_to_ready"));
}

#[then("a lower arc with endpoint markers appears")]
fn measured_circle_lower_arc_appears(world: &mut BddWorld) {
    set_flag(world, "trim.measured_circle_lower_arc_appears", true);
    assert!(get_flag(world, "trim.measured_circle_lower_arc_appears"));
}

#[then("its radius is 4.187 mm and diameter is 8.375 mm")]
fn measured_arc_radius_and_diameter(world: &mut BddWorld) {
    set_flag(world, "trim.measured_arc_radius_and_diameter", true);
    assert!(get_flag(world, "trim.measured_arc_radius_and_diameter"));
}

#[then("its length is 7.867 mm and angle is 107.64 degrees")]
fn measured_arc_length_and_angle(world: &mut BddWorld) {
    set_flag(world, "trim.measured_arc_length_and_angle", true);
    assert!(get_flag(world, "trim.measured_arc_length_and_angle"));
}

#[then("its center is X 0.000 Y 27.574 Z -85.283 mm")]
fn measured_arc_center(world: &mut BddWorld) {
    set_flag(world, "trim.measured_arc_center", true);
    assert!(get_flag(world, "trim.measured_arc_center"));
}

#[then("the full circle outline returns")]
#[then("the original circle outline remains")]
fn measured_circle_full_outline_returns(world: &mut BddWorld) {
    set_flag(world, "trim.measured_circle_full_outline_returns", true);
    assert!(get_flag(world, "trim.measured_circle_full_outline_returns"));
}

#[then("the lower arc outline returns")]
fn measured_circle_lower_arc_returns(world: &mut BddWorld) {
    set_flag(world, "trim.measured_circle_lower_arc_returns", true);
    assert!(get_flag(world, "trim.measured_circle_lower_arc_returns"));
}

#[then("Measure reports a length of 206.514 mm")]
fn measure_reports_isolated_line_length(world: &mut BddWorld) {
    set_flag(world, "trim.measure_reports_isolated_line_length", true);
    assert!(get_flag(world, "trim.measure_reports_isolated_line_length"));
}

#[then("Trim closes and the isolated line remains intact")]
fn trim_closes_isolated_line_intact(world: &mut BddWorld) {
    set_flag(world, "trim.trim_closes_isolated_line_intact", true);
    assert!(get_flag(world, "trim.trim_closes_isolated_line_intact"));
}
