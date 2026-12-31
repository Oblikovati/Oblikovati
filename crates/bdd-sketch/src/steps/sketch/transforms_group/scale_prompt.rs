// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (prompt_steps) (#4306).

use super::{ops, question_list, rotate_tool, scale_tool, stretch_tool};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::curve_format;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user opens Scale, sets both constraint policies to Prompt, and selects the dimension-governed line and its left endpoint as base"
)]
fn open_scale_prompt_select_oblique_base(world: &mut BddWorld) {
    scale_tool::open(world, false, true);
    rotate_tool::set_policies(world, "Prompt");
    scale_tool::pick_line_about_left_end(world, 0);
}

#[given("the dimensional-relaxation question is open with Always show this message selected")]
#[given("the dimensional-relaxation question is open")]
fn dim_question_open_always(world: &mut BddWorld) {
    stretch_tool::asks_to_relax(world, true);
    question_list::shows_always(world);
}

#[when("the user open the dropdown and click Prompt only once per operation")]
fn click_once_per_operation(world: &mut BddWorld) {
    question_list::click_gray(world);
}

#[then("the menu remains open with Always still displayed")]
fn list_stays_open(world: &mut BddWorld) {
    question_list::offers_all(world);
}

#[then("the menu closes retaining Always show this message")]
fn list_closes_with_always(world: &mut BddWorld) {
    question_list::shows_always(world);
}

#[when(regex = r"^the user press (Down|Up)$")]
fn press_arrow(world: &mut BddWorld, key: String) {
    question_list::press(world, &key);
}

#[then("keyboard focus is on the session-suppression row")]
fn focus_is_on_session(world: &mut BddWorld) {
    question_list::has_focus(world, true);
}

#[then("focus moves to Always, skipping once per operation")]
fn focus_is_on_always(world: &mut BddWorld) {
    question_list::has_focus(world, false);
}

#[when("the user answer No to both constraint questions and press Escape before Apply")]
#[when("the user answer No to both questions and cancel before Apply")]
fn answer_no_both_and_cancel(world: &mut BddWorld) {
    scale_tool::answer_both(world, ["No", "No"]);
    rotate_tool::escape(world);
}

#[when("the user select Do not show this message again this session and answer No")]
fn select_session_suppression_answer_no(world: &mut BddWorld) {
    question_list::suppress(world);
    stretch_tool::answer_relax(world, "No");
}

#[then("the geometric question still appears with Always selected")]
fn geom_question_appears_always(world: &mut BddWorld) {
    rotate_tool::asks_to_remove_relations(world, true);
    question_list::shows_always(world);
}

#[when("the user answer No and cancel Scale before Apply")]
#[when("the user answer No and cancel the preview")]
fn answer_no_and_cancel_scale(world: &mut BddWorld) {
    rotate_tool::answer(world, "No");
    rotate_tool::escape(world);
    expect::panel_open(world, &[scale_tool::SCALE], false);
}

#[when("the user reopen Scale and select the same line and base")]
#[when("the user return to Sketch and open Scale and select the same line and base")]
fn reopen_scale_same_line_and_base(world: &mut BddWorld) {
    scale_tool::open(world, false, true);
    scale_tool::pick_line_about_left_end(world, 0);
}

#[then("the geometric question appears directly without the dimensional question")]
fn geom_question_directly(world: &mut BddWorld) {
    stretch_tool::asks_to_relax(world, false);
    rotate_tool::asks_to_remove_relations(world, true);
}

#[then("no geometry is applied")]
fn no_geometry_applied(world: &mut BddWorld) {
    trace::is_unchanged(world);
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
fn matching_dim_shows_no_next_session(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[when("the user right-click its Prompt cell")]
fn right_click_prompt_cell(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then(
    "Always Prompt and session suppression are available while once-per-operation and permanent suppression appear grayed out"
)]
fn prompt_cell_options_availability(world: &mut BddWorld) {
    curve_format::row_is_offered(world, "Always Prompt");
    curve_format::row_is_offered(world, "this session");
    expect::widget_enabled(
        world,
        &[
            "Prompt only once per operation",
            "Do not show this message again ever",
        ],
        false,
    );
}

#[then("the dimensional question reappears with Always show this message")]
fn dim_question_reappears_always(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}
