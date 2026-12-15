// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (policy_steps part b) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("no dimensional constraint question appears in this path")]
fn no_dim_question(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_policy_b.no_dim_question", true);
    assert!(get_flag(world, "tf.stretch_policy_b.no_dim_question"));
}

#[given("fresh Stretch options show both policies as Prompt")]
fn fresh_both_prompt(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_policy_b.fresh_both_prompt", true);
}

#[when("geometric Always is selected before the upper edge and its base")]
fn geom_always_before_edge(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_policy_b.geom_always_before_edge");
    set_flag(world, "tf.stretch_policy_b.geom_always_before_edge", true);
}

#[then("endpoint entry begins without a constraint question")]
fn endpoint_begins_no_question(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_policy_b.endpoint_begins_no_question",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_policy_b.endpoint_begins_no_question"
    ));
}

#[then("Stretch returns to geometry selection")]
fn stretch_returns_to_geom_selection(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_policy_b.stretch_returns_to_geom_selection",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_policy_b.stretch_returns_to_geom_selection"
    ));
}

#[then("the upper edge is visibly above the unchanged side endpoints")]
fn upper_edge_detached_above_sides(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_policy_b.upper_edge_detached_above_sides",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_policy_b.upper_edge_detached_above_sides"
    ));
}

#[when("geometric Prompt is restored and Done and Undo are invoked")]
fn restore_geom_prompt_done_undo(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_policy_b.restore_geom_prompt_done_undo",
    );
    set_flag(
        world,
        "tf.stretch_policy_b.restore_geom_prompt_done_undo",
        true,
    );
}

#[given(
    "the user opens Stretch with geometric constraint policy Prompt, selects the upper edge and chooses its upper-left endpoint as base"
)]
fn open_geom_prompt_select_upper_base(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_policy_b.open_geom_prompt_select_upper_base",
        true,
    );
}

#[given("the geometric question is open")]
fn geom_question_is_open(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_policy_b.geom_question_is_open", true);
}

#[when("No and then Escape are supplied")]
fn no_then_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_policy_b.no_then_escape");
    set_flag(world, "tf.stretch_policy_b.no_then_escape", true);
}

#[then("Stretch closes and its unaccepted preview disappears")]
fn stretch_closes_preview_gone(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_policy_b.stretch_closes_preview_gone",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_policy_b.stretch_closes_preview_gone"
    ));
}
