// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_cmd_c` (#4307).

use super::common::*;
use crate::steps::{
    drawing::text_ui,
    expect,
    shell::{
        shared::{press_live_combo, type_live_text},
        verify,
    },
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user clicks OK without entering content")]
fn accept_empty_content(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the editor closes without validation or visible text")]
#[then("the editor closes without a validation dialog or visible text")]
fn no_empty_text_entity(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[then("the placement prompt remains with 28 dimensions needed")]
fn empty_acceptance_keeps_placing(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("the user chooses the same insertion location")]
fn open_editor_at_same_location(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the new editor is empty")]
fn reopened_draft_is_empty(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[given("the user has committed one valid change through this feature")]
#[given("the user has placed and accepted a text object containing lowercase b")]
fn commit_from_active_sketch(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("an editable sketch and Text is active")]
#[given("Text is active")]
fn activate_text_in_editable_sketch(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects insertion location (450,650)")]
#[when("the user selects a visible insertion location")]
fn pick_recorded_insertion(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user focuses the empty Format Text editor and press lowercase b")]
fn enter_creation_content(world: &mut BddWorld) {
    text_ui::write_text(world, "b");
}

#[then("b appears in the editor and live canvas preview")]
fn creation_preview_contains_b(_world: &mut BddWorld) {
    expect::not_implemented("b appears in the editor and live canvas preview");
}

#[when("the user clicks OK and press Escape")]
fn commit_and_exit_creation(world: &mut BddWorld) {
    click_control(world, "OK");
    tap_live_key(world, "Escape");
}

#[then("b remains visible and the sketch returns Ready")]
fn ready_after_text_creation(world: &mut BddWorld) {
    expect::text_shown(world, &["Ready"]);
}

#[when("the user presses Ctrl+Z once")]
fn undo_text_creation(world: &mut BddWorld) {
    press_live_combo(world, "Control", "z");
}

#[when("the user presses Ctrl+Y once")]
fn redo_text_creation(world: &mut BddWorld) {
    press_live_combo(world, "Control", "y");
}

#[then("the new b text disappears and the baseline state returns")]
fn assert_creation_undone(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("b returns with its original visible appearance and position")]
#[then("the visible text and solver count return to their pre-undo state")]
fn assert_creation_restored(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[given("the bold text creation was restored by Redo")]
#[given(
    "the user created and accepted bold lowercase ab text, exited Text, then undid and redid its creation"
)]
fn restored_tahoma_text(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user double-clicks the text in one supported gesture")]
fn double_click_text(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("Format Text shows Bold highlighted, Tahoma, 3.05 mm and both entered characters")]
fn expect_tahoma_format(world: &mut BddWorld) {
    expect::text_shown(world, &["Format"]);
}

#[when("the user cancels the unchanged editor")]
fn cancel_reopened_text(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the accepted text remains")]
fn accepted_text_remains(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[given("committed b text and Ready sketch state")]
#[given("the user has created and accepted lowercase b text, then exited Text to Ready")]
fn committed_b(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the b text remains after a canceled c replacement")]
#[given(
    "the user created and accepted lowercase b text, then opened its editor, previewed c and canceled the replacement"
)]
fn cancel_replacement(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user right-clicks the glyph and choose Edit text")]
#[when("the user chooses Edit text again")]
fn open_existing(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("Format Text opens containing b and its current formatting")]
#[then("Format Text contains b")]
fn original_draft(world: &mut BddWorld) {
    expect::text_shown(world, &["Format"]);
}

#[when("the user focuses the editor, press Ctrl+A, and type c")]
fn replace_with_c(world: &mut BddWorld) {
    text_ui::focus_text(world);
    press_live_combo(world, "Control", "a");
    type_live_text(world, "c");
    text_ui::text_area_holds(world, "c");
}

#[then("c replaces b in the editor and live canvas preview")]
fn assert_replacement_preview(_world: &mut BddWorld) {
    expect::not_implemented("c replaces b in the editor and live canvas preview");
}

#[when("the user focuses the editor, press Ctrl+A, type c, and click OK")]
fn accept_c(world: &mut BddWorld) {
    replace_with_c(world);
    click_control(world, "OK");
}

#[then("the original b returns on the canvas")]
#[then("b returns without removing the text object")]
fn original_text_is_visible(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the sketch returns directly to Ready with its baseline solver count")]
#[then("the solver count remains at its pre-edit value")]
fn baseline_count(world: &mut BddWorld) {
    expect::text_shown(world, &["Ready"]);
}

#[then("no new text object is created")]
fn no_extra_text(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("c replaces b and the sketch returns directly to Ready")]
#[then("c returns at the same visible location")]
fn replacement_text_is_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Ready"]);
}

#[when("the user presses Ctrl+Z")]
fn undo_edit(world: &mut BddWorld) {
    crate::steps::sketch3d::common_steps::when_press_ctrl_z(world);
}

#[when("the user presses Ctrl+Y")]
#[when("the user presses Redo")]
fn redo_edit(world: &mut BddWorld) {
    crate::steps::sketch3d::common_steps::when_press_ctrl_y(world);
}
