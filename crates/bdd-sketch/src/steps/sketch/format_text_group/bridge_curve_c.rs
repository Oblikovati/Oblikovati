// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `bridge-curve` (#4306).

use super::bridge_tool::{
    self, ARCS, CONTROL_SPLINE, End, FIT_SPLINE, LEFT_LINE, LOWER_ARC, RIGHT_LINE, SPLINES,
    UPPER_ARC,
};
use super::ops;
use crate::steps::expect;
use crate::steps::sketch::{pick, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user select the projected spline near its upper endpoint at (40, 20) mm")]
fn select_projected_spline(world: &mut BddWorld) {
    bridge_tool::click(world, FIT_SPLINE, End::Right);
}

#[then("Ready returns with a new connector and both projected sources remain visible")]
fn ready_with_projected_connector(world: &mut BddWorld) {
    bridge_tool::connects(world, [(LOWER_ARC, End::Left), (FIT_SPLINE, End::Right)]);
    bridge_tool::keeps_sources(world, "arc");
    bridge_tool::keeps_sources(world, "spline");
}

#[then("the new connector disappears and both projected sources remain")]
fn projected_connector_disappears(world: &mut BddWorld) {
    bridge_tool::is_there(world, false);
    trace::is_unchanged(world);
}

#[given(
    regex = r"^a (?:writable )?copy of `(fixtures/cad/bridge-curve/[^`]+\.opd)` is open with (Sketch1|Sketch2) being edited$"
)]
fn open_bridge_fixture(world: &mut BddWorld, fixture: String, sketch_name: String) {
    ops::open_fixture_on_sketch(world, &fixture, &sketch_name);
}

#[given("the reconstructed interpolation and control-vertex splines are visible")]
fn splines_visible(world: &mut BddWorld) {
    for source in [FIT_SPLINE, CONTROL_SPLINE] {
        bridge_tool::end_place(world, source, End::Left);
    }
}

#[given("the two horizontal lines have a visible gap between their facing endpoints")]
fn separated_lines_visible(world: &mut BddWorld) {
    let left = bridge_tool::end_place(world, LEFT_LINE, End::Right);
    let right = bridge_tool::end_place(world, RIGHT_LINE, End::Left);
    assert_eq!(left[1], right[1], "lines: expected one height");
    assert!(
        left[0] < right[0],
        "lines: expected a gap, got {left:?} and {right:?}"
    );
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
    bridge_tool::start(world);
}

#[given("Bridge Curve has accepted the lower-left arc near its left end as its first source")]
fn bridge_accepted_lower_left_arc(world: &mut BddWorld) {
    bridge_tool::start(world);
    bridge_tool::click(world, LOWER_ARC, End::Left);
    bridge_tool::asks_for_second(world);
}

#[given("the user selects the lower arc near its left end and selects it again")]
fn select_lower_arc_twice(world: &mut BddWorld) {
    bridge_accepted_lower_left_arc(world);
    bridge_tool::click(world, LOWER_ARC, End::Left);
}

#[given("Bridge Curve still requests a second curve")]
fn bridge_still_requests_second(world: &mut BddWorld) {
    bridge_tool::asks_for_second(world);
    trace::is_unchanged(world);
}

#[given(
    "the user creates and accepts a bridge from the fit-point spline near its right end to the control-point spline near its left end in this session"
)]
fn create_spline_bridge_in_session(world: &mut BddWorld) {
    bridge_tool::draw(world, SPLINES);
}

#[given("the user creates a bridge between the left ends of the two arcs in this session")]
#[given(
    "the user creates a bridge between the left ends of the lower and upper arcs in this session"
)]
fn create_left_arc_bridge_in_session(world: &mut BddWorld) {
    bridge_tool::draw(world, ARCS);
}

#[when("the user open the Create curve dropdown and choose Bridge Curve")]
fn open_dropdown_choose_bridge(world: &mut BddWorld) {
    bridge_tool::start_from_list(world);
}

#[when("the user invoke Bridge Curve and select the interpolation spline near its right end")]
#[when("the user invoke Bridge Curve and select the left interpolation spline")]
fn invoke_and_select_fit_spline(world: &mut BddWorld) {
    bridge_tool::start(world);
    bridge_tool::click(world, FIT_SPLINE, End::Right);
}

#[when("the user click the spline near its right end")]
fn click_fit_spline_right_end(world: &mut BddWorld) {
    bridge_tool::click(world, FIT_SPLINE, End::Right);
}

#[when("the user select the control-vertex spline near its left end")]
fn select_control_spline_left(world: &mut BddWorld) {
    bridge_tool::click(world, CONTROL_SPLINE, End::Left);
}

#[when("the user select the left line near its right endpoint")]
fn select_left_line_right(world: &mut BddWorld) {
    bridge_tool::click(world, LEFT_LINE, End::Right);
}

#[when("the user select the right line near its left endpoint")]
fn select_right_line_left(world: &mut BddWorld) {
    bridge_tool::click(world, RIGHT_LINE, End::Left);
}

#[when("the user click the lower-left arc near its left end")]
fn click_lower_left_arc(world: &mut BddWorld) {
    bridge_tool::click(world, LOWER_ARC, End::Left);
}

#[when("the user click the opposite side of that same arc")]
fn click_opposite_side_same_arc(world: &mut BddWorld) {
    bridge_tool::click(world, LOWER_ARC, End::Right);
}

#[when("the user select the distinct upper-right arc")]
#[when("the user click the distinct upper-right arc near its left end")]
fn select_upper_right_arc_left(world: &mut BddWorld) {
    bridge_tool::click(world, UPPER_ARC, End::Left);
}

#[when("the user invoke Bridge Curve and select the lower arc near its right end")]
fn invoke_and_select_lower_arc_right(world: &mut BddWorld) {
    bridge_tool::start(world);
    bridge_tool::click(world, LOWER_ARC, End::Right);
}

#[when("the user select the upper arc near its right end")]
fn select_upper_arc_right(world: &mut BddWorld) {
    bridge_tool::click(world, UPPER_ARC, End::Right);
}

#[when("the user dismiss the constraint chooser and press Ctrl+Z")]
#[when("the user press Ctrl+Z after the recorded chooser dismissal")]
fn dismiss_and_undo(world: &mut BddWorld) {
    expect::menu_open(world, false);
    ops::undo(world);
}

#[when("the user inspect the first join glyph context menu")]
fn inspect_first_join_glyph_menu(world: &mut BddWorld) {
    pick::right_click_glyph(world, "Smooth constraint", None);
}
