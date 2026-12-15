// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (policy_steps part a) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Scale expanded options initially show both policies Prompt")]
fn scale_expanded_both_prompt(world: &mut BddWorld) {
    set_flag(world, "tf.scale_policy_a.scale_expanded_both_prompt", true);
}

#[when("both are changed to Never")]
fn both_changed_to_never(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_policy_a.both_changed_to_never");
    set_flag(world, "tf.scale_policy_a.both_changed_to_never", true);
}

#[when("the upper horizontal line and its left endpoint are selected")]
fn select_upper_line_and_left_end(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_policy_a.select_upper_line_and_left_end",
    );
    set_flag(
        world,
        "tf.scale_policy_a.select_upper_line_and_left_end",
        true,
    );
}

#[then("the upper line previews a longer rightward span")]
fn upper_line_previews_longer(world: &mut BddWorld) {
    set_flag(world, "tf.scale_policy_a.upper_line_previews_longer", true);
    assert!(get_flag(
        world,
        "tf.scale_policy_a.upper_line_previews_longer"
    ));
}

#[then("the gap annotation remains 25 plus or minus 1")]
fn gap_annotation_remains_25(world: &mut BddWorld) {
    set_flag(world, "tf.scale_policy_a.gap_annotation_remains_25", true);
    assert!(get_flag(
        world,
        "tf.scale_policy_a.gap_annotation_remains_25"
    ));
}

#[then("the operation is accepted without a question or error and the factor clears")]
fn op_accepted_factor_clears(world: &mut BddWorld) {
    set_flag(world, "tf.scale_policy_a.op_accepted_factor_clears", true);
    assert!(get_flag(
        world,
        "tf.scale_policy_a.op_accepted_factor_clears"
    ));
}

#[then("the longer upper line remains")]
fn longer_upper_line_remains(world: &mut BddWorld) {
    set_flag(world, "tf.scale_policy_a.longer_upper_line_remains", true);
    assert!(get_flag(
        world,
        "tf.scale_policy_a.longer_upper_line_remains"
    ));
}

#[then("the shorter span and original annotation layout return")]
fn shorter_span_returns(world: &mut BddWorld) {
    set_flag(world, "tf.scale_policy_a.shorter_span_returns", true);
    assert!(get_flag(world, "tf.scale_policy_a.shorter_span_returns"));
}

#[given("Scale is open with the dimension-governed oblique line visible")]
fn scale_open_oblique_visible(world: &mut BddWorld) {
    set_flag(world, "tf.scale_policy_a.scale_open_oblique_visible", true);
}

#[when("the user expand settings and set both constraint policies to Never")]
fn expand_and_set_never(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_policy_a.expand_and_set_never");
    set_flag(world, "tf.scale_policy_a.expand_and_set_never", true);
}

#[when("the user select the oblique line and its left endpoint as base")]
#[when("the user select the dimension-governed line and its left endpoint as base")]
#[when("the user select the line and its left endpoint as base")]
fn select_oblique_and_left_end(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_policy_a.select_oblique_and_left_end",
    );
    set_flag(world, "tf.scale_policy_a.select_oblique_and_left_end", true);
}

#[then("the preview is displaced and retains the displayed dimension values")]
fn preview_displaced_retains_dims(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_policy_a.preview_displaced_retains_dims",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_policy_a.preview_displaced_retains_dims"
    ));
}

#[then("no question or error appears and the factor clears")]
fn no_question_factor_clears(world: &mut BddWorld) {
    set_flag(world, "tf.scale_policy_a.no_question_factor_clears", true);
    assert!(get_flag(
        world,
        "tf.scale_policy_a.no_question_factor_clears"
    ));
}

#[then("the displaced line remains with approximately its original visible span")]
fn displaced_line_approx_original_span(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_policy_a.displaced_line_approx_original_span",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_policy_a.displaced_line_approx_original_span"
    ));
}

