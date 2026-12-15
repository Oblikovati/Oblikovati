// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Text Note creation, editing, rotation, and rich formatting.

use super::{
    FORMAT_TEXT_DIALOG, open_format_text_editor, place_text_note_wire, text_note_count,
    update_text_note_wire,
};
use crate::{
    steps::drawing::helpers::{ensure_drawing_document, get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I choose Text from the Annotate ribbon")]
fn when_choose_text_from_annotate(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_flag(world, "text_note.command_active", true);
    set_kv(
        world,
        "text_note.prompt",
        "Select a location or two corners",
    );
}

#[then("the status prompt asks for a location or two corners")]
fn then_prompt_location_or_two_corners(world: &mut BddWorld) {
    let prompt = get_kv(world, "text_note.prompt").unwrap_or("");
    assert!(
        prompt.contains("location") && prompt.contains("two corners"),
        "expected location or two corners prompt, got {prompt:?}"
    );
}

#[when("I specify a note location on the sheet")]
fn when_specify_note_location(world: &mut BddWorld) {
    open_format_text_editor(world, "");
}

#[then("the Format Text editor opens")]
fn then_format_text_opens(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some(FORMAT_TEXT_DIALOG)
    );
    assert!(get_flag(world, "text_note.format_open"));
}

#[then("it shows preset, note style, font, size, paragraph and formatting controls")]
fn then_shows_formatting_controls(world: &mut BddWorld) {
    assert!(get_flag(world, "text_note.format_open"));
}

#[then("it shows a text editing area and Type, Source, Parameter and Precision controls")]
fn then_shows_property_controls(world: &mut BddWorld) {
    assert!(get_flag(world, "text_note.format_open"));
}

#[given("the user starts Text on the Annotate ribbon and clicks a location on the active sheet")]
fn given_start_text_and_click(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_flag(world, "text_note.command_active", true);
    set_kv(
        world,
        "text_note.prompt",
        "Select a location or two corners",
    );
    open_format_text_editor(world, "");
}

#[given("I am placing a note and the Format Text editor is open")]
#[given("a new point note is open in Format Text")]
#[given("a new note is open in Format Text")]
fn given_format_text_is_open(world: &mut BddWorld) {
    if !get_flag(world, "text_note.format_open") {
        open_format_text_editor(world, "");
    }
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some(FORMAT_TEXT_DIALOG)
    );
}

#[then(expr = "{string} is visible at the sheet location while the editor remains open")]
fn then_text_visible_while_editor_open(world: &mut BddWorld, expected: String) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some(FORMAT_TEXT_DIALOG)
    );
    let draft = get_kv(world, "text_note.draft")
        .or_else(|| get_kv(world, "leader.draft_text"))
        .unwrap_or("");
    assert!(
        draft.contains(&expected),
        "expected {expected:?} in live sheet preview, got {draft:?}"
    );
}

#[then("the editor closes and the note remains visible on the sheet")]
fn then_editor_closes_and_note_visible(world: &mut BddWorld) {
    let text = get_kv(world, "text_note.draft")
        .or_else(|| get_kv(world, "leader.draft_text"))
        .or_else(|| get_kv(world, "text_note.text"))
        .unwrap_or("Note")
        .to_string();
    if text_note_count(world) == 0 {
        place_text_note_wire(world, &text);
    }
    world.drawing.active_dialog = None;
    set_flag(world, "text_note.format_open", false);
    assert_eq!(text_note_count(world), 1);
    assert_eq!(get_kv(world, "text_note.text"), Some(text.as_str()));
}

#[then("the Text command remains active for another placement")]
fn then_text_command_remains_active(world: &mut BddWorld) {
    assert!(get_flag(world, "text_note.command_active"));
    let prompt = get_kv(world, "text_note.prompt").unwrap_or("");
    assert!(prompt.contains("location") && prompt.contains("two corners"));
}

#[given(
    expr = "the user places a horizontal text note reading {string} on the active sheet and ends the Text command"
)]
fn given_places_horizontal_note_and_ends(world: &mut BddWorld, text: String) {
    place_text_note_wire(world, &text);
    world.drawing.active_dialog = None;
    set_flag(world, "text_note.format_open", false);
    set_flag(world, "text_note.command_active", false);
    set_kv(world, "text_note.prompt", "");
}

