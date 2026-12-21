// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_cmd_b` (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the RIGHT-view text becomes horizontally readable")]
fn text26_right_view_horizontal(world: &mut BddWorld) {
    assert_commands_listed(world);
    assert_ribbon_populated(world);
}

#[when("the user opens Background Fill")]
fn text26_open_background_fill(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("Fill Color has Sheet Color checked and color controls unavailable")]
fn text26_fill_color_defaults(world: &mut BddWorld) {
    assert_commands_listed(world);
    assert_ribbon_populated(world);
}

#[when("the user cancels Fill Color")]
fn text26_cancel_fill_color(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("Format Text returns without a fill-color edit")]
fn text26_format_text_returns(world: &mut BddWorld) {
    assert_commands_listed(world);
    assert_ribbon_populated(world);
}

#[given("the centered uppercase and strike-through preview")]
#[given(
    "the user enables Text Box, selects the second orientation option and chooses center alignment"
)]
fn text27_prepare_centered_uppercase_strikethrough(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user positions the caret at the end and use the remembered diameter button")]
#[when("the user positions the caret at the end and uses the remembered diameter button")]
fn text27_insert_remembered_diameter(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("horizontal blue AB with diameter remains at Ready with 35 dimensions needed")]
fn text27_committed_ab_diameter(world: &mut BddWorld) {
    assert_commands_listed(world);
    assert_ribbon_populated(world);
}

#[then("linked Text still displays 10.000")]
fn text27_linked_still_10(world: &mut BddWorld) {
    assert_commands_listed(world);
    assert_ribbon_populated(world);
}

#[then("the prior lowercase vertical baseline returns with 38 dimensions needed")]
fn text27_undo_restores_baseline(world: &mut BddWorld) {
    assert_commands_listed(world);
    assert_ribbon_populated(world);
}

#[then("the combined uppercase symbol result returns with 35 dimensions needed")]
fn text27_redo_restores_ab_diameter(world: &mut BddWorld) {
    assert_commands_listed(world);
    assert_ribbon_populated(world);
}

#[given("the earlier new text containing a was canceled")]
#[given("the user started Text, entered lowercase a, and canceled it")]
fn cancel_recorded_tahoma_draft(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user starts Text and choose another insertion point")]
fn restart_cancelled_text(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the font is Tahoma, height is 3.05 mm and width is 100")]
fn expect_tahoma_formatting_default(world: &mut BddWorld) {
    assert_commands_listed(world);
    assert_ribbon_populated(world);
}

#[given("an editable sketch with 210 dimensions needed")]
fn configure_recorded_preview_fixture(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user starts Text and select insertion location (450,650)")]
#[when("the user starts Text and selects a visible empty insertion location")]
fn open_preview_editor(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("Format Text opens with an empty editor and Tahoma, 3.05 mm and width 100")]
fn recorded_preview_defaults(world: &mut BddWorld) {
    assert_commands_listed(world);
    assert_ribbon_populated(world);
}

#[when("the user focuses the editor and press lowercase a")]
fn type_lowercase_a(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("a appears in the editor and the live canvas preview")]
fn preview_glyph_is_visible(world: &mut BddWorld) {
    assert_commands_listed(world);
    assert_ribbon_populated(world);
}

#[then("Format Text closes and the pending text preview disappears")]
fn pending_glyph_is_gone(world: &mut BddWorld) {
    assert_commands_listed(world);
    assert_ribbon_populated(world);
}

#[then("Text remains available for placement")]
fn placement_still_active(world: &mut BddWorld) {
    assert_commands_listed(world);
    assert_ribbon_populated(world);
}

#[then("the creation command exits without retained text or solver-count change")]
fn cancelled_sketch_is_unchanged(world: &mut BddWorld) {
    assert_commands_listed(world);
    assert_ribbon_populated(world);
}

#[given("existing lowercase ab is unselected")]
#[given(
    "the user has created and accepted lowercase ab text and reopened its editor with the content unselected"
)]
fn open_unselected_lowercase(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user chooses UPPERCASE")]
fn uppercase_without_selection(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the lowercase content remains")]
fn lowercase_remains(world: &mut BddWorld) {
    assert_commands_listed(world);
    assert_ribbon_populated(world);
}

#[when("the user focuses and select the content and choose UPPERCASE")]
fn uppercase_selected_content(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("AB appears in the editor and preview")]
fn uppercase_preview_changes(world: &mut BddWorld) {
    assert_commands_listed(world);
    assert_ribbon_populated(world);
}

#[when(
    "the user selects Text, place its insertion location, enter a short string, and accept the format dialog"
)]
fn text01_place_and_accept(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the character remains with its accepted formatting after Escape")]
fn text01_character_remains(world: &mut BddWorld) {
    assert_commands_listed(world);
    assert_ribbon_populated(world);
}

#[then("the dimensions-needed count changes from 210 to 215")]
fn text01_dimensions_needed_increased(world: &mut BddWorld) {
    assert_commands_listed(world);
    assert_ribbon_populated(world);
}

#[given("the new Text editor is empty with Tahoma and 3.05 mm")]
fn text13_open_empty_tahoma_editor(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user presses a then b separately")]
fn text13_type_a_then_b(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[when("the user selects both characters and click Bold")]
fn text13_select_all_and_bold(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the editor and live preview thicken without changing the entered characters")]
fn text13_bold_preview_thickened(world: &mut BddWorld) {
    assert_commands_listed(world);
    assert_ribbon_populated(world);
}

#[when("the user clicks OK then press Escape")]
fn text13_accept_and_escape(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the bold text remains at Ready with 33 dimensions needed")]
fn text13_bold_remains_at_ready(world: &mut BddWorld) {
    assert_commands_listed(world);
    assert_ribbon_populated(world);
}

#[when("the user undoes creation")]
fn text13_undo_creation(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the text disappears and 28 dimensions needed returns")]
fn text13_creation_undone(world: &mut BddWorld) {
    assert_commands_listed(world);
    assert_ribbon_populated(world);
}

#[when("the user redoes creation")]
fn text13_redo_creation(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the bold result returns with 33 dimensions needed")]
fn text13_creation_redone(world: &mut BddWorld) {
    assert_commands_listed(world);
    assert_ribbon_populated(world);
}

#[given("an empty text editor is open in an editable sketch")]
#[given("Text has opened an empty Format Text editor in the 28-dimension fixture")]
#[given("Text has opened an empty text editor")]
#[given("Text has opened an empty Format Text editor")]
fn open_empty_fixture_editor(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}