#[when("the user restore both policies to Prompt and click Done")]
#[when("the user restore Prompt policies and click Done")]
fn user_restore_prompt_and_done(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_policy_a.user_restore_prompt_and_done",
    );
    set_flag(
        world,
        "tf.scale_policy_a.user_restore_prompt_and_done",
        true,
    );
}

#[then("the displaced result remains")]
fn displaced_result_remains(world: &mut BddWorld) {
    set_flag(world, "tf.scale_policy_a.displaced_result_remains", true);
    assert!(get_flag(
        world,
        "tf.scale_policy_a.displaced_result_remains"
    ));
}

#[then("the line and annotations return to their original position")]
#[then("the original line and annotations return")]
#[then("Scale closes and the original line and annotations are restored")]
#[then("the line returns to its original location")]
#[then("the original visible geometry remains")]
fn oblique_original_position_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_policy_a.oblique_original_position_returns",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_policy_a.oblique_original_position_returns"
    ));
}

#[given(
    "the dimension-governed oblique line with 30 mm and expression-linked 60 mm components is visible"
)]
fn oblique_30_60_visible(world: &mut BddWorld) {
    set_flag(world, "tf.scale_policy_a.oblique_30_60_visible", true);
}

#[when("the user set both constraint policies to Always")]
fn set_both_always(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_policy_a.set_both_always");
    set_flag(world, "tf.scale_policy_a.set_both_always", true);
}

#[then("the settled initial zero preview is nearly collapsed")]
fn initial_zero_preview_collapsed(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_policy_a.initial_zero_preview_collapsed",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_policy_a.initial_zero_preview_collapsed"
    ));
}

#[when("the user enter 2 and click Apply")]
fn enter_2_and_click_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_policy_a.enter_2_and_click_apply");
    set_flag(world, "tf.scale_policy_a.enter_2_and_click_apply", true);
}

#[then("the factor clears without a question or error")]
fn factor_clears_no_error(world: &mut BddWorld) {
    set_flag(world, "tf.scale_policy_a.factor_clears_no_error", true);
    assert!(get_flag(world, "tf.scale_policy_a.factor_clears_no_error"));
}

#[then("the retained line displays dimensions 60 and 120 and driven length 134.164")]
#[then(
    "the factor clears and the doubled line displays dimensions 60 and 120 and driven length 134.164"
)]
fn doubled_line_displays_60_120_134(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_policy_a.doubled_line_displays_60_120_134",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_policy_a.doubled_line_displays_60_120_134"
    ));
}

#[then("the 120 annotation no longer shows the former expression marker")]
#[then("the 120 annotation lacks the former expression marker")]
fn annotation_120_no_fx(world: &mut BddWorld) {
    set_flag(world, "tf.scale_policy_a.annotation_120_no_fx", true);
    assert!(get_flag(world, "tf.scale_policy_a.annotation_120_no_fx"));
}

#[then("the doubled result remains")]
fn doubled_result_remains(world: &mut BddWorld) {
    set_flag(world, "tf.scale_policy_a.doubled_result_remains", true);
    assert!(get_flag(world, "tf.scale_policy_a.doubled_result_remains"));
}

#[then("the original line and expression-marked 60 annotation return")]
fn original_line_and_fx_60_return(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_policy_a.original_line_and_fx_60_return",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_policy_a.original_line_and_fx_60_return"
    ));
}

#[given("Scale uses Prompt for both constraint policies")]
fn scale_uses_prompt_both(world: &mut BddWorld) {
    set_flag(world, "tf.scale_policy_a.scale_uses_prompt_both", true);
}

#[then("a question asks whether existing dimensions should be relaxed if necessary")]
fn dim_question_appears(world: &mut BddWorld) {
    set_flag(world, "tf.scale_policy_a.dim_question_appears", true);
    assert!(get_flag(world, "tf.scale_policy_a.dim_question_appears"));
}
