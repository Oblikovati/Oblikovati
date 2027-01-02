// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (prompt_steps part a) (#4306).

use super::{
    ops, question_list, rotate_picks, rotate_state, rotate_tool, shift_tool, stretch_shape,
    stretch_tool::{self, STRETCH},
};
use crate::steps::sketch::dimensions_group::{annotation, round_tool};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the isolated pair retains its baseline spacing dimension")]
#[given("the isolated pair has the baseline external spacing dimension")]
fn pair_retains_baseline_spacing(world: &mut BddWorld) {
    annotation::shown(world, &["98.766"]);
}

#[given("Stretch has precise input and optimization off")]
fn stretch_precise_opt_off(world: &mut BddWorld) {
    stretch_tool::open(world, false, false);
}

#[when("only the upper line and its left base are selected")]
fn select_upper_line_left_base(world: &mut BddWorld) {
    stretch_tool::pick_upper_line(world);
}

#[then("the dimensional-relaxation question appears")]
fn dim_relax_question_appears(world: &mut BddWorld) {
    stretch_tool::asks_to_relax(world, true);
}

#[then("both the selected upper line and unselected lower line move upward")]
fn both_lines_move_upward(world: &mut BddWorld) {
    stretch_tool::pair_moved(world);
    stretch_tool::went_up(world);
}

#[then("the displayed spacing remains 98.766")]
fn displayed_spacing_remains_98(world: &mut BddWorld) {
    annotation::shown(world, &["98.766"]);
}

#[then("the original fixture rows return")]
#[then("the original fixture rows and spacing return")]
fn original_fixture_rows_return(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
    annotation::shown(world, &["98.766"]);
}

#[given("a fixed point marks the upward target at 129.034 mm from the lower line")]
fn fixed_point_marks_129(world: &mut BddWorld) {
    let upper = rotate_picks::upper_left_end(world);
    let lower = [upper[0], upper[1] - 9.87655];
    stretch_shape::target_is_above(world, lower, 12.9034);
}

#[given(
    "the user opens Stretch with dimensional constraint policy Prompt and selects the upper line and its left endpoint"
)]
#[given(
    "the user opens Stretch with dimensional policy Prompt, selects the upper line and chooses its left endpoint as base"
)]
fn open_dim_prompt_select_upper_left(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
    rotate_tool::set_policy(world, rotate_tool::DIMENSIONS, "Prompt");
    stretch_tool::pick_upper_line(world);
}

#[given(
    "the user chooses No at the dimensional-relaxation question, clicks the marked target, closes Stretch and undoes the result"
)]
fn choose_no_target_done_undo(world: &mut BddWorld) {
    stretch_tool::answer_relax(world, "No");
    stretch_tool::pick_marked_target(world);
    stretch_tool::pair_moved(world);
    stretch_tool::finish(world);
    stretch_tool::undo_trial(world);
}

#[when("the same upper line and base are selected in fresh Stretch")]
fn select_upper_in_fresh_stretch(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
    stretch_tool::pick_upper_line(world);
}

#[when("Yes permits dimensional relaxation and the same upward target is clicked")]
fn yes_relax_and_click_target(world: &mut BddWorld) {
    stretch_tool::answer_relax(world, "Yes");
    stretch_tool::pick_marked_target(world);
}

#[then("the upper line moves upward while the lower remains at its prior visible row")]
fn upper_moves_lower_stays(world: &mut BddWorld) {
    shift_tool::is_moved(world);
    stretch_tool::went_up(world);
}

#[then("the accepted spacing annotation displays 129.034 without preview parentheses")]
fn spacing_displays_129(world: &mut BddWorld) {
    annotation::shown(world, &["129.034"]);
}

#[when("Done and annotation inspection are invoked")]
fn done_and_inspect_annotation(world: &mut BddWorld) {
    stretch_tool::finish(world);
    round_tool::reopen(world, "129.034");
}

#[then("Edit Dimension d150 displays 129.034 mm")]
fn edit_dim_d150_129(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d150", "129.034 mm");
}

#[when("Escape and Undo are invoked")]
fn escape_and_undo(world: &mut BddWorld) {
    round_tool::leave(world);
    ops::undo(world);
}

#[when("its preference dropdown is opened")]
fn pref_dropdown_opened(world: &mut BddWorld) {
    question_list::open(world);
}

#[then("Always, once per operation, this session and ever choices are listed")]
fn prompt_choices_inventory(world: &mut BddWorld) {
    question_list::offers_all(world);
}

#[then("once per operation and ever appear gray")]
fn two_choices_are_gray(world: &mut BddWorld) {
    question_list::has_gray_choices(world);
}

#[when("Always show this message is retained and the first operation answered and undone")]
fn retain_always_answer_and_undo(world: &mut BddWorld) {
    question_list::keep_always(world);
    stretch_tool::answer_relax(world, "No");
    shift_tool::pick_end(world, stretch_tool::UPWARD);
    stretch_tool::pair_moved(world);
    stretch_tool::finish(world);
    stretch_tool::undo_trial(world);
}

#[when("a fresh operation selects the same line and base")]
fn fresh_op_same_line_base(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
    stretch_tool::pick_upper_line(world);
}

#[then("the dimensional question appears again")]
fn dim_question_appears_again(world: &mut BddWorld) {
    stretch_tool::asks_to_relax(world, true);
}

#[given("the dimensional relaxation question is visible")]
fn dim_question_visible(world: &mut BddWorld) {
    stretch_tool::asks_to_relax(world, true);
}

#[when("Do not show this message again this session is selected")]
fn select_suppress_this_session(world: &mut BddWorld) {
    question_list::suppress(world);
}

#[when("No is clicked and the pending operation canceled")]
fn no_clicked_and_canceled(world: &mut BddWorld) {
    stretch_tool::answer_relax(world, "No");
    ops::tap_key(world, "Escape");
    shift_tool::ended_unchanged(world, STRETCH);
}

#[when("a fresh Stretch selects the same upper line and base")]
fn fresh_stretch_same_upper_base(world: &mut BddWorld) {
    stretch_tool::open(world, false, true);
    stretch_tool::pick_upper_line(world);
}

#[then("endpoint entry appears without the dimensional question")]
fn endpoint_without_dim_question(world: &mut BddWorld) {
    stretch_tool::is_at_end_point(world);
}

#[then("the unaccepted preview is canceled")]
fn unaccepted_preview_canceled(world: &mut BddWorld) {
    shift_tool::ended_unchanged(world, STRETCH);
}
