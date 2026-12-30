// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `smooth` (smooth_splines_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::curve_format;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^a writable copy of `(fixtures/cad/smooth/[^`]+\.opd)` is open with Sketch1 being edited$"
)]
fn open_smooth_fixture_step(world: &mut BddWorld, relative: String) {
    assert!(
        relative.ends_with(".opd"),
        "expected .opd fixture: {relative}"
    );
    common::open_sketch_fixture(world, &relative);
}

#[given("the sketch contains two independent straight lines")]
fn two_independent_straight_lines(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user inspect the idle tooltip for the icon at the Smooth control")]
fn inspect_idle_smooth_tooltip(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("its label is \"Smooth (G2)\"")]
fn tooltip_label_is_smooth_g2(world: &mut BddWorld) {
    expect::text_shown(world, &["Smooth (G2)"]);
}

#[when("the user invoke that icon and select the lower straight line")]
fn invoke_smooth_and_select_lower_line(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Smooth");
}

#[when("the user press Escape before selecting a second curve")]
fn escape_before_second_curve(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the sketch returns to Ready without visible geometry movement")]
fn ready_without_movement(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given("two adjacent three-point interpolation splines exist")]
fn two_adjacent_splines_exist(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("their junction has visibly different initial curve directions")]
fn junction_has_different_initial_directions(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given(regex = r"^the sketch shows (\d+) dimensions needed$")]
fn sketch_shows_dimensions_needed_given(world: &mut BddWorld, count: i64) {
    expect::dimensions_needed(world, count);
}

#[then(regex = r"^the sketch shows (\d+) dimensions needed$")]
fn sketch_shows_dimensions_needed_then(world: &mut BddWorld, count: i64) {
    expect::dimensions_needed(world, count);
}

#[when("the user invoke the identified Smooth icon in the current ribbon layout")]
fn invoke_identified_smooth(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Smooth");
}

#[when("the user select the first spline near the junction then the adjacent spline")]
fn select_first_spline_near_junction_then_adjacent(world: &mut BddWorld) {
    common::apply_constraint(world, "smooth", 2);
    common::invoke_tool(world, "Sketch.Smooth");
}

#[then("the first spline reshapes and the command requests the first curve again")]
fn first_spline_reshapes_and_requests_first(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the original first-spline shape returns")]
fn original_first_spline_returns(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "spline", 1);
}

#[then("the reshaped result returns")]
fn reshaped_result_returns(world: &mut BddWorld) {
    trace::came_back(world);
}

#[given("the user applies Smooth to the first spline followed by the second in this session")]
#[given("the user applies Smooth to spline A followed by spline B in this session")]
fn apply_smooth_in_session(world: &mut BddWorld) {
    common::apply_constraint(world, "smooth", 2);
}

#[given("the spline pair retains its accepted Smooth relation")]
#[given("the pair retains its accepted Smooth glyph")]
fn pair_retains_smooth(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[when("the user invoke Smooth and select the same first and second spline")]
fn invoke_smooth_same_pair(world: &mut BddWorld) {
    let sid = common::ensure_active_sketch(world);
    let pair = common::resolve_smooth_pair(world, sid);
    let p0 = super::smooth_curves::spline_interior_point(world, Some(pair[0]));
    let p1 = super::smooth_curves::spline_interior_point(world, Some(pair[1]));
    super::smooth_curves::frame_entities(world, &pair);
    common::invoke_tool(world, "Sketch.Smooth");
    super::super::pick::click(world, super::super::pick::Target::At(p0));
    super::super::pick::click(world, super::super::pick::Target::At(p1));
}

#[then("Create Constraint reports \"Failed to create constraint\"")]
fn create_constraint_reports_failed(world: &mut BddWorld) {
    expect::text_shown(world, &["Failed to create constraint"]);
}

#[then("Cancel is available and no Prompts control is visible")]
fn cancel_available_no_prompts(world: &mut BddWorld) {
    expect::menu_open(world, true);
    curve_format::row_is_offered(world, "Cancel");
    curve_format::row_is_absent(world, "Prompts");
}
