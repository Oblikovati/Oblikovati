// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_cmd_g` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("Source is empty and no parameter is available in this fixture")]
fn finish_source_is_unavailable(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "finish_source_is_unavailable");
}

#[when("the user selects Parameters - User")]
fn show_user_parameters(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "show_user_parameters");
}

#[then("Source is Part6 and no parameter is available in this fixture")]
#[then("Source is the current model and no user parameter is available in this fixture")]
fn user_source_has_no_parameters(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "user_source_has_no_parameters");
}

#[then("the inserted filename field remains")]
fn filename_is_retained(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "filename_is_retained");
}

#[given("the filename property remains in the fresh editor")]
#[given(
    "the user starts a fresh Text placement and inserts the current document filename property in its editor"
)]
fn start_mixed_field_editor(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "start_mixed_field_editor");
}

#[when("the user selects Parameters - Model and inspect Precision")]
fn open_model_precision(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "open_model_precision");
}

#[then("zero through eight decimal examples are offered")]
fn precision_lists_nine_options(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "precision_lists_nine_options");
}

#[when("the user chooses the two-decimal example")]
fn choose_two_decimals(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "choose_two_decimals");
}

#[when("the user focuses the editor, move to its end, press Return, and insert d0")]
fn append_model_field(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "append_model_field");
}

#[then("the added model field displays 10.00")]
fn model_field_is_two_decimals(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "model_field_is_two_decimals");
}

#[when("the user accepts Format Text and press Escape")]
fn commit_mixed_fields(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "commit_mixed_fields");
}

#[then("the current document filename and 10.00 remain in separate paragraphs at Ready")]
fn mixed_fields_remain(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "mixed_fields_remain");
}

#[then("the earlier linked Text still displays 10.000")]
fn earlier_field_remains(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "earlier_field_remains");
}

#[then("the status shows 47 dimensions needed")]
fn mixed_text_adds_two_freedoms(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "mixed_text_adds_two_freedoms");
}

#[given("the user canceled new text containing lowercase a without accepting it")]
#[given("the user started Text, entered lowercase a, and canceled it without accepting it")]
fn cancel_pending_sample(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "cancel_pending_sample");
}

#[when("the user starts Text again and choose a new insertion location")]
fn start_again_after_cancel(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "start_again_after_cancel");
}

#[then("Format Text opens with an empty content editor")]
fn new_content_is_empty(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "new_content_is_empty");
}

#[then("the user records the retained formatting defaults separately from content")]
fn observe_retained_text_format(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "observe_retained_text_format");
}

#[given("the selected Text preview")]
#[given(
    "the user has created and accepted lowercase ab text, reopened its editor and selected the content"
)]
fn prepare_selected_preview(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "prepare_selected_preview");
}

#[when("the user opens the numbering dropdown")]
fn open_numbering(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "open_numbering");
}

#[then("numeric, lower and upper alphabetic, and lower and upper Roman styles are offered")]
fn check_numbering_styles(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "check_numbering_styles");
}

#[when("the user chooses numeric numbering")]
fn choose_numeric_numbering(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "choose_numeric_numbering");
}

#[given("the restored No Preset editor is empty")]
#[given("the user starts a fresh Text placement and the editor is empty")]
fn open_empty_paragraph_editor(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "open_empty_paragraph_editor");
}

#[when("the user focuses the editor and press a, Return, and b")]
fn enter_two_real_paragraphs(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "enter_two_real_paragraphs");
}

#[when("the user selects both paragraphs and click Bullets")]
fn bullet_both_paragraphs(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "bullet_both_paragraphs");
}

#[then("each paragraph has a bullet marker")]
fn expect_bullets_in_both_rows(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "expect_bullets_in_both_rows");
}

#[then("the editor shows 1. for a and 2. for b")]
fn expect_sequential_numbering(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "expect_sequential_numbering");
}

#[then("the numbered Text remains and Ready shows 42 dimensions needed")]
fn expect_numbered_text_at_ready(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "expect_numbered_text_at_ready");
}

#[then("a 1. prefix and indentation appear for the content")]
fn numbered_content_is_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "numbered_content_is_visible");
}

#[when("the user positions the caret at the end and insert diameter from the symbol palette")]
fn insert_diameter_at_the_end(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "insert_diameter_at_the_end");
}

#[then("the diameter symbol appears in the editor and preview")]
fn numbered_diameter_is_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "numbered_diameter_is_visible");
}

#[given("the saved preset g")]
#[given("the user reopens that Text with saved preset g selected")]
fn reopen_saved_g(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "reopen_saved_g");
}

#[when(
    "the user selects Use Current Preset as the new Text default and cancel the existing-text editor"
)]
fn set_named_default_and_cancel(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "set_named_default_and_cancel");
}

#[when("the user starts another placement")]
fn start_named_default_placement(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "start_named_default_placement");
}

#[then("g and its fraction content appear automatically")]
fn named_default_uses_saved_fraction(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "named_default_uses_saved_fraction");
}

#[when("the user selects Last Used, cancel, and place again")]
fn start_last_used_placement(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "start_last_used_placement");
}

#[then("the fraction preview returns with the clock-marked *g selector")]
fn last_used_restores_modified_fraction(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "last_used_restores_modified_fraction");
}

#[then("Last Used is checked in settings")]
fn last_used_is_checked_in_settings(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "last_used_is_checked_in_settings");
}

#[when("the user restores No Preset, cancel, and place again")]
fn restore_no_preset(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "restore_no_preset");
}

#[then("the editor is empty with Tahoma 3.05 mm, purple and width 100")]
fn no_preset_retains_standard_format(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "no_preset_retains_standard_format");
}

#[then("the saved preset g remains listed")]
fn named_preset_remains_available(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "named_preset_remains_available");
}

#[given("preset g exists and is selected")]
#[given(
    "the user opens the second stacked fraction, creates preset g from it, and accepts the editor"
)]
fn create_and_apply_preset(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "create_and_apply_preset");
}
