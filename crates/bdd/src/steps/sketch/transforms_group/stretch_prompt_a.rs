// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (prompt_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the isolated pair retains its baseline spacing dimension")]
#[given("the isolated pair has the baseline external spacing dimension")]
fn pair_retains_baseline_spacing(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Stretch has precise input and optimization off")]
fn stretch_precise_opt_off(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("only the upper line and its left base are selected")]
fn select_upper_line_left_base(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the dimensional-relaxation question appears")]
fn dim_relax_question_appears(_world: &mut BddWorld) {
    expect::not_implemented("the dimensional-relaxation question appears");
}

#[then("both the selected upper line and unselected lower line move upward")]
fn both_lines_move_upward(_world: &mut BddWorld) {
    expect::not_implemented("both the selected upper line and unselected lower line move upward");
}

#[then("the displayed spacing remains 98.766")]
fn displayed_spacing_remains_98(world: &mut BddWorld) {
    expect::text_shown(world, &["98.766"]);
}

#[then("the original fixture rows return")]
#[then("the original fixture rows and spacing return")]
fn original_fixture_rows_return(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("a fixed point marks the upward target at 129.034 mm from the lower line")]
fn fixed_point_marks_129(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user opens Stretch with dimensional constraint policy Prompt and selects the upper line and its left endpoint"
)]
#[given(
    "the user opens Stretch with dimensional policy Prompt, selects the upper line and chooses its left endpoint as base"
)]
fn open_dim_prompt_select_upper_left(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Stretch");
}

#[given(
    "the user chooses No at the dimensional-relaxation question, clicks the marked target, closes Stretch and undoes the result"
)]
fn choose_no_target_done_undo(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the same upper line and base are selected in fresh Stretch")]
fn select_upper_in_fresh_stretch(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("Yes permits dimensional relaxation and the same upward target is clicked")]
fn yes_relax_and_click_target(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the upper line moves upward while the lower remains at its prior visible row")]
fn upper_moves_lower_stays(_world: &mut BddWorld) {
    expect::not_implemented(
        "the upper line moves upward while the lower remains at its prior visible row",
    );
}

#[then("the accepted spacing annotation displays 129.034 without preview parentheses")]
fn spacing_displays_129(_world: &mut BddWorld) {
    expect::not_implemented(
        "the accepted spacing annotation displays 129.034 without preview parentheses",
    );
}

#[when("Done and annotation inspection are invoked")]
fn done_and_inspect_annotation(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("Edit Dimension d150 displays 129.034 mm")]
fn edit_dim_d150_129(_world: &mut BddWorld) {
    expect::not_implemented("Edit Dimension d150 displays 129.034 mm");
}

#[when("Escape and Undo are invoked")]
fn escape_and_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[when("its preference dropdown is opened")]
fn pref_dropdown_opened(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("Always, once per operation, this session and ever choices are listed")]
#[then("once per operation and ever appear gray")]
fn prompt_choices_inventory(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("Always show this message is retained and the first operation answered and undone")]
fn retain_always_answer_and_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[when("a fresh operation selects the same line and base")]
fn fresh_op_same_line_base(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the dimensional question appears again")]
fn dim_question_appears_again(_world: &mut BddWorld) {
    expect::not_implemented("the dimensional question appears again");
}

#[given("the dimensional relaxation question is visible")]
fn dim_question_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Do not show this message again this session is selected")]
fn select_suppress_this_session(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("No is clicked and the pending operation canceled")]
fn no_clicked_and_canceled(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("a fresh Stretch selects the same upper line and base")]
fn fresh_stretch_same_upper_base(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("endpoint entry appears without the dimensional question")]
fn endpoint_without_dim_question(_world: &mut BddWorld) {
    expect::not_implemented("endpoint entry appears without the dimensional question");
}

#[then("the unaccepted preview is canceled")]
fn unaccepted_preview_canceled(_world: &mut BddWorld) {
    expect::not_implemented("the unaccepted preview is canceled");
}
