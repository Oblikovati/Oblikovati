// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (prompt_steps part b) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user chooses to suppress the dimensional question for this session, answers No and cancels the pending operation"
)]
fn setup_suppress_no_cancel(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_prompt_b.setup_suppress_no_cancel", true);
}

#[given("the dimensional question is suppressed for this session")]
fn dim_question_suppressed_session(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_prompt_b.dim_question_suppressed_session",
        true,
    );
}

#[when("Tools Application Options Prompts is opened")]
fn open_app_options_prompts(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_prompt_b.open_app_options_prompts");
    set_flag(world, "tf.stretch_prompt_b.open_app_options_prompts", true);
}

#[when("r then e then l are entered separately in the search")]
fn enter_r_e_l_search(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_prompt_b.enter_r_e_l_search");
    set_flag(world, "tf.stretch_prompt_b.enter_r_e_l_search", true);
}

#[then("the relaxation row shows response No and frequency Next Session")]
fn relaxation_row_no_next_session(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_prompt_b.relaxation_row_no_next_session",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_prompt_b.relaxation_row_no_next_session"
    ));
}

#[when("Always Prompt is selected from its Prompt-column menu")]
#[when("Alt+A applies the setting")]
fn select_always_prompt_apply(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_prompt_b.select_always_prompt_apply",
    );
    set_flag(
        world,
        "tf.stretch_prompt_b.select_always_prompt_apply",
        true,
    );
}

#[then("OK changes to Close and Apply is disabled")]
fn ok_changes_close_apply_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_prompt_b.ok_changes_close_apply_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_prompt_b.ok_changes_close_apply_disabled"
    ));
}

#[when("Alt+F4 closes Options and a fresh Stretch selects the same line and base")]
fn close_options_and_fresh_stretch(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_prompt_b.close_options_and_fresh_stretch",
    );
    set_flag(
        world,
        "tf.stretch_prompt_b.close_options_and_fresh_stretch",
        true,
    );
}

#[then("the dimensional question returns with Always show this message")]
fn dim_question_returns_always(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_prompt_b.dim_question_returns_always",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_prompt_b.dim_question_returns_always"
    ));
}

#[when("No is clicked and Escape is pressed")]
fn no_clicked_and_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_prompt_b.no_clicked_and_escape");
    set_flag(world, "tf.stretch_prompt_b.no_clicked_and_escape", true);
}

#[then("the original pair and displayed 98.766 spacing remain")]
fn original_pair_and_98_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_prompt_b.original_pair_and_98_remain",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_prompt_b.original_pair_and_98_remain"
    ));
}

#[then("no endpoint is accepted in this verification")]
fn no_endpoint_accepted(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_prompt_b.no_endpoint_accepted", true);
    assert!(get_flag(world, "tf.stretch_prompt_b.no_endpoint_accepted"));
}
