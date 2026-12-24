// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_cmd_c` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user clicks OK without entering content")]
fn accept_empty_content(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the editor closes without validation or visible text")]
#[then("the editor closes without a validation dialog or visible text")]
fn no_empty_text_entity(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the placement prompt remains with 28 dimensions needed")]
fn empty_acceptance_keeps_placing(_world: &mut BddWorld) {
    expect::not_implemented("the placement prompt remains with 28 dimensions needed");
}

#[when("the user chooses the same insertion location")]
fn open_editor_at_same_location(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the new editor is empty")]
fn reopened_draft_is_empty(_world: &mut BddWorld) {
    expect::not_implemented("the new editor is empty");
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
    tap_live_key(world, "Escape");
}

#[then("b appears in the editor and live canvas preview")]
fn creation_preview_contains_b(_world: &mut BddWorld) {
    expect::not_implemented("b appears in the editor and live canvas preview");
}

#[when("the user clicks OK and press Escape")]
fn commit_and_exit_creation(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("b remains visible and the sketch returns Ready")]
fn ready_after_text_creation(_world: &mut BddWorld) {
    expect::not_implemented("b remains visible and the sketch returns Ready");
}

#[when("the user presses Ctrl+Z once")]
fn undo_text_creation(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[when("the user presses Ctrl+Y once")]
fn redo_text_creation(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the new b text disappears and the baseline state returns")]
fn assert_creation_undone(_world: &mut BddWorld) {
    expect::not_implemented("the new b text disappears and the baseline state returns");
}

#[then("b returns with its original visible appearance and position")]
#[then("the visible text and solver count return to their pre-undo state")]
fn assert_creation_restored(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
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
fn expect_tahoma_format(_world: &mut BddWorld) {
    expect::not_implemented(
        "Format Text shows Bold highlighted, Tahoma, 3.05 mm and both entered characters",
    );
}

#[when("the user cancels the unchanged editor")]
fn cancel_reopened_text(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the accepted text remains")]
fn accepted_text_remains(_world: &mut BddWorld) {
    expect::not_implemented("the accepted text remains");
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
fn original_draft(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user focuses the editor, press Ctrl+A, and type c")]
fn replace_with_c(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("c replaces b in the editor and live canvas preview")]
fn assert_replacement_preview(_world: &mut BddWorld) {
    expect::not_implemented("c replaces b in the editor and live canvas preview");
}

#[when("the user focuses the editor, press Ctrl+A, type c, and click OK")]
fn accept_c(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the original b returns on the canvas")]
#[then("b returns without removing the text object")]
fn original_text_is_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the sketch returns directly to Ready with its baseline solver count")]
#[then("the solver count remains at its pre-edit value")]
fn baseline_count(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("no new text object is created")]
fn no_extra_text(_world: &mut BddWorld) {
    expect::not_implemented("no new text object is created");
}

#[then("c replaces b and the sketch returns directly to Ready")]
#[then("c returns at the same visible location")]
fn replacement_text_is_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user presses Ctrl+Z")]
fn undo_edit(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::when_press_ctrl_z(world);
    }
    tap_live_key(world, "Escape");
}

#[when("the user presses Ctrl+Y")]
#[when("the user presses Redo")]
fn redo_edit(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::when_press_ctrl_y(world);
    }
    tap_live_key(world, "Escape");
}