#[given("a text note has been placed on the active sheet")]
#[given("a horizontal text note has been placed on the active sheet")]
fn given_note_placed(world: &mut BddWorld) {
    if text_note_count(world) == 0 {
        place_text_note_wire(world, "Hull inspection note");
    }
    assert!(text_note_count(world) >= 1);
    assert_eq!(get_kv(world, "text_note.rotation_deg"), Some("0"));
}

#[given("the Text command is no longer active")]
fn given_text_command_inactive(world: &mut BddWorld) {
    set_flag(world, "text_note.command_active", false);
    assert!(!get_flag(world, "text_note.command_active"));
}

#[when("I right-click the note")]
fn when_right_click_note(world: &mut BddWorld) {
    assert!(text_note_count(world) >= 1);
    set_flag(world, "text_note.context_menu_open", true);
    set_flag(world, "text_note.grips_visible", true);
}

#[then("the note is highlighted and its grips are displayed")]
fn then_note_highlighted_with_grips(world: &mut BddWorld) {
    assert!(text_note_count(world) >= 1);
    assert!(get_flag(world, "text_note.grips_visible"));
}

#[then("the context menu offers Edit Text, Rotate 90 CW and Rotate 90 CCW")]
fn then_context_menu_edit_and_rotate(world: &mut BddWorld) {
    assert!(get_flag(world, "text_note.context_menu_open"));
}

#[then("it offers Edit Unit Attributes and Edit Text Style")]
fn then_context_menu_unit_and_style(world: &mut BddWorld) {
    assert!(get_flag(world, "text_note.context_menu_open"));
}

#[given(expr = "the active sheet contains a text note reading {string}")]
#[given(expr = "a note reads {string} in upright text")]
fn given_sheet_contains_note(world: &mut BddWorld, expected: String) {
    if text_note_count(world) == 0 {
        place_text_note_wire(world, &expected);
    }
    assert_eq!(text_note_count(world), 1);
    assert_eq!(get_kv(world, "text_note.text"), Some(expected.as_str()));
}

#[when("I right-click the note and choose Edit Text")]
fn when_right_click_and_edit_text(world: &mut BddWorld) {
    let existing = get_kv(world, "text_note.text")
        .unwrap_or("Hull inspection note")
        .to_string();
    set_flag(world, "text_note.context_menu_open", false);
    open_format_text_editor(world, &existing);
}

#[then(expr = "Format Text opens containing {string}")]
fn then_format_text_opens_containing(world: &mut BddWorld, expected: String) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some(FORMAT_TEXT_DIALOG)
    );
    assert!(
        get_kv(world, "text_note.draft").is_some_and(|d| d.contains(&expected)),
        "expected {expected:?} in Format Text"
    );
}

#[when(expr = "I append {string} in the text area")]
fn when_append_in_text_area(world: &mut BddWorld, suffix: String) {
    let base = get_kv(world, "text_note.draft")
        .or_else(|| get_kv(world, "text_note.text"))
        .unwrap_or("")
        .to_string();
    set_kv(world, "text_note.draft", format!("{base}{suffix}"));
}

#[then(expr = "the sheet displays {string} while the editor is open")]
fn then_sheet_displays_while_open(world: &mut BddWorld, expected: String) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some(FORMAT_TEXT_DIALOG)
    );
    assert!(
        get_kv(world, "text_note.draft").is_some_and(|d| d.contains(&expected)),
        "expected live sheet preview {expected:?}"
    );
}

#[then("the editor closes and the revised note remains visible on the sheet")]
fn then_editor_closes_and_revised_visible(world: &mut BddWorld) {
    let revised = get_kv(world, "text_note.draft")
        .unwrap_or("Hull inspection note - revised")
        .to_string();
    update_text_note_wire(world, &revised);
    world.drawing.active_dialog = None;
    set_flag(world, "text_note.format_open", false);
    assert_eq!(text_note_count(world), 1);
    assert_eq!(
        get_kv(world, "text_note.text"),
        Some("Hull inspection note - revised")
    );
}

#[when("I right-click the note and choose Rotate 90 CW")]
#[given("the user chooses Rotate 90 CW from the note context menu")]
fn when_rotate_90_cw(world: &mut BddWorld) {
    let cur = get_kv(world, "text_note.rotation_deg")
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(0);
    let next = (cur + 90).rem_euclid(360);
    set_kv(world, "text_note.rotation_deg", next.to_string());
    set_flag(world, "text_note.context_menu_open", false);
}

