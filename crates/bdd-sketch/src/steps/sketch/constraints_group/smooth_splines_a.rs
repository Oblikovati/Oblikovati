// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `smooth` (smooth_splines_a) Cucumber steps (#4306).

use super::{common, relation_flow, relation_tool, smooth_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::line_tool;
use crate::steps::sketch::pick;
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
    line_tool::curve(world, 1);
    relation_flow::has(world, smooth_tool::TOOL, 0);
}

#[when("the user inspect the idle tooltip for the icon at the Smooth control")]
fn inspect_idle_smooth_tooltip(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    smooth_tool::hover_button(world);
}

#[then("its label is \"Smooth (G2)\"")]
fn tooltip_label_is_smooth_g2(world: &mut BddWorld) {
    expect::text_shown(world, &[smooth_tool::LABEL, "curvature-continuous"]);
}

#[when("the user invoke that icon and select the lower straight line")]
fn invoke_smooth_and_select_lower_line(world: &mut BddWorld) {
    relation_tool::open(world, smooth_tool::TOOL);
    let height = |number| line_tool::ends(world, number)[0][1];
    let lower = line_tool::curve(world, usize::from(height(1) < height(0)));
    pick::click(world, lower);
}

#[when("the user press Escape before selecting a second curve")]
fn escape_before_second_curve(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the sketch returns to Ready without visible geometry movement")]
fn ready_without_movement(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_unchanged(world);
}

#[given("two adjacent three-point interpolation splines exist")]
fn two_adjacent_splines_exist(world: &mut BddWorld) {
    smooth_tool::look(world);
    relation_flow::has(world, smooth_tool::TOOL, 0);
}

#[given("their junction has visibly different initial curve directions")]
fn junction_has_different_initial_directions(world: &mut BddWorld) {
    smooth_tool::has_corner(world, true);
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
    smooth_tool::hover_button(world);
    expect::text_shown(world, &["curvature-continuous"]);
}

#[when("the user select the first spline near the junction then the adjacent spline")]
fn select_first_spline_near_junction_then_adjacent(world: &mut BddWorld) {
    smooth_tool::relate(world);
}

#[then("the first spline reshapes and the command requests the first curve again")]
fn first_spline_reshapes_and_requests_first(world: &mut BddWorld) {
    smooth_tool::is_smooth(world, 0);
    smooth_tool::asks_again(world);
}

#[then("the original first-spline shape returns")]
fn original_first_spline_returns(world: &mut BddWorld) {
    trace::is_unchanged(world);
    relation_flow::has(world, smooth_tool::TOOL, 0);
}

#[then("the reshaped result returns")]
fn reshaped_result_returns(world: &mut BddWorld) {
    trace::came_back(world);
    smooth_tool::is_related(world);
}

#[given("the user applies Smooth to the first spline followed by the second in this session")]
#[given("the user applies Smooth to spline A followed by spline B in this session")]
fn apply_smooth_in_session(world: &mut BddWorld) {
    smooth_tool::relate_and_leave(world);
}

#[given("the spline pair retains its accepted Smooth relation")]
#[given("the pair retains its accepted Smooth glyph")]
fn pair_retains_smooth(world: &mut BddWorld) {
    smooth_tool::is_related(world);
    smooth_tool::has_corner(world, false);
}

#[when("the user invoke Smooth and select the same first and second spline")]
fn invoke_smooth_same_pair(world: &mut BddWorld) {
    smooth_tool::select(world, 2);
}

#[then("Create Constraint reports \"Failed to create constraint\"")]
fn create_constraint_reports_failed(world: &mut BddWorld) {
    expect::text_shown(world, &["Create Constraint", "Failed to create constraint"]);
}

#[then("Cancel is available and no Prompts control is visible")]
fn cancel_available_no_prompts(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Cancel"], true);
    expect::text_absent(world, &["Prompts"]);
}
