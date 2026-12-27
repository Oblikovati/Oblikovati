// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (policy_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Scale expanded options initially show both policies Prompt")]
fn scale_expanded_both_prompt(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("both are changed to Never")]
fn both_changed_to_never(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[when("the upper horizontal line and its left endpoint are selected")]
fn select_upper_line_and_left_end(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("the upper line previews a longer rightward span")]
fn upper_line_previews_longer(_world: &mut BddWorld) {
    expect::not_implemented("the upper line previews a longer rightward span");
}

#[then("the gap annotation remains 25 plus or minus 1")]
fn gap_annotation_remains_25(_world: &mut BddWorld) {
    expect::not_implemented("the gap annotation remains 25 plus or minus 1");
}

#[then("the operation is accepted without a question or error and the factor clears")]
fn op_accepted_factor_clears(_world: &mut BddWorld) {
    expect::not_implemented(
        "the operation is accepted without a question or error and the factor clears",
    );
}

#[then("the longer upper line remains")]
fn longer_upper_line_remains(_world: &mut BddWorld) {
    expect::not_implemented("the longer upper line remains");
}

#[then("the shorter span and original annotation layout return")]
fn shorter_span_returns(_world: &mut BddWorld) {
    expect::not_implemented("the shorter span and original annotation layout return");
}

#[given("Scale is open with the dimension-governed oblique line visible")]
fn scale_open_oblique_visible(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Scale");
}

#[when("the user expand settings and set both constraint policies to Never")]
fn expand_and_set_never(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[when("the user select the oblique line and its left endpoint as base")]
#[when("the user select the dimension-governed line and its left endpoint as base")]
#[when("the user select the line and its left endpoint as base")]
fn select_oblique_and_left_end(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("the preview is displaced and retains the displayed dimension values")]
fn preview_displaced_retains_dims(_world: &mut BddWorld) {
    expect::not_implemented("the preview is displaced and retains the displayed dimension values");
}

#[then("no question or error appears and the factor clears")]
fn no_question_factor_clears(_world: &mut BddWorld) {
    expect::not_implemented("no question or error appears and the factor clears");
}

#[then("the displaced line remains with approximately its original visible span")]
fn displaced_line_approx_original_span(_world: &mut BddWorld) {
    expect::not_implemented(
        "the displaced line remains with approximately its original visible span",
    );
}

#[when("the user restore both policies to Prompt and click Done")]
#[when("the user restore Prompt policies and click Done")]
fn user_restore_prompt_and_done(world: &mut BddWorld) {
    ops::click_ui(world, "Done");
}

#[then("the displaced result remains")]
fn displaced_result_remains(_world: &mut BddWorld) {
    expect::not_implemented("the displaced result remains");
}

#[then("the line and annotations return to their original position")]
#[then("the original line and annotations return")]
#[then("Scale closes and the original line and annotations are restored")]
#[then("the line returns to its original location")]
#[then("the original visible geometry remains")]
fn oblique_original_position_returns(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given(
    "the dimension-governed oblique line with 30 mm and expression-linked 60 mm components is visible"
)]
fn oblique_30_60_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user set both constraint policies to Always")]
fn set_both_always(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("the settled initial zero preview is nearly collapsed")]
fn initial_zero_preview_collapsed(_world: &mut BddWorld) {
    expect::not_implemented("the settled initial zero preview is nearly collapsed");
}

#[when("the user enter 2 and click Apply")]
fn enter_2_and_click_apply(world: &mut BddWorld) {
    ops::click_ui(world, "Apply");
}

#[then("the factor clears without a question or error")]
fn factor_clears_no_error(_world: &mut BddWorld) {
    expect::not_implemented("the factor clears without a question or error");
}

#[then("the retained line displays dimensions 60 and 120 and driven length 134.164")]
#[then(
    "the factor clears and the doubled line displays dimensions 60 and 120 and driven length 134.164"
)]
fn doubled_line_displays_60_120_134(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the 120 annotation no longer shows the former expression marker")]
#[then("the 120 annotation lacks the former expression marker")]
fn annotation_120_no_fx(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the doubled result remains")]
fn doubled_result_remains(_world: &mut BddWorld) {
    expect::not_implemented("the doubled result remains");
}

#[then("the original line and expression-marked 60 annotation return")]
fn original_line_and_fx_60_return(_world: &mut BddWorld) {
    expect::not_implemented("the original line and expression-marked 60 annotation return");
}

#[given("Scale uses Prompt for both constraint policies")]
fn scale_uses_prompt_both(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("a question asks whether existing dimensions should be relaxed if necessary")]
fn dim_question_appears(_world: &mut BddWorld) {
    expect::not_implemented(
        "a question asks whether existing dimensions should be relaxed if necessary",
    );
}
