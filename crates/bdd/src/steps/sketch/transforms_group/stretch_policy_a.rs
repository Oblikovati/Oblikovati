// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (policy_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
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
fn endpoint_remains_active_no_error(_world: &mut BddWorld) {
    expect::not_implemented("endpoint-entry remains active without an error dialog");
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
fn no_accepted_transition_or_change(_world: &mut BddWorld) {
    expect::not_implemented("no accepted transition or changed edge position is established");
}

#[when("both policies are restored to Prompt and Escape is pressed")]
fn restore_prompt_and_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Stretch closes with the prior visible geometry")]
fn stretch_closes_prior_geometry(_world: &mut BddWorld) {
    expect::not_implemented("Stretch closes with the prior visible geometry");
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
fn returns_geom_no_question(_world: &mut BddWorld) {
    expect::not_implemented("Stretch returns to geometry selection without a question or error");
}

#[then("the rectangle upper edge is retained at the higher visible row")]
fn upper_edge_higher(_world: &mut BddWorld) {
    expect::not_implemented("the rectangle upper edge is retained at the higher visible row");
}

#[then("its sides extend upward while its bottom stays at the prior visible row")]
fn sides_extend_bottom_stays(_world: &mut BddWorld) {
    expect::not_implemented(
        "its sides extend upward while its bottom stays at the prior visible row",
    );
}

#[when("Done and Undo are invoked")]
fn done_and_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the prior visible rectangle returns")]
#[then("the earlier connected rectangle returns")]
fn prior_rect_returns(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given(
    "the user opens Stretch with Precise Input off and optimization on, selects dimensional Always and geometric Never, stretches the upper edge 5 mm upward, finishes and undoes the edit"
)]
fn setup_always_never_undone(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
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
fn always_never_remain(_world: &mut BddWorld) {
    expect::not_implemented("Always and Never remain selected");
}

#[when("If No Equation is selected before fresh edge and base selection")]
fn if_no_eq_fresh_select(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("Stretch returns to geometry selection with the taller visible rectangle")]
fn returns_geom_taller_rect(_world: &mut BddWorld) {
    expect::not_implemented(
        "Stretch returns to geometry selection with the taller visible rectangle",
    );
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
fn geom_question_appears(_world: &mut BddWorld) {
    expect::not_implemented("the geometric constraint removal question appears");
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
fn geom_resumes_higher_extended(_world: &mut BddWorld) {
    expect::not_implemented(
        "geometry selection resumes with the upper edge higher and side boundaries extended",
    );
}
