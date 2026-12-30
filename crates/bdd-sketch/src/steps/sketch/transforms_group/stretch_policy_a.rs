// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (policy_steps part a) (#4306).

use super::{
    ops, rotate_state, rotate_tool, shift_tool,
    stretch_tool::{self, STRETCH},
};
use crate::steps::{
    expect,
    sketch::{relation_checks, trace},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("precise input is off and both constraint policies are Never")]
fn precise_off_both_never(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
    rotate_tool::set_policies(world, "Never");
}

#[when("the rectangle upper edge and its upper-left base are selected")]
#[when("the rectangle upper edge and upper-left base are selected")]
fn select_upper_edge_and_base(world: &mut BddWorld) {
    stretch_tool::pick_upper_edge(world);
}

#[when("a point 5 mm above the base is clicked")]
fn click_5mm_above_base(world: &mut BddWorld) {
    shift_tool::pick_end(world, stretch_tool::UPWARD);
}

#[then("endpoint-entry remains active without an error dialog")]
fn endpoint_remains_active_no_error(world: &mut BddWorld) {
    stretch_tool::is_at_end_point(world);
    rotate_state::is_at(world, 0);
}

#[when("dimensional Always is selected during that pending stage and the target is clicked")]
fn dim_always_during_pending(world: &mut BddWorld) {
    rotate_tool::set_policy(world, rotate_tool::DIMENSIONS, "Always");
    shift_tool::pick_end(world, stretch_tool::UPWARD);
}

#[when("then If No Equation is selected and the target is clicked")]
fn if_no_eq_during_pending(world: &mut BddWorld) {
    rotate_tool::set_policy(world, rotate_tool::DIMENSIONS, "If No Equation");
    shift_tool::pick_end(world, stretch_tool::UPWARD);
}

#[then("no accepted transition or changed edge position is established")]
fn no_accepted_transition_or_change(world: &mut BddWorld) {
    stretch_tool::is_at_end_point(world);
    rotate_state::is_at(world, 0);
}

#[when("both policies are restored to Prompt and Escape is pressed")]
fn restore_prompt_and_escape(world: &mut BddWorld) {
    rotate_tool::set_policies(world, "Prompt");
    ops::tap_key(world, "Escape");
}

#[then("Stretch closes with the prior visible geometry")]
fn stretch_closes_prior_geometry(world: &mut BddWorld) {
    shift_tool::ended_unchanged(world, STRETCH);
}

#[given("fresh Stretch has precise input off and optimization on")]
fn fresh_stretch_no_precise_opt_on(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
}

#[when("dimensional Always and geometric Never are selected before the edge")]
fn select_always_never_before_edge(world: &mut BddWorld) {
    rotate_tool::set_policy(world, rotate_tool::DIMENSIONS, "Always");
    rotate_tool::set_policy(world, rotate_tool::RELATIONS, "Never");
}

#[then("Stretch returns to geometry selection without a question or error")]
fn returns_geom_no_question(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, STRETCH);
    expect::no_dialog_except(world, &[STRETCH]);
}

#[then("the rectangle upper edge is retained at the higher visible row")]
fn upper_edge_higher(world: &mut BddWorld) {
    stretch_tool::moved_with_joints(world);
    stretch_tool::went_up(world);
}

#[then("its sides extend upward while its bottom stays at the prior visible row")]
fn sides_extend_bottom_stays(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
    trace::keeps_a_point(world);
}

#[when("Done and Undo are invoked")]
fn done_and_undo(world: &mut BddWorld) {
    stretch_tool::finish(world);
    ops::undo(world);
}

#[then("the prior visible rectangle returns")]
#[then("the earlier connected rectangle returns")]
fn prior_rect_returns(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
}

#[given(
    "the user opens Stretch with Precise Input off and optimization on, selects dimensional Always and geometric Never, stretches the upper edge 5 mm upward, finishes and undoes the edit"
)]
fn setup_always_never_undone(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
    rotate_tool::set_policy(world, rotate_tool::DIMENSIONS, "Always");
    rotate_tool::set_policy(world, rotate_tool::RELATIONS, "Never");
    stretch_tool::pick_upper_edge(world);
    shift_tool::pick_end(world, stretch_tool::UPWARD);
    stretch_tool::moved_with_joints(world);
    stretch_tool::finish(world);
    stretch_tool::undo_trial(world);
}

#[given("the preceding accepted Always/Never result has been undone")]
fn preceding_undone(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
    stretch_tool::is_closed(world);
}

#[when("Stretch reopens and its options expand")]
fn reopen_and_expand(world: &mut BddWorld) {
    shift_tool::open(world, STRETCH);
    rotate_tool::show_policies(world);
}

#[then("Always and Never remain selected")]
fn always_never_remain(world: &mut BddWorld) {
    expect::field_value(world, rotate_tool::DIMENSIONS, "Always");
    expect::field_value(world, rotate_tool::RELATIONS, "Never");
}

#[when("If No Equation is selected before fresh edge and base selection")]
fn if_no_eq_fresh_select(world: &mut BddWorld) {
    rotate_tool::set_policy(world, rotate_tool::DIMENSIONS, "If No Equation");
    stretch_tool::pick_upper_edge(world);
}

#[then("Stretch returns to geometry selection with the taller visible rectangle")]
fn returns_geom_taller_rect(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, STRETCH);
    stretch_tool::moved_with_joints(world);
}

#[when("both Prompt choices are restored and Done and Undo are invoked")]
fn restore_prompt_done_undo(world: &mut BddWorld) {
    rotate_tool::set_policies(world, "Prompt");
    stretch_tool::finish(world);
    ops::undo(world);
}

#[given("fresh Stretch has both policies set to Prompt and optimization enabled")]
fn fresh_prompt_opt_on(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
    rotate_tool::set_policies(world, "Prompt");
}

#[then("the geometric constraint removal question appears")]
fn geom_question_appears(world: &mut BddWorld) {
    rotate_tool::asks_to_remove_relations(world, true);
}

#[when("its preference list is opened and Always show this message retained")]
fn retain_always_show(world: &mut BddWorld) {
    ops::click_ui(world, "Always show this message");
    relation_checks::offers_four_choices(world);
    ops::click_ui(world, "Always show this message");
}

#[when("No is selected and a point 5 mm above the base is clicked")]
fn no_and_5mm_above(world: &mut BddWorld) {
    stretch_tool::decline(world);
    shift_tool::pick_end(world, stretch_tool::UPWARD);
}

#[then("geometry selection resumes with the upper edge higher and side boundaries extended")]
fn geom_resumes_higher_extended(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, STRETCH);
    stretch_tool::moved_with_joints(world);
}
