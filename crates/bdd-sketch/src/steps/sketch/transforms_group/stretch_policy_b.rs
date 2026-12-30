// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (policy_steps part b) (#4306).

use super::{
    ops, rotate_tool, shift_tool,
    stretch_tool::{self, STRETCH},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("no dimensional constraint question appears in this path")]
fn no_dim_question(world: &mut BddWorld) {
    stretch_tool::asks_to_relax(world, false);
    expect::no_dialog_except(world, &[STRETCH]);
}

#[given("fresh Stretch options show both policies as Prompt")]
fn fresh_both_prompt(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
    rotate_tool::show_policies(world);
    for policy in [rotate_tool::DIMENSIONS, rotate_tool::RELATIONS] {
        expect::field_value(world, policy, "Prompt");
    }
}

#[when("geometric Always is selected before the upper edge and its base")]
fn geom_always_before_edge(world: &mut BddWorld) {
    rotate_tool::set_policy(world, rotate_tool::RELATIONS, "Always");
    stretch_tool::pick_upper_edge(world);
}

#[then("endpoint entry begins without a constraint question")]
fn endpoint_begins_no_question(world: &mut BddWorld) {
    stretch_tool::is_at_end_point(world);
}

#[then("Stretch returns to geometry selection")]
fn stretch_returns_to_geom_selection(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, STRETCH);
}

#[then("the upper edge is visibly above the unchanged side endpoints")]
fn upper_edge_detached_above_sides(world: &mut BddWorld) {
    shift_tool::is_moved(world);
    stretch_tool::went_up(world);
}

#[when("geometric Prompt is restored and Done and Undo are invoked")]
fn restore_geom_prompt_done_undo(world: &mut BddWorld) {
    rotate_tool::set_policy(world, rotate_tool::RELATIONS, "Prompt");
    stretch_tool::finish(world);
    ops::undo(world);
}

#[given(
    "the user opens Stretch with geometric constraint policy Prompt, selects the upper edge and chooses its upper-left endpoint as base"
)]
fn open_geom_prompt_select_upper_base(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
    rotate_tool::set_policy(world, rotate_tool::RELATIONS, "Prompt");
    stretch_tool::pick_upper_edge(world);
}

#[given("the geometric question is open")]
fn geom_question_is_open(world: &mut BddWorld) {
    rotate_tool::asks_to_remove_relations(world, true);
}

#[when("No and then Escape are supplied")]
fn no_then_escape(world: &mut BddWorld) {
    rotate_tool::answer(world, "No");
    ops::tap_key(world, "Escape");
}

#[then("Stretch closes and its unaccepted preview disappears")]
fn stretch_closes_preview_gone(world: &mut BddWorld) {
    shift_tool::ended_unchanged(world, STRETCH);
}
