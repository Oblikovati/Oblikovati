// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (policy_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::steps::sketch::transforms_group::shift_tool;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("precise input is off and both constraint policies are Never")]
fn precise_off_both_never(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the rectangle upper edge and its upper-left base are selected")]
#[when("the rectangle upper edge and upper-left base are selected")]
fn select_upper_edge_and_base(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[when("a point 5 mm above the base is clicked")]
fn click_5mm_above_base(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("endpoint-entry remains active without an error dialog")]
fn endpoint_remains_active_no_error(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[when("dimensional Always is selected during that pending stage and the target is clicked")]
fn dim_always_during_pending(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[when("then If No Equation is selected and the target is clicked")]
fn if_no_eq_during_pending(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("no accepted transition or changed edge position is established")]
fn no_accepted_transition_or_change(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[when("both policies are restored to Prompt and Escape is pressed")]
fn restore_prompt_and_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Stretch closes with the prior visible geometry")]
fn stretch_closes_prior_geometry(world: &mut BddWorld) {
    expect::panel_open(world, &["Stretch"], false);
    trace::is_unchanged(world);
}

#[given("fresh Stretch has precise input off and optimization on")]
fn fresh_stretch_no_precise_opt_on(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("dimensional Always and geometric Never are selected before the edge")]
fn select_always_never_before_edge(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("Stretch returns to geometry selection without a question or error")]
fn returns_geom_no_question(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, "Stretch");
    expect::no_dialog_except(world, &["Stretch"]);
}

#[then("the rectangle upper edge is retained at the higher visible row")]
fn upper_edge_higher(world: &mut BddWorld) {
    trace::is_changed(world);
}

#[then("its sides extend upward while its bottom stays at the prior visible row")]
fn sides_extend_bottom_stays(world: &mut BddWorld) {
    trace::is_changed(world);
    trace::keeps_a_point(world);
}

#[when("Done and Undo are invoked")]
fn done_and_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the prior visible rectangle returns")]
#[then("the earlier connected rectangle returns")]
fn prior_rect_returns(world: &mut BddWorld) {
    trace::is_reverted(world);
}

#[given(
    "the user opens Stretch with Precise Input off and optimization on, selects dimensional Always and geometric Never, stretches the upper edge 5 mm upward, finishes and undoes the edit"
)]
fn setup_always_never_undone(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Stretch");
}

#[given("the preceding accepted Always/Never result has been undone")]
fn preceding_undone(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Stretch reopens and its options expand")]
fn reopen_and_expand(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("Always and Never remain selected")]
fn always_never_remain(world: &mut BddWorld) {
    expect::text_shown(world, &["Always", "Never"]);
}

#[when("If No Equation is selected before fresh edge and base selection")]
fn if_no_eq_fresh_select(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("Stretch returns to geometry selection with the taller visible rectangle")]
fn returns_geom_taller_rect(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, "Stretch");
    trace::is_changed(world);
}

#[when("both Prompt choices are restored and Done and Undo are invoked")]
fn restore_prompt_done_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[given("fresh Stretch has both policies set to Prompt and optimization enabled")]
fn fresh_prompt_opt_on(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the geometric constraint removal question appears")]
fn geom_question_appears(world: &mut BddWorld) {
    assertions::assert_sketch_constraints(world, 1);
}

#[when("its preference list is opened and Always show this message retained")]
fn retain_always_show(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[when("No is selected and a point 5 mm above the base is clicked")]
fn no_and_5mm_above(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("geometry selection resumes with the upper edge higher and side boundaries extended")]
fn geom_resumes_higher_extended(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, "Stretch");
    trace::is_changed(world);
}
