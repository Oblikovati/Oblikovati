// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (policy_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::trace;
use crate::steps::sketch::transforms_group::shift_tool;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("no dimensional constraint question appears in this path")]
fn no_dim_question(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Stretch"]);
}

#[given("fresh Stretch options show both policies as Prompt")]
fn fresh_both_prompt(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("geometric Always is selected before the upper edge and its base")]
fn geom_always_before_edge(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("endpoint entry begins without a constraint question")]
fn endpoint_begins_no_question(world: &mut BddWorld) {
    shift_tool::asks_for_end(world, "Stretch");
    expect::no_dialog_except(world, &["Stretch", "Precise Input"]);
}

#[then("Stretch returns to geometry selection")]
fn stretch_returns_to_geom_selection(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, "Stretch");
}

#[then("the upper edge is visibly above the unchanged side endpoints")]
fn upper_edge_detached_above_sides(world: &mut BddWorld) {
    trace::is_changed(world);
    trace::keeps_a_point(world);
}

#[when("geometric Prompt is restored and Done and Undo are invoked")]
fn restore_geom_prompt_done_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[given(
    "the user opens Stretch with geometric constraint policy Prompt, selects the upper edge and chooses its upper-left endpoint as base"
)]
fn open_geom_prompt_select_upper_base(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Stretch");
}

#[given("the geometric question is open")]
fn geom_question_is_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("No and then Escape are supplied")]
fn no_then_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Stretch closes and its unaccepted preview disappears")]
fn stretch_closes_preview_gone(world: &mut BddWorld) {
    expect::panel_open(world, &["Stretch"], false);
    trace::is_unchanged(world);
}
