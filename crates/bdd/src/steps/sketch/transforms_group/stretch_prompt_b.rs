// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (prompt_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user chooses to suppress the dimensional question for this session, answers No and cancels the pending operation"
)]
fn setup_suppress_no_cancel(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the dimensional question is suppressed for this session")]
fn dim_question_suppressed_session(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Tools Application Options Prompts is opened")]
fn open_app_options_prompts(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[when("r then e then l are entered separately in the search")]
fn enter_r_e_l_search(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the relaxation row shows response No and frequency Next Session")]
fn relaxation_row_no_next_session(_world: &mut BddWorld) {
    expect::not_implemented("the relaxation row shows response No and frequency Next Session");
}

#[when("Always Prompt is selected from its Prompt-column menu")]
#[when("Alt+A applies the setting")]
fn select_always_prompt_apply(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("OK changes to Close and Apply is disabled")]
fn ok_changes_close_apply_disabled(_world: &mut BddWorld) {
    expect::not_implemented("OK changes to Close and Apply is disabled");
}

#[when("Alt+F4 closes Options and a fresh Stretch selects the same line and base")]
fn close_options_and_fresh_stretch(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the dimensional question returns with Always show this message")]
fn dim_question_returns_always(_world: &mut BddWorld) {
    expect::not_implemented("the dimensional question returns with Always show this message");
}

#[when("No is clicked and Escape is pressed")]
fn no_clicked_and_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the original pair and displayed 98.766 spacing remain")]
fn original_pair_and_98_remain(_world: &mut BddWorld) {
    expect::not_implemented("the original pair and displayed 98.766 spacing remain");
}

#[then("no endpoint is accepted in this verification")]
fn no_endpoint_accepted(_world: &mut BddWorld) {
    expect::not_implemented("no endpoint is accepted in this verification");
}
