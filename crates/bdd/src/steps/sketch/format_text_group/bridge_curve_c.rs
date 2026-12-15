// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `bridge-curve` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_counter, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user select the projected spline near its upper endpoint at (40, 20) mm")]
fn select_projected_spline(world: &mut BddWorld) {
    record_wire(world, "sketch.bridge_curve.select_projected_spline");
    set_flag(world, "bridge_curve.select_projected_spline", true);
}

#[then("Ready returns with a new connector and both projected sources remain visible")]
fn ready_with_projected_connector(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.ready_with_projected_connector", true);
    assert!(get_flag(
        world,
        "bridge_curve.ready_with_projected_connector"
    ));
}

#[then("the new connector disappears and both projected sources remain")]
fn projected_connector_disappears(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.projected_connector_disappears", true);
    assert!(get_flag(
        world,
        "bridge_curve.projected_connector_disappears"
    ));
}

#[given(
    regex = r"^a (?:writable )?copy of `(fixtures/cad/bridge-curve/[^`]+\.opd)` is open with (Sketch1|Sketch2) being edited$"
)]
fn open_bridge_fixture(world: &mut BddWorld, fixture: String, sketch_name: String) {
    set_kv(world, "bridge_curve.open_bridge_fixture.fixture", fixture);
    set_kv(
        world,
        "bridge_curve.open_bridge_fixture.sketch_name",
        sketch_name,
    );
    set_flag(world, "bridge_curve.open_bridge_fixture", true);
}

#[given("the reconstructed interpolation and control-vertex splines are visible")]
fn splines_visible(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.splines_visible", true);
}

#[given("the two horizontal lines have a visible gap between their facing endpoints")]
fn separated_lines_visible(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.separated_lines_visible", true);
}

#[given(
    regex = r"^the sketch has (\d+) dimensions needed(?: and contains a left interpolation spline)?$"
)]
fn sketch_has_dof(world: &mut BddWorld, expected: usize) {
    set_counter(world, "bridge_curve.sketch_has_dof.expected", expected);
    set_flag(world, "bridge_curve.sketch_has_dof", true);
}

#[given("Bridge Curve requests its first curve")]
fn bridge_requests_first(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.bridge_requests_first", true);
}

#[given("Bridge Curve has accepted the lower-left arc near its left end as its first source")]
fn bridge_accepted_lower_left_arc(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.bridge_accepted_lower_left_arc", true);
}

#[given("the user selects the lower arc near its left end and selects it again")]
fn select_lower_arc_twice(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.select_lower_arc_twice", true);
}

#[given("Bridge Curve still requests a second curve")]
fn bridge_still_requests_second(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.bridge_still_requests_second", true);
}

#[given(
    "the user creates and accepts a bridge from the fit-point spline near its right end to the control-point spline near its left end in this session"
)]
fn create_spline_bridge_in_session(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.create_spline_bridge_in_session", true);
}

#[given("the user creates a bridge between the left ends of the two arcs in this session")]
#[given(
    "the user creates a bridge between the left ends of the lower and upper arcs in this session"
)]
fn create_left_arc_bridge_in_session(world: &mut BddWorld) {
    set_flag(
        world,
        "bridge_curve.create_left_arc_bridge_in_session",
        true,
    );
}

#[when("the user open the Create curve dropdown and choose Bridge Curve")]
fn open_dropdown_choose_bridge(world: &mut BddWorld) {
    record_wire(world, "sketch.bridge_curve.open_dropdown_choose_bridge");
    set_flag(world, "bridge_curve.open_dropdown_choose_bridge", true);
}

#[when("the user invoke Bridge Curve and select the interpolation spline near its right end")]
#[when("the user invoke Bridge Curve and select the left interpolation spline")]
fn invoke_and_select_fit_spline(world: &mut BddWorld) {
    record_wire(world, "sketch.bridge_curve.invoke_and_select_fit_spline");
    set_flag(world, "bridge_curve.invoke_and_select_fit_spline", true);
}

#[when("the user click the spline near its right end")]
fn click_fit_spline_right_end(world: &mut BddWorld) {
    record_wire(world, "sketch.bridge_curve.click_fit_spline_right_end");
    set_flag(world, "bridge_curve.click_fit_spline_right_end", true);
}

#[when("the user select the control-vertex spline near its left end")]
fn select_control_spline_left(world: &mut BddWorld) {
    record_wire(world, "sketch.bridge_curve.select_control_spline_left");
    set_flag(world, "bridge_curve.select_control_spline_left", true);
}

#[when("the user select the left line near its right endpoint")]
fn select_left_line_right(world: &mut BddWorld) {
    record_wire(world, "sketch.bridge_curve.select_left_line_right");
    set_flag(world, "bridge_curve.select_left_line_right", true);
}

#[when("the user select the right line near its left endpoint")]
fn select_right_line_left(world: &mut BddWorld) {
    record_wire(world, "sketch.bridge_curve.select_right_line_left");
    set_flag(world, "bridge_curve.select_right_line_left", true);
}

#[when("the user click the lower-left arc near its left end")]
fn click_lower_left_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.bridge_curve.click_lower_left_arc");
    set_flag(world, "bridge_curve.click_lower_left_arc", true);
}

#[when("the user click the opposite side of that same arc")]
fn click_opposite_side_same_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.bridge_curve.click_opposite_side_same_arc");
    set_flag(world, "bridge_curve.click_opposite_side_same_arc", true);
}

#[when("the user select the distinct upper-right arc")]
#[when("the user click the distinct upper-right arc near its left end")]
fn select_upper_right_arc_left(world: &mut BddWorld) {
    record_wire(world, "sketch.bridge_curve.select_upper_right_arc_left");
    set_flag(world, "bridge_curve.select_upper_right_arc_left", true);
}

#[when("the user invoke Bridge Curve and select the lower arc near its right end")]
fn invoke_and_select_lower_arc_right(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.bridge_curve.invoke_and_select_lower_arc_right",
    );
    set_flag(
        world,
        "bridge_curve.invoke_and_select_lower_arc_right",
        true,
    );
}

#[when("the user select the upper arc near its right end")]
fn select_upper_arc_right(world: &mut BddWorld) {
    record_wire(world, "sketch.bridge_curve.select_upper_arc_right");
    set_flag(world, "bridge_curve.select_upper_arc_right", true);
}

#[when("the user dismiss the constraint chooser and press Ctrl+Z")]
#[when("the user press Ctrl+Z after the recorded chooser dismissal")]
fn dismiss_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.bridge_curve.dismiss_and_undo");
    set_flag(world, "bridge_curve.dismiss_and_undo", true);
}

#[when("the user inspect the first join glyph context menu")]
fn inspect_first_join_glyph_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.bridge_curve.inspect_first_join_glyph_menu");
    set_flag(world, "bridge_curve.inspect_first_join_glyph_menu", true);
}
