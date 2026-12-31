// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (policy_steps part b) (#4306).

use super::{ops, question_list, rotate_tool, scale_tool, stretch_tool};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user answer No")]
fn user_answer_no(world: &mut BddWorld) {
    stretch_tool::answer_relax(world, "No");
}

#[then("a second question asks whether constraints to other geometry should be removed")]
fn geom_question_appears(world: &mut BddWorld) {
    rotate_tool::asks_to_remove_relations(world, true);
}

#[when("the user answer No and replace the selected factor with 2")]
fn answer_no_replace_with_2(world: &mut BddWorld) {
    rotate_tool::answer(world, "No");
    scale_tool::enter(world, &["2"]);
}

#[then(
    "the factor clears and the displaced result retains the original displayed dimension values"
)]
fn factor_clears_displaced_retains_dims(world: &mut BddWorld) {
    scale_tool::line_is_displaced(world);
    scale_tool::shows_first_dimensions(world);
}

#[when("the user click Done and undo")]
fn user_click_done_and_undo(world: &mut BddWorld) {
    scale_tool::finish(world);
    ops::undo(world);
}

#[when("the user answer Yes to relaxing dimensions and No to removing geometric constraints")]
fn answer_yes_dim_no_geom(world: &mut BddWorld) {
    scale_tool::answer_both(world, ["Yes", "No"]);
}

#[when("the user replace the selected factor with 2 and click Apply")]
fn replace_factor_2_and_apply(world: &mut BddWorld) {
    scale_tool::enter(world, &["2"]);
    rotate_tool::apply(world);
}

#[given("Scale uses Prompt constraint policies with the dimension-governed line selected")]
fn scale_prompt_oblique_selected(world: &mut BddWorld) {
    scale_tool::open(world, false, true);
    rotate_tool::set_policies(world, "Prompt");
    rotate_tool::pick_lines(world, &[0]);
}

#[when(
    "the user choose its left endpoint as base and open the dimensional-question message dropdown"
)]
fn choose_left_base_open_dim_dropdown(world: &mut BddWorld) {
    scale_tool::pick_left_end(world, 0);
    stretch_tool::asks_to_relax(world, true);
    question_list::open(world);
}

#[then(
    "four alternatives cover always, once per operation, this session, and permanent suppression"
)]
#[then("the same four alternatives are visible")]
fn four_alternatives_visible(world: &mut BddWorld) {
    question_list::offers_all(world);
}

#[when("the user keep Always show this message and answer No to dimensional relaxation")]
fn keep_always_answer_no_dim(world: &mut BddWorld) {
    question_list::keep_always(world);
    stretch_tool::answer_relax(world, "No");
}

#[when("the user open the geometric-question message dropdown")]
fn open_geom_dropdown(world: &mut BddWorld) {
    rotate_tool::asks_to_remove_relations(world, true);
    question_list::open(world);
}

#[when("the user keep Always show this message and answer Yes to geometric constraint removal")]
fn keep_always_answer_yes_geom(world: &mut BddWorld) {
    question_list::keep_always(world);
    rotate_tool::answer(world, "Yes");
}