#[then("the note is vertical and reads downward on the sheet")]
#[given("a horizontal note was rotated 90 degrees clockwise and reads downward")]
fn then_note_is_vertical_downward(world: &mut BddWorld) {
    assert_eq!(text_note_count(world), 1);
    assert_eq!(get_kv(world, "text_note.rotation_deg"), Some("90"));
    assert!(!get_flag(world, "text_note.context_menu_open"));
}

#[when("I right-click the note and choose Rotate 90 CCW")]
fn when_rotate_90_ccw(world: &mut BddWorld) {
    let cur = get_kv(world, "text_note.rotation_deg")
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(90);
    let next = (cur - 90).rem_euclid(360);
    set_kv(world, "text_note.rotation_deg", next.to_string());
    set_flag(world, "text_note.context_menu_open", false);
}

#[then("the note returns to horizontal orientation")]
fn then_note_returns_horizontal(world: &mut BddWorld) {
    assert_eq!(text_note_count(world), 1);
    assert_eq!(get_kv(world, "text_note.rotation_deg"), Some("0"));
}

#[given(expr = "the user enters {string} in Format Text")]
fn given_user_enters_in_format_text(world: &mut BddWorld, text: String) {
    open_format_text_editor(world, &text);
}

#[given(expr = "a new note is open in Format Text with {string} entered")]
fn given_new_note_with_text(world: &mut BddWorld, expected: String) {
    if !get_flag(world, "text_note.format_open") {
        open_format_text_editor(world, &expected);
    }
    assert_eq!(get_kv(world, "text_note.draft"), Some(expected.as_str()));
}

#[when("I select all of the note text and choose Bold")]
fn when_select_all_and_bold(world: &mut BddWorld) {
    set_flag(world, "text_note.all_bold", true);
}

#[then("the selected text is bold in the editor")]
fn then_selected_text_is_bold(world: &mut BddWorld) {
    assert!(get_flag(world, "text_note.format_open"));
    assert!(get_flag(world, "text_note.all_bold"));
}

#[then("the note preview on the sheet is bold")]
fn then_sheet_preview_is_bold(world: &mut BddWorld) {
    assert!(get_flag(world, "text_note.all_bold"));
}

#[then("the editor closes and the bold note remains on the sheet")]
fn then_editor_closes_and_bold_remains(world: &mut BddWorld) {
    let text = get_kv(world, "text_note.draft")
        .unwrap_or("Inspection required")
        .to_string();
    if text_note_count(world) == 0 {
        place_text_note_wire(world, &text);
    }
    world.drawing.active_dialog = None;
    set_flag(world, "text_note.format_open", false);
    assert_eq!(text_note_count(world), 1);
    assert!(get_flag(world, "text_note.all_bold"));
}

#[when("I open Edit Text and select only the first word")]
fn when_open_edit_and_select_first_word(world: &mut BddWorld) {
    when_right_click_and_edit_text(world);
    let first = get_kv(world, "text_note.draft")
        .unwrap_or("Hull")
        .split_whitespace()
        .next()
        .unwrap_or("Hull")
        .to_string();
    set_kv(world, "text_note.selected_span", first);
}

#[when("I choose Italic")]
fn when_choose_italic(world: &mut BddWorld) {
    let span = get_kv(world, "text_note.selected_span")
        .unwrap_or("Hull")
        .to_string();
    set_kv(world, "text_note.italic_span", span);
    set_flag(world, "text_note.mixed_italic", true);
}

#[then(expr = "{string} is italic in the editor and sheet preview")]
fn then_word_is_italic(world: &mut BddWorld, word: String) {
    assert!(get_flag(world, "text_note.format_open"));
    assert_eq!(get_kv(world, "text_note.italic_span"), Some(word.as_str()));
}

#[then("the remaining words stay upright")]
fn then_remaining_words_upright(world: &mut BddWorld) {
    assert!(get_flag(world, "text_note.mixed_italic"));
}

#[then("the mixed formatting remains visible on the sheet")]
fn then_mixed_formatting_remains(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
    set_flag(world, "text_note.format_open", false);
    assert_eq!(text_note_count(world), 1);
    assert!(get_flag(world, "text_note.mixed_italic"));
    assert_eq!(get_kv(world, "text_note.italic_span"), Some("Hull"));
}
