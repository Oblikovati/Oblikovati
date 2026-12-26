// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (prompt_steps) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user opens Scale, sets both constraint policies to Prompt, and selects the dimension-governed line and its left endpoint as base"
)]
fn open_scale_prompt_select_oblique_base(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Scale");
}

#[given("the dimensional-relaxation question is open with Always show this message selected")]
#[given("the dimensional-relaxation question is open")]
fn dim_question_open_always(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Scale");
}

#[when("the user open the dropdown and click Prompt only once per operation")]
fn click_once_per_operation(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("the menu remains open with Always still displayed")]
#[then("the menu closes retaining Always show this message")]
fn retains_always_displayed(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user press Down")]
#[when("the user press Up")]
fn noop_keyboard_nav(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("keyboard focus is on the session-suppression row")]
#[then("focus moves to Always, skipping once per operation")]
fn keyboard_skips_once_per_op(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user answer No to both constraint questions and press Escape before Apply")]
#[when("the user answer No to both questions and cancel before Apply")]
fn answer_no_both_and_cancel(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[when("the user select Do not show this message again this session and answer No")]
fn select_session_suppression_answer_no(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the geometric question still appears with Always selected")]
fn geom_question_appears_always(_world: &mut BddWorld) {
    expect::not_implemented("the geometric question still appears with Always selected");
}

#[when("the user answer No and cancel Scale before Apply")]
#[when("the user answer No and cancel the preview")]
fn answer_no_and_cancel_scale(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[when("the user reopen Scale and select the same line and base")]
#[when("the user return to Sketch and open Scale and select the same line and base")]
fn reopen_scale_same_line_and_base(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the geometric question appears directly without the dimensional question")]
fn geom_question_directly(_world: &mut BddWorld) {
    expect::not_implemented(
        "the geometric question appears directly without the dimensional question",
    );
}

#[then("no geometry is applied")]
fn no_geometry_applied(_world: &mut BddWorld) {
    expect::not_implemented("no geometry is applied");
}

#[when("the user open Tools Application Options Prompts and enter r then e then l in search")]
fn open_app_options_prompts_search_rel(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[when(
    "the user right-click the dimensional question Prompt cell, choose Always Prompt, and click Apply and Close"
)]
#[when("the user choose Always Prompt and click Apply and Close")]
fn restore_always_prompt_apply_close(world: &mut BddWorld) {
    ops::click_ui(world, "Apply");
}

#[given(
    "the user chooses session suppression on the dimensional question, answers No to both constraint questions and cancels Scale"
)]
fn setup_session_suppressed_dim_prompt(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the dimensional question is suppressed for the running session")]
fn dim_question_is_suppressed(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the matching dimensional question shows response No and prompt Next Session")]
fn matching_dim_shows_no_next_session(_world: &mut BddWorld) {
    expect::not_implemented(
        "the matching dimensional question shows response No and prompt Next Session",
    );
}

#[when("the user right-click its Prompt cell")]
fn right_click_prompt_cell(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then(
    "Always Prompt and session suppression are available while once-per-operation and permanent suppression appear grayed out"
)]
fn prompt_cell_options_availability(_world: &mut BddWorld) {
    expect::not_implemented(
        "Always Prompt and session suppression are available while once-per-operation and permanent suppression appear grayed out",
    );
}

#[then("the dimensional question reappears with Always show this message")]
fn dim_question_reappears_always(_world: &mut BddWorld) {
    expect::not_implemented("the dimensional question reappears with Always show this message");
}
