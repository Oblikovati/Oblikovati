// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_cmd_c` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user clicks OK without entering content")]
fn accept_empty_content(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "accept_empty_content");
}

#[then("the editor closes without validation or visible text")]
#[then("the editor closes without a validation dialog or visible text")]
fn no_empty_text_entity(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "no_empty_text_entity");
}

#[then("the placement prompt remains with 28 dimensions needed")]
fn empty_acceptance_keeps_placing(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "empty_acceptance_keeps_placing");
}

#[when("the user chooses the same insertion location")]
fn open_editor_at_same_location(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "open_editor_at_same_location");
}

#[then("the new editor is empty")]
fn reopened_draft_is_empty(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "reopened_draft_is_empty");
}

#[given("the user has committed one valid change through this feature")]
#[given("the user has placed and accepted a text object containing lowercase b")]
fn commit_from_active_sketch(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "commit_from_active_sketch");
}

#[given("an editable sketch and Text is active")]
#[given("Text is active")]
fn activate_text_in_editable_sketch(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "activate_text_in_editable_sketch");
}

#[when("the user selects insertion location (450,650)")]
#[when("the user selects a visible insertion location")]
fn pick_recorded_insertion(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "pick_recorded_insertion");
}

#[when("the user focuses the empty Format Text editor and press lowercase b")]
fn enter_creation_content(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "enter_creation_content");
}

#[then("b appears in the editor and live canvas preview")]
fn creation_preview_contains_b(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "creation_preview_contains_b");
}

#[when("the user clicks OK and press Escape")]
fn commit_and_exit_creation(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "commit_and_exit_creation");
}

#[then("b remains visible and the sketch returns Ready")]
fn ready_after_text_creation(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "ready_after_text_creation");
}

#[when("the user presses Ctrl+Z once")]
fn undo_text_creation(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "undo_text_creation");
}

#[when("the user presses Ctrl+Y once")]
fn redo_text_creation(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "redo_text_creation");
}

#[then("the new b text disappears and the baseline state returns")]
fn assert_creation_undone(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "assert_creation_undone");
}

#[then("b returns with its original visible appearance and position")]
#[then("the visible text and solver count return to their pre-undo state")]
fn assert_creation_restored(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "assert_creation_restored");
}

#[given("the bold text creation was restored by Redo")]
#[given(
    "the user created and accepted bold lowercase ab text, exited Text, then undid and redid its creation"
)]
fn restored_tahoma_text(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "restored_tahoma_text");
}

#[when("the user double-clicks the text in one supported gesture")]
fn double_click_text(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "double_click_text");
}

#[then("Format Text shows Bold highlighted, Tahoma, 3.05 mm and both entered characters")]
fn expect_tahoma_format(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "expect_tahoma_format");
}

#[when("the user cancels the unchanged editor")]
fn cancel_reopened_text(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "cancel_reopened_text");
}

#[then("the accepted text remains")]
fn accepted_text_remains(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "accepted_text_remains");
}

#[given("committed b text and Ready sketch state")]
#[given("the user has created and accepted lowercase b text, then exited Text to Ready")]
fn committed_b(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "committed_b");
}

#[given("the b text remains after a canceled c replacement")]
#[given(
    "the user created and accepted lowercase b text, then opened its editor, previewed c and canceled the replacement"
)]
fn cancel_replacement(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "cancel_replacement");
}

#[when("the user right-clicks the glyph and choose Edit text")]
#[when("the user chooses Edit text again")]
fn open_existing(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "open_existing");
}

#[then("Format Text opens containing b and its current formatting")]
#[then("Format Text contains b")]
fn original_draft(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "original_draft");
}

#[when("the user focuses the editor, press Ctrl+A, and type c")]
fn replace_with_c(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "replace_with_c");
}

#[then("c replaces b in the editor and live canvas preview")]
fn assert_replacement_preview(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "assert_replacement_preview");
}

#[when("the user focuses the editor, press Ctrl+A, type c, and click OK")]
fn accept_c(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "accept_c");
}

#[then("the original b returns on the canvas")]
#[then("b returns without removing the text object")]
fn original_text_is_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "original_text_is_visible");
}

#[then("the sketch returns directly to Ready with its baseline solver count")]
#[then("the solver count remains at its pre-edit value")]
fn baseline_count(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "baseline_count");
}

#[then("no new text object is created")]
fn no_extra_text(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "no_extra_text");
}

#[then("c replaces b and the sketch returns directly to Ready")]
#[then("c returns at the same visible location")]
fn replacement_text_is_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "replacement_text_is_visible");
}

#[when("the user presses Ctrl+Z")]
fn undo_edit(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "undo_edit");
}

#[when("the user presses Ctrl+Y")]
#[when("the user presses Redo")]
fn redo_edit(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "redo_edit");
}
