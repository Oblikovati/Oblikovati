// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (policy_steps part a) (#4306).

use super::{drawn_curves, rotate_state, rotate_tool, scale_tool, stretch_tool};
use crate::steps::{
    expect,
    sketch::{dimensions_group::annotation, trace},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Scale expanded options initially show both policies Prompt")]
fn scale_expanded_both_prompt(world: &mut BddWorld) {
    scale_tool::open(world, false, true);
    rotate_tool::show_policies(world);
    for policy in [rotate_tool::DIMENSIONS, rotate_tool::RELATIONS] {
        expect::field_value(world, policy, "Prompt");
    }
}

#[when("both are changed to Never")]
fn both_changed_to_never(world: &mut BddWorld) {
    rotate_tool::set_policies(world, "Never");
}

#[when("the upper horizontal line and its left endpoint are selected")]
fn select_upper_line_and_left_end(world: &mut BddWorld) {
    scale_tool::pick_line_about_left_end(world, 1);
}

#[then("the upper line previews a longer rightward span")]
fn upper_line_previews_longer(world: &mut BddWorld) {
    scale_tool::preview_is_drawn(world, 2.0, true);
}

#[then("the gap annotation remains 25 plus or minus 1")]
fn gap_annotation_remains_25(world: &mut BddWorld) {
    annotation::shown(world, &["25"]);
}

#[then("the operation is accepted without a question or error and the factor clears")]
fn op_accepted_factor_clears(world: &mut BddWorld) {
    scale_tool::is_scaled(world, 2.0);
    scale_tool::is_blank(world);
}

#[then("the longer upper line remains")]
fn longer_upper_line_remains(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[then("the shorter span and original annotation layout return")]
fn shorter_span_returns(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
    annotation::shown(world, &["25"]);
}

#[given("Scale is open with the dimension-governed oblique line visible")]
fn scale_open_oblique_visible(world: &mut BddWorld) {
    scale_tool::open(world, false, true);
    scale_tool::shows_first_dimensions(world);
}

#[when("the user expand settings and set both constraint policies to Never")]
fn expand_and_set_never(world: &mut BddWorld) {
    rotate_tool::set_policies(world, "Never");
}

#[when("the user select the oblique line and its left endpoint as base")]
#[when("the user select the dimension-governed line and its left endpoint as base")]
#[when("the user select the line and its left endpoint as base")]
fn select_oblique_and_left_end(world: &mut BddWorld) {
    scale_tool::pick_line_about_left_end(world, 0);
}

#[then("the preview is displaced and retains the displayed dimension values")]
fn preview_displaced_retains_dims(world: &mut BddWorld) {
    // The line moves along itself, thus it covers a part of its first place, and a dimension is at
    // its base. It goes past its end, and it does not have the double length.
    for (from, to, drawn) in [(1.0, 1.2, true), (1.7, 2.0, false)] {
        let part = scale_tool::part_beyond_base(world, [from, to]);
        drawn_curves::curves_are_drawn(world, &[part], drawn);
    }
    rotate_state::is_at(world, 0);
    scale_tool::shows_first_dimensions(world);
}

#[then("no question or error appears and the factor clears")]
fn no_question_factor_clears(world: &mut BddWorld) {
    scale_tool::is_blank(world);
}

#[then("the displaced line remains with approximately its original visible span")]
fn displaced_line_approx_original_span(world: &mut BddWorld) {
    scale_tool::line_is_displaced(world);
}

#[when("the user restore both policies to Prompt and click Done")]
#[when("the user restore Prompt policies and click Done")]
fn user_restore_prompt_and_done(world: &mut BddWorld) {
    rotate_tool::set_policies(world, "Prompt");
    scale_tool::finish(world);
}

#[then("the displaced result remains")]
fn displaced_result_remains(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[then("the line and annotations return to their original position")]
#[then("the original line and annotations return")]
#[then("Scale closes and the original line and annotations are restored")]
#[then("the line returns to its original location")]
#[then("the original visible geometry remains")]
fn oblique_original_position_returns(world: &mut BddWorld) {
    expect::panel_open(world, &[scale_tool::SCALE], false);
    trace::is_unchanged(world);
    scale_tool::shows_first_dimensions(world);
}

#[given(
    "the dimension-governed oblique line with 30 mm and expression-linked 60 mm components is visible"
)]
fn oblique_30_60_visible(world: &mut BddWorld) {
    rotate_state::note_first(world);
    scale_tool::shows_first_dimensions(world);
}

#[when("the user set both constraint policies to Always")]
fn set_both_always(world: &mut BddWorld) {
    scale_tool::open(world, false, true);
    rotate_tool::set_policies(world, "Always");
}

#[then("the settled initial zero preview is nearly collapsed")]
fn initial_zero_preview_collapsed(world: &mut BddWorld) {
    scale_tool::is_at_zero(world);
    scale_tool::preview_is_drawn(world, 1.0, false);
}

#[when("the user enter 2 and click Apply")]
fn enter_2_and_click_apply(world: &mut BddWorld) {
    scale_tool::enter(world, &["2"]);
    rotate_tool::apply(world);
}

#[then("the factor clears without a question or error")]
fn factor_clears_no_error(world: &mut BddWorld) {
    scale_tool::is_blank(world);
}

#[then("the retained line displays dimensions 60 and 120 and driven length 134.164")]
#[then(
    "the factor clears and the doubled line displays dimensions 60 and 120 and driven length 134.164"
)]
fn doubled_line_displays_60_120_134(world: &mut BddWorld) {
    scale_tool::is_scaled(world, 2.0);
    scale_tool::shows_doubled_dimensions(world);
}

#[then("the 120 annotation no longer shows the former expression marker")]
#[then("the 120 annotation lacks the former expression marker")]
fn annotation_120_no_fx(world: &mut BddWorld) {
    annotation::absent(world, "fx:120");
}

#[then("the doubled result remains")]
fn doubled_result_remains(world: &mut BddWorld) {
    scale_tool::is_closed(world);
    rotate_state::is_at(world, 0);
}

#[then("the original line and expression-marked 60 annotation return")]
fn original_line_and_fx_60_return(world: &mut BddWorld) {
    trace::is_unchanged(world);
    scale_tool::shows_first_dimensions(world);
}

#[given("Scale uses Prompt for both constraint policies")]
fn scale_uses_prompt_both(world: &mut BddWorld) {
    scale_tool::open(world, false, true);
    rotate_tool::set_policies(world, "Prompt");
}

#[then("a question asks whether existing dimensions should be relaxed if necessary")]
fn dim_question_appears(world: &mut BddWorld) {
    stretch_tool::asks_to_relax(world, true);
}
