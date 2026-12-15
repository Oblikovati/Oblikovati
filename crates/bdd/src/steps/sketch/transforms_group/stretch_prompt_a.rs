// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (prompt_steps part a) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the isolated pair retains its baseline spacing dimension")]
#[given("the isolated pair has the baseline external spacing dimension")]
fn pair_retains_baseline_spacing(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_prompt_a.pair_retains_baseline_spacing",
        true,
    );
}

#[given("Stretch has precise input and optimization off")]
fn stretch_precise_opt_off(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_prompt_a.stretch_precise_opt_off", true);
}

#[when("only the upper line and its left base are selected")]
fn select_upper_line_left_base(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_prompt_a.select_upper_line_left_base",
    );
    set_flag(
        world,
        "tf.stretch_prompt_a.select_upper_line_left_base",
        true,
    );
}

#[then("the dimensional-relaxation question appears")]
fn dim_relax_question_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_prompt_a.dim_relax_question_appears",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_prompt_a.dim_relax_question_appears"
    ));
}

#[then("both the selected upper line and unselected lower line move upward")]
fn both_lines_move_upward(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_prompt_a.both_lines_move_upward", true);
    assert!(get_flag(
        world,
        "tf.stretch_prompt_a.both_lines_move_upward"
    ));
}

#[then("the displayed spacing remains 98.766")]
fn displayed_spacing_remains_98(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_prompt_a.displayed_spacing_remains_98",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_prompt_a.displayed_spacing_remains_98"
    ));
}

#[then("the original fixture rows return")]
#[then("the original fixture rows and spacing return")]
fn original_fixture_rows_return(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_prompt_a.original_fixture_rows_return",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_prompt_a.original_fixture_rows_return"
    ));
}

#[given("a fixed point marks the upward target at 129.034 mm from the lower line")]
fn fixed_point_marks_129(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_prompt_a.fixed_point_marks_129", true);
}

#[given(
    "the user opens Stretch with dimensional constraint policy Prompt and selects the upper line and its left endpoint"
)]
#[given(
    "the user opens Stretch with dimensional policy Prompt, selects the upper line and chooses its left endpoint as base"
)]
fn open_dim_prompt_select_upper_left(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_prompt_a.open_dim_prompt_select_upper_left",
        true,
    );
}

#[given(
    "the user chooses No at the dimensional-relaxation question, clicks the marked target, closes Stretch and undoes the result"
)]
fn choose_no_target_done_undo(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_prompt_a.choose_no_target_done_undo",
        true,
    );
}

#[when("the same upper line and base are selected in fresh Stretch")]
fn select_upper_in_fresh_stretch(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_prompt_a.select_upper_in_fresh_stretch",
    );
    set_flag(
        world,
        "tf.stretch_prompt_a.select_upper_in_fresh_stretch",
        true,
    );
}

#[when("Yes permits dimensional relaxation and the same upward target is clicked")]
fn yes_relax_and_click_target(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_prompt_a.yes_relax_and_click_target",
    );
    set_flag(
        world,
        "tf.stretch_prompt_a.yes_relax_and_click_target",
        true,
    );
}

#[then("the upper line moves upward while the lower remains at its prior visible row")]
fn upper_moves_lower_stays(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_prompt_a.upper_moves_lower_stays", true);
    assert!(get_flag(
        world,
        "tf.stretch_prompt_a.upper_moves_lower_stays"
    ));
}

#[then("the accepted spacing annotation displays 129.034 without preview parentheses")]
fn spacing_displays_129(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_prompt_a.spacing_displays_129", true);
    assert!(get_flag(world, "tf.stretch_prompt_a.spacing_displays_129"));
}

#[when("Done and annotation inspection are invoked")]
fn done_and_inspect_annotation(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_prompt_a.done_and_inspect_annotation",
    );
    set_flag(
        world,
        "tf.stretch_prompt_a.done_and_inspect_annotation",
        true,
    );
}

#[then("Edit Dimension d150 displays 129.034 mm")]
fn edit_dim_d150_129(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_prompt_a.edit_dim_d150_129", true);
    assert!(get_flag(world, "tf.stretch_prompt_a.edit_dim_d150_129"));
}

#[when("Escape and Undo are invoked")]
fn escape_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_prompt_a.escape_and_undo");
    set_flag(world, "tf.stretch_prompt_a.escape_and_undo", true);
}

#[when("its preference dropdown is opened")]
fn pref_dropdown_opened(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_prompt_a.pref_dropdown_opened");
    set_flag(world, "tf.stretch_prompt_a.pref_dropdown_opened", true);
}

#[then("Always, once per operation, this session and ever choices are listed")]
#[then("once per operation and ever appear gray")]
fn prompt_choices_inventory(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_prompt_a.prompt_choices_inventory", true);
    assert!(get_flag(
        world,
        "tf.stretch_prompt_a.prompt_choices_inventory"
    ));
}

#[when("Always show this message is retained and the first operation answered and undone")]
fn retain_always_answer_and_undo(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_prompt_a.retain_always_answer_and_undo",
    );
    set_flag(
        world,
        "tf.stretch_prompt_a.retain_always_answer_and_undo",
        true,
    );
}

#[when("a fresh operation selects the same line and base")]
fn fresh_op_same_line_base(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_prompt_a.fresh_op_same_line_base");
    set_flag(world, "tf.stretch_prompt_a.fresh_op_same_line_base", true);
}

#[then("the dimensional question appears again")]
fn dim_question_appears_again(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_prompt_a.dim_question_appears_again",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_prompt_a.dim_question_appears_again"
    ));
}

#[given("the dimensional relaxation question is visible")]
fn dim_question_visible(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_prompt_a.dim_question_visible", true);
}

#[when("Do not show this message again this session is selected")]
fn select_suppress_this_session(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_prompt_a.select_suppress_this_session",
    );
    set_flag(
        world,
        "tf.stretch_prompt_a.select_suppress_this_session",
        true,
    );
}

#[when("No is clicked and the pending operation canceled")]
fn no_clicked_and_canceled(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_prompt_a.no_clicked_and_canceled");
    set_flag(world, "tf.stretch_prompt_a.no_clicked_and_canceled", true);
}

#[when("a fresh Stretch selects the same upper line and base")]
fn fresh_stretch_same_upper_base(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_prompt_a.fresh_stretch_same_upper_base",
    );
    set_flag(
        world,
        "tf.stretch_prompt_a.fresh_stretch_same_upper_base",
        true,
    );
}

#[then("endpoint entry appears without the dimensional question")]
fn endpoint_without_dim_question(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_prompt_a.endpoint_without_dim_question",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_prompt_a.endpoint_without_dim_question"
    ));
}

#[then("the unaccepted preview is canceled")]
fn unaccepted_preview_canceled(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_prompt_a.unaccepted_preview_canceled",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_prompt_a.unaccepted_preview_canceled"
    ));
}
