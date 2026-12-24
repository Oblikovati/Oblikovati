// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `bridge-curve` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user select the projected spline near its upper endpoint at (40, 20) mm")]
fn select_projected_spline(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}

#[then("Ready returns with a new connector and both projected sources remain visible")]
fn ready_with_projected_connector(_world: &mut BddWorld) {
    expect::not_implemented(
        "Ready returns with a new connector and both projected sources remain visible",
    );
}

#[then("the new connector disappears and both projected sources remain")]
fn projected_connector_disappears(_world: &mut BddWorld) {
    expect::not_implemented("the new connector disappears and both projected sources remain");
}

#[given(
    regex = r"^a (?:writable )?copy of `(fixtures/cad/bridge-curve/[^`]+\.opd)` is open with (Sketch1|Sketch2) being edited$"
)]
fn open_bridge_fixture(world: &mut BddWorld, fixture: String, sketch_name: String) {
    ops::open_fixture_on_sketch(world, &fixture, &sketch_name);
}

#[given("the reconstructed interpolation and control-vertex splines are visible")]
fn splines_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the two horizontal lines have a visible gap between their facing endpoints")]
fn separated_lines_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    regex = r"^the sketch has (\d+) dimensions needed( and contains a left interpolation spline)?$"
)]
fn sketch_has_dof(world: &mut BddWorld, expected: i64, spline_clause: String) {
    ops::verify_dof_queried(world, Some(expected));
    if !spline_clause.is_empty() {
        assert_left_spline_present(world);
    }
}

/// The interpolation spline whose leftmost point lies left of every other curve point.
fn assert_left_spline_present(world: &BddWorld) {
    let entities = ops::active_sketch_entities(world);
    let min_x = |kinds: &dyn Fn(&str) -> bool| {
        entities
            .iter()
            .filter(|e| kinds(&e.kind))
            .flat_map(ops::entity_points_cm)
            .map(|p| p[0])
            .fold(f64::INFINITY, f64::min)
    };
    let spline_x = min_x(&|k| k == "spline");
    let other_x = min_x(&|k| k != "spline" && k != "point");
    assert!(
        spline_x.is_finite() && spline_x <= other_x,
        "expected an interpolation spline on the left (spline min x {spline_x}, other curves {other_x})"
    );
}

#[given("Bridge Curve requests its first curve")]
fn bridge_requests_first(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Bridge Curve has accepted the lower-left arc near its left end as its first source")]
fn bridge_accepted_lower_left_arc(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user selects the lower arc near its left end and selects it again")]
fn select_lower_arc_twice(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Bridge Curve still requests a second curve")]
fn bridge_still_requests_second(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user creates and accepts a bridge from the fit-point spline near its right end to the control-point spline near its left end in this session"
)]
fn create_spline_bridge_in_session(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user creates a bridge between the left ends of the two arcs in this session")]
#[given(
    "the user creates a bridge between the left ends of the lower and upper arcs in this session"
)]
fn create_left_arc_bridge_in_session(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open the Create curve dropdown and choose Bridge Curve")]
fn open_dropdown_choose_bridge(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}

#[when("the user invoke Bridge Curve and select the interpolation spline near its right end")]
#[when("the user invoke Bridge Curve and select the left interpolation spline")]
fn invoke_and_select_fit_spline(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}

#[when("the user click the spline near its right end")]
fn click_fit_spline_right_end(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}

#[when("the user select the control-vertex spline near its left end")]
fn select_control_spline_left(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}

#[when("the user select the left line near its right endpoint")]
fn select_left_line_right(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}

#[when("the user select the right line near its left endpoint")]
fn select_right_line_left(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}

#[when("the user click the lower-left arc near its left end")]
fn click_lower_left_arc(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}

#[when("the user click the opposite side of that same arc")]
fn click_opposite_side_same_arc(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}

#[when("the user select the distinct upper-right arc")]
#[when("the user click the distinct upper-right arc near its left end")]
fn select_upper_right_arc_left(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}

#[when("the user invoke Bridge Curve and select the lower arc near its right end")]
fn invoke_and_select_lower_arc_right(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}

#[when("the user select the upper arc near its right end")]
fn select_upper_arc_right(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}

#[when("the user dismiss the constraint chooser and press Ctrl+Z")]
#[when("the user press Ctrl+Z after the recorded chooser dismissal")]
fn dismiss_and_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[when("the user inspect the first join glyph context menu")]
fn inspect_first_join_glyph_menu(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}
