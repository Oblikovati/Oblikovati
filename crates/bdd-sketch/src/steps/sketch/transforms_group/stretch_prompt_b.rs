// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (prompt_steps part b) (#4306).

use super::stretch_tool::STRETCH;
use super::{ops, prompts_page, question_list, shift_tool, stretch_tool};
use crate::steps::sketch::dimensions_group::annotation;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user chooses to suppress the dimensional question for this session, answers No and cancels the pending operation"
)]
fn setup_suppress_no_cancel(world: &mut BddWorld) {
    question_list::suppress(world);
    stretch_tool::answer_relax(world, "No");
    ops::tap_key(world, "Escape");
    shift_tool::ended_unchanged(world, STRETCH);
}

#[given("the dimensional question is suppressed for this session")]
fn dim_question_suppressed_session(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
    stretch_tool::pick_upper_line(world);
    stretch_tool::is_at_end_point(world);
    ops::tap_key(world, "Escape");
    shift_tool::ended_unchanged(world, STRETCH);
}

#[when("Tools Application Options Prompts is opened")]
fn open_app_options_prompts(world: &mut BddWorld) {
    prompts_page::open(world);
}

#[when("r then e then l are entered separately in the search")]
fn enter_r_e_l_search(world: &mut BddWorld) {
    prompts_page::search_rel(world);
}

#[then("the relaxation row shows response No and frequency Next Session")]
fn relaxation_row_no_next_session(world: &mut BddWorld) {
    prompts_page::is_suppressed(world);
}

#[when("Always Prompt is selected from its Prompt-column menu")]
fn select_always_prompt(world: &mut BddWorld) {
    prompts_page::open_menu(world);
    prompts_page::choose_always(world);
}

#[when("Alt+A applies the setting")]
fn apply_prompt_with_key(world: &mut BddWorld) {
    prompts_page::apply_with_key(world);
}

#[then("OK changes to Close and Apply is disabled")]
fn ok_changes_close_apply_disabled(world: &mut BddWorld) {
    prompts_page::is_applied(world);
}

#[when("Alt+F4 closes Options and a fresh Stretch selects the same line and base")]
fn close_options_and_fresh_stretch(world: &mut BddWorld) {
    prompts_page::close_with_key(world);
    stretch_tool::open(world, false, true);
    stretch_tool::pick_upper_line(world);
}

#[then("the dimensional question returns with Always show this message")]
fn dim_question_returns_always(world: &mut BddWorld) {
    stretch_tool::asks_to_relax(world, true);
    question_list::shows_always(world);
}

#[when("No is clicked and Escape is pressed")]
fn no_clicked_and_escape(world: &mut BddWorld) {
    stretch_tool::answer_relax(world, "No");
    ops::tap_key(world, "Escape");
}

#[then("the original pair and displayed 98.766 spacing remain")]
fn original_pair_and_98_remain(world: &mut BddWorld) {
    trace::is_unchanged(world);
    annotation::shown(world, &["98.766"]);
}

#[then("no endpoint is accepted in this verification")]
fn no_endpoint_accepted(world: &mut BddWorld) {
    trace::is_unchanged(world);
}
