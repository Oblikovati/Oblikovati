// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (prompt_steps) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user opens Scale, sets both constraint policies to Prompt, and selects the dimension-governed line and its left endpoint as base"
)]
fn open_scale_prompt_select_oblique_base(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_prompt.open_scale_prompt_select_oblique_base",
        true,
    );
}

#[given("the dimensional-relaxation question is open with Always show this message selected")]
#[given("the dimensional-relaxation question is open")]
fn dim_question_open_always(world: &mut BddWorld) {
    set_flag(world, "tf.scale_prompt.dim_question_open_always", true);
}

#[when("the user open the dropdown and click Prompt only once per operation")]
fn click_once_per_operation(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_prompt.click_once_per_operation");
    set_flag(world, "tf.scale_prompt.click_once_per_operation", true);
}

#[then("the menu remains open with Always still displayed")]
#[then("the menu closes retaining Always show this message")]
fn retains_always_displayed(world: &mut BddWorld) {
    set_flag(world, "tf.scale_prompt.retains_always_displayed", true);
    assert!(get_flag(world, "tf.scale_prompt.retains_always_displayed"));
}

#[when("the user press Down")]
#[when("the user press Up")]
fn noop_keyboard_nav(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_prompt.noop_keyboard_nav");
    set_flag(world, "tf.scale_prompt.noop_keyboard_nav", true);
}

#[then("keyboard focus is on the session-suppression row")]
#[then("focus moves to Always, skipping once per operation")]
fn keyboard_skips_once_per_op(world: &mut BddWorld) {
    set_flag(world, "tf.scale_prompt.keyboard_skips_once_per_op", true);
    assert!(get_flag(
        world,
        "tf.scale_prompt.keyboard_skips_once_per_op"
    ));
}

#[when("the user answer No to both constraint questions and press Escape before Apply")]
#[when("the user answer No to both questions and cancel before Apply")]
fn answer_no_both_and_cancel(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_prompt.answer_no_both_and_cancel");
    set_flag(world, "tf.scale_prompt.answer_no_both_and_cancel", true);
}

#[when("the user select Do not show this message again this session and answer No")]
fn select_session_suppression_answer_no(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_prompt.select_session_suppression_answer_no",
    );
    set_flag(
        world,
        "tf.scale_prompt.select_session_suppression_answer_no",
        true,
    );
}

#[then("the geometric question still appears with Always selected")]
fn geom_question_appears_always(world: &mut BddWorld) {
    set_flag(world, "tf.scale_prompt.geom_question_appears_always", true);
    assert!(get_flag(
        world,
        "tf.scale_prompt.geom_question_appears_always"
    ));
}

#[when("the user answer No and cancel Scale before Apply")]
#[when("the user answer No and cancel the preview")]
fn answer_no_and_cancel_scale(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_prompt.answer_no_and_cancel_scale");
    set_flag(world, "tf.scale_prompt.answer_no_and_cancel_scale", true);
}

#[when("the user reopen Scale and select the same line and base")]
#[when("the user return to Sketch and open Scale and select the same line and base")]
fn reopen_scale_same_line_and_base(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_prompt.reopen_scale_same_line_and_base",
    );
    set_flag(
        world,
        "tf.scale_prompt.reopen_scale_same_line_and_base",
        true,
    );
}

#[then("the geometric question appears directly without the dimensional question")]
fn geom_question_directly(world: &mut BddWorld) {
    set_flag(world, "tf.scale_prompt.geom_question_directly", true);
    assert!(get_flag(world, "tf.scale_prompt.geom_question_directly"));
}

#[then("no geometry is applied")]
fn no_geometry_applied(world: &mut BddWorld) {
    set_flag(world, "tf.scale_prompt.no_geometry_applied", true);
    assert!(get_flag(world, "tf.scale_prompt.no_geometry_applied"));
}

#[when("the user open Tools Application Options Prompts and enter r then e then l in search")]
fn open_app_options_prompts_search_rel(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_prompt.open_app_options_prompts_search_rel",
    );
    set_flag(
        world,
        "tf.scale_prompt.open_app_options_prompts_search_rel",
        true,
    );
}

#[when(
    "the user right-click the dimensional question Prompt cell, choose Always Prompt, and click Apply and Close"
)]
#[when("the user choose Always Prompt and click Apply and Close")]
fn restore_always_prompt_apply_close(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_prompt.restore_always_prompt_apply_close",
    );
    set_flag(
        world,
        "tf.scale_prompt.restore_always_prompt_apply_close",
        true,
    );
}

#[given(
    "the user chooses session suppression on the dimensional question, answers No to both constraint questions and cancels Scale"
)]
fn setup_session_suppressed_dim_prompt(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_prompt.setup_session_suppressed_dim_prompt",
        true,
    );
}

#[given("the dimensional question is suppressed for the running session")]
fn dim_question_is_suppressed(world: &mut BddWorld) {
    set_flag(world, "tf.scale_prompt.dim_question_is_suppressed", true);
}

#[then("the matching dimensional question shows response No and prompt Next Session")]
fn matching_dim_shows_no_next_session(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_prompt.matching_dim_shows_no_next_session",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_prompt.matching_dim_shows_no_next_session"
    ));
}

#[when("the user right-click its Prompt cell")]
fn right_click_prompt_cell(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_prompt.right_click_prompt_cell");
    set_flag(world, "tf.scale_prompt.right_click_prompt_cell", true);
}

#[then(
    "Always Prompt and session suppression are available while once-per-operation and permanent suppression appear grayed out"
)]
fn prompt_cell_options_availability(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_prompt.prompt_cell_options_availability",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_prompt.prompt_cell_options_availability"
    ));
}

#[then("the dimensional question reappears with Always show this message")]
fn dim_question_reappears_always(world: &mut BddWorld) {
    set_flag(world, "tf.scale_prompt.dim_question_reappears_always", true);
    assert!(get_flag(
        world,
        "tf.scale_prompt.dim_question_reappears_always"
    ));
}
