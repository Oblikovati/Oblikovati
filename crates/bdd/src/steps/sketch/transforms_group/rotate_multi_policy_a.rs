// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch rotate (multi_policy_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user opens Rotate with Copy, Precise Input and optimization off")]
fn open_rotate_all_off(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[when("the diagonal and horizontal line are selected by separate ordinary clicks")]
fn select_diagonal_and_horizontal(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("both remain highlighted while Select is active")]
fn both_highlighted_select_active(_world: &mut BddWorld) {
    expect::not_implemented("both remain highlighted while Select is active");
}

#[when(
    "the diagonal's lower endpoint is supplied as the common center and the constraint prompt is answered Yes"
)]
fn diag_lower_center_and_yes(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[when("keys 9 and 0 and slash are entered separately")]
fn enter_9_0_slash(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("90/ is red and Apply is disabled")]
fn expr_90_slash_red_disabled(_world: &mut BddWorld) {
    expect::not_implemented("90/ is red and Apply is disabled");
}

#[when("2 is appended")]
fn append_2(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("90/2 is valid and Apply is enabled with a changed paired-source preview")]
fn expr_90_2_valid_preview(_world: &mut BddWorld) {
    expect::not_implemented(
        "90/2 is valid and Apply is enabled with a changed paired-source preview",
    );
}

#[given(
    "the user selects both lines, chooses the diagonal's lower endpoint as center and answers Yes to the constraint prompt"
)]
fn setup_select_both_center_yes(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user enters 90/2 in Angle, leaving a valid two-source preview")]
fn setup_enter_90_over_2(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Apply then Done are clicked")]
fn apply_then_done(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("the vertical and rising-diagonal result remains")]
fn vertical_and_rising_diagonal(_world: &mut BddWorld) {
    expect::not_implemented("the vertical and rising-diagonal result remains");
}

#[then("both prior source positions return together")]
#[then("the previous visible fixture is restored")]
fn both_prior_sources_return(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("both rotated positions return together")]
fn both_rotated_positions_return(_world: &mut BddWorld) {
    expect::not_implemented("both rotated positions return together");
}

#[given("the connected rectangle has perpendicular relations")]
fn connected_rect_has_perp(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Rotate has Copy, Precise Input and optimization off")]
fn rotate_options_all_off(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("both constraint policies are set to Always")]
fn policies_set_always(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[when("the rectangle upper edge and its left-endpoint center are selected")]
#[when("the same edge and center are selected")]
fn rect_upper_edge_and_left_center(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("Angle entry becomes available without a question")]
fn angle_available_no_question(_world: &mut BddWorld) {
    expect::not_implemented("Angle entry becomes available without a question");
}

#[when("individual keys enter 15 and Apply then Done are clicked")]
fn enter_15_apply_done(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then(
    "the upper edge remains visibly sloping while the other rectangle sides keep their prior positions"
)]
fn upper_edge_sloping_others_unchanged(_world: &mut BddWorld) {
    expect::not_implemented(
        "the upper edge remains visibly sloping while the other rectangle sides keep their prior positions",
    );
}

#[then("the upper edge returns to its horizontal position")]
fn upper_edge_returns_horizontal(_world: &mut BddWorld) {
    expect::not_implemented("the upper edge returns to its horizontal position");
}

#[given(
    "the user applies a 15-degree rotation to the upper edge under both Always policies, closes Rotate and undoes the rotation"
)]
fn setup_always_15_undo(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("reopened Rotate retains both Always policies")]
fn reopened_retains_always(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("only dimensional relaxation is set to If No Equation")]
fn dim_policy_if_no_equation(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[when("individual keys enter 15 and Apply is clicked")]
fn enter_15_and_apply(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("Rotate returns to geometry selection without a question or error")]
fn rotate_returns_geom_no_question_error(_world: &mut BddWorld) {
    expect::not_implemented("Rotate returns to geometry selection without a question or error");
}

#[then("the upper edge has the sloping result")]
fn upper_edge_has_sloping_result(_world: &mut BddWorld) {
    expect::not_implemented("the upper edge has the sloping result");
}
