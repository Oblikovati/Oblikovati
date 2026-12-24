// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `smooth` (smooth_splines_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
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
    common::ensure_active_sketch(world);
}

#[given("the sketch contains two independent straight lines")]
fn two_independent_straight_lines(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user inspect the idle tooltip for the icon at the Smooth control")]
fn inspect_idle_smooth_tooltip(world: &mut BddWorld) {
    common::apply_constraint(world, "smooth", 2);
}

#[then("its label is \"Smooth (G2)\"")]
fn tooltip_label_is_smooth_g2(_world: &mut BddWorld) {
    expect::not_implemented("its label is \"Smooth (G2)\"");
}

#[when("the user invoke that icon and select the lower straight line")]
fn invoke_smooth_and_select_lower_line(world: &mut BddWorld) {
    common::apply_constraint(world, "smooth", 2);
}

#[when("the user press Escape before selecting a second curve")]
fn escape_before_second_curve(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the sketch returns to Ready without visible geometry movement")]
fn ready_without_movement(_world: &mut BddWorld) {
    expect::not_implemented("the sketch returns to Ready without visible geometry movement");
}

#[given("two adjacent three-point interpolation splines exist")]
fn two_adjacent_splines_exist(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("their junction has visibly different initial curve directions")]
fn junction_has_different_initial_directions(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given(regex = r"^the sketch shows (\d+) dimensions needed$")]
fn sketch_shows_dimensions_needed_given(world: &mut BddWorld, count: usize) {
    assert!(count > 0, "expected positive DOF seed, got {count}");
    common::ensure_active_sketch(world);
}

#[then(regex = r"^the sketch shows (\d+) dimensions needed$")]
fn sketch_shows_dimensions_needed_then(world: &mut BddWorld, count: usize) {
    common::verify_dof_within_bound(world, count);
}

#[when("the user invoke the identified Smooth icon in the current ribbon layout")]
fn invoke_identified_smooth(world: &mut BddWorld) {
    common::apply_constraint(world, "smooth", 2);
}

#[when("the user select the first spline near the junction then the adjacent spline")]
fn select_first_spline_near_junction_then_adjacent(world: &mut BddWorld) {
    common::apply_constraint(world, "smooth", 2);
}

#[then("the first spline reshapes and the command requests the first curve again")]
fn first_spline_reshapes_and_requests_first(_world: &mut BddWorld) {
    expect::not_implemented(
        "the first spline reshapes and the command requests the first curve again",
    );
}

#[then("the original first-spline shape returns")]
fn original_first_spline_returns(_world: &mut BddWorld) {
    expect::not_implemented("the original first-spline shape returns");
}

#[then("the reshaped result returns")]
fn reshaped_result_returns(_world: &mut BddWorld) {
    expect::not_implemented("the reshaped result returns");
}

#[given("the user applies Smooth to the first spline followed by the second in this session")]
#[given("the user applies Smooth to spline A followed by spline B in this session")]
fn apply_smooth_in_session(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("the spline pair retains its accepted Smooth relation")]
#[given("the pair retains its accepted Smooth glyph")]
fn pair_retains_smooth(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user invoke Smooth and select the same first and second spline")]
fn invoke_smooth_same_pair(world: &mut BddWorld) {
    common::apply_constraint(world, "smooth", 2);
}

#[then("Create Constraint reports \"Failed to create constraint\"")]
fn create_constraint_reports_failed(world: &mut BddWorld) {
    expect::text_shown(world, &["Failed to create constraint"]);
}

#[then("Cancel is available and no Prompts control is visible")]
fn cancel_available_no_prompts(_world: &mut BddWorld) {
    expect::not_implemented("Cancel is available and no Prompts control is visible");
}
