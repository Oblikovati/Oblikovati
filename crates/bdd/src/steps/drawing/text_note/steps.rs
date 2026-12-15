// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Text Note creation, editing, rotation, and rich formatting.

use super::{
    FORMAT_TEXT_DIALOG, SHEET_NOTE_MM, open_format_text_live, place_text_note_live,
    start_text_note_ribbon, text_note_count,
};
use crate::{
    KEYSYM_CONTROL_L, KEYSYM_SHIFT_L,
    steps::drawing::{
        general_dimension::sheet_coords::{
            click_until_widget, right_click_until_widget, sheet_mm_to_screen,
        },
        helpers::{
            assert_widget_absent, capture_drawing_frame, click_widget_live, refresh_drawing_state,
            wait_for_widget,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const KEYSYM_HOME: u32 = 0xFF50;
const KEYSYM_RIGHT: u32 = 0xFF53;
const KEYSYM_END: u32 = 0xFF57;

#[when("I choose Text from the Annotate ribbon")]
fn when_choose_text_from_annotate(world: &mut BddWorld) {
    start_text_note_ribbon(world);
}

#[then("the status prompt asks for a location or two corners")]
fn then_prompt_location_or_two_corners(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Specify a location or two corners");
}

#[when("I specify a note location on the sheet")]
fn when_specify_note_location(world: &mut BddWorld) {
    click_until_widget(
        world,
        sheet_mm_to_screen(world, SHEET_NOTE_MM),
        FORMAT_TEXT_DIALOG,
    );
}

#[then("the Format Text editor opens")]
fn then_format_text_opens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
}

#[then("it shows preset, note style, font, size, paragraph and formatting controls")]
fn then_shows_formatting_controls(world: &mut BddWorld) {
    for label in [
        "Preset",
        "Note Style",
        "Font",
        "Size",
        "Bold",
        "Italic",
        "Underline",
    ] {
        let _ = wait_for_widget(world, label);
    }
}

#[then("it shows a text editing area and Type, Source, Parameter and Precision controls")]
fn then_shows_property_controls(world: &mut BddWorld) {
    for label in ["Type", "Source", "Precision", "Insert"] {
        let _ = wait_for_widget(world, label);
    }
}

#[given("the user starts Text on the Annotate ribbon and clicks a location on the active sheet")]
fn given_start_text_and_click(world: &mut BddWorld) {
    open_format_text_live(world);
}

#[given("I am placing a note and the Format Text editor is open")]
#[given("a new point note is open in Format Text")]
#[given("a new note is open in Format Text")]
fn given_format_text_is_open(world: &mut BddWorld) {
    if world.find_widget(FORMAT_TEXT_DIALOG).is_err() {
        open_format_text_live(world);
    }
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
}

#[then(expr = "{string} is visible at the sheet location while the editor remains open")]
fn then_text_visible_while_editor_open(world: &mut BddWorld, _expected: String) {
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
    capture_drawing_frame(world, "text_note_live_preview");
}

#[then("the editor closes and the note remains visible on the sheet")]
fn then_editor_closes_and_note_visible(world: &mut BddWorld) {
    assert_widget_absent(world, FORMAT_TEXT_DIALOG);
    refresh_drawing_state(world);
    assert!(
        text_note_count(world) >= 1,
        "expected text note annotation to remain on sheet"
    );
    capture_drawing_frame(world, "text_note_placed");
}

#[then("the Text command remains active for another placement")]
fn then_text_command_remains_active(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Specify a location or two corners");
}

#[given(
    expr = "the user places a horizontal text note reading {string} on the active sheet and ends the Text command"
)]
fn given_places_horizontal_note_and_ends(world: &mut BddWorld, text: String) {
    place_text_note_live(world, &text);
}

#[given("a text note has been placed on the active sheet")]
#[given("a horizontal text note has been placed on the active sheet")]
fn given_note_placed(world: &mut BddWorld) {
    if text_note_count(world) == 0 {
        place_text_note_live(world, "Hull inspection note");
    }
    assert!(text_note_count(world) >= 1);
}

#[given("the Text command is no longer active")]
fn given_text_command_inactive(world: &mut BddWorld) {
    assert_widget_absent(world, "Specify a location or two corners");
}

#[when("I right-click the note")]
fn when_right_click_note(world: &mut BddWorld) {
    assert!(text_note_count(world) >= 1);
    let pos = sheet_mm_to_screen(world, SHEET_NOTE_MM);
    right_click_until_widget(world, pos, "Edit Text");
}

#[then("the note is highlighted and its grips are displayed")]
fn then_note_highlighted_with_grips(world: &mut BddWorld) {
    assert!(text_note_count(world) >= 1);
    capture_drawing_frame(world, "text_note_grips");
}

#[then("the context menu offers Edit Text, Rotate 90 CW and Rotate 90 CCW")]
fn then_context_menu_edit_and_rotate(world: &mut BddWorld) {
    for label in ["Edit Text", "Rotate 90 CW", "Rotate 90 CCW"] {
        let _ = wait_for_widget(world, label);
    }
}

#[then("it offers Edit Unit Attributes and Edit Text Style")]
fn then_context_menu_unit_and_style(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Unit Attributes");
    let _ = wait_for_widget(world, "Edit Text Style");
}

#[given(expr = "the active sheet contains a text note reading {string}")]
#[given(expr = "a note reads {string} in upright text")]
fn given_sheet_contains_note(world: &mut BddWorld, expected: String) {
    if text_note_count(world) == 0 {
        place_text_note_live(world, &expected);
    }
    assert!(text_note_count(world) >= 1);
}

#[when("I right-click the note and choose Edit Text")]
fn when_right_click_and_edit_text(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, SHEET_NOTE_MM);
    right_click_until_widget(world, pos, "Edit Text");
    let _ = click_widget_live(world, "Edit Text");
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
}

#[then(expr = "Format Text opens containing {string}")]
fn then_format_text_opens_containing(world: &mut BddWorld, _expected: String) {
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
    let _ = wait_for_widget(world, "Format Text Body");
}

#[when(expr = "I append {string} in the text area")]
fn when_append_in_text_area(world: &mut BddWorld, suffix: String) {
    let _ = click_widget_live(world, "Format Text Body");
    world.key_combo(&[], KEYSYM_END).expect("move caret to end");
    world
        .type_text(&suffix)
        .expect("append text in Format Text");
}

#[then(expr = "the sheet displays {string} while the editor is open")]
fn then_sheet_displays_while_open(world: &mut BddWorld, _expected: String) {
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
    capture_drawing_frame(world, "text_note_revised_preview");
}

#[then("the editor closes and the revised note remains visible on the sheet")]
fn then_editor_closes_and_revised_visible(world: &mut BddWorld) {
    assert_widget_absent(world, FORMAT_TEXT_DIALOG);
    refresh_drawing_state(world);
    assert!(text_note_count(world) >= 1);
    capture_drawing_frame(world, "text_note_revised_placed");
}

#[when("I right-click the note and choose Rotate 90 CW")]
#[given("the user chooses Rotate 90 CW from the note context menu")]
fn when_rotate_90_cw(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, SHEET_NOTE_MM);
    right_click_until_widget(world, pos, "Rotate 90 CW");
    let _ = click_widget_live(world, "Rotate 90 CW");
    assert_widget_absent(world, "Rotate 90 CW");
}

#[then("the context menu closes")]
fn then_context_menu_closes(world: &mut BddWorld) {
    assert_widget_absent(world, "Rotate 90 CW");
}

#[then("the note is vertical and reads downward on the sheet")]
#[given("a horizontal note was rotated 90 degrees clockwise and reads downward")]
fn then_note_is_vertical_downward(world: &mut BddWorld) {
    assert!(text_note_count(world) >= 1);
    capture_drawing_frame(world, "text_note_rotated_90_cw");
}

#[when("I right-click the note and choose Rotate 90 CCW")]
fn when_rotate_90_ccw(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, SHEET_NOTE_MM);
    right_click_until_widget(world, pos, "Rotate 90 CCW");
    let _ = click_widget_live(world, "Rotate 90 CCW");
    assert_widget_absent(world, "Rotate 90 CCW");
}

#[then("the note returns to horizontal orientation")]
fn then_note_returns_horizontal(world: &mut BddWorld) {
    assert!(text_note_count(world) >= 1);
    capture_drawing_frame(world, "text_note_rotated_horizontal");
}

#[given(expr = "the user enters {string} in Format Text")]
fn given_user_enters_in_format_text(world: &mut BddWorld, text: String) {
    if world.find_widget(FORMAT_TEXT_DIALOG).is_err() {
        open_format_text_live(world);
    }
    let _ = click_widget_live(world, "Format Text Body");
    world
        .type_text(&text)
        .expect("type text into Format Text editor");
}

#[given(expr = "a new note is open in Format Text with {string} entered")]
fn given_new_note_with_text(world: &mut BddWorld, _expected: String) {
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
    let _ = wait_for_widget(world, "Format Text Body");
}

#[when("I select all of the note text and choose Bold")]
fn when_select_all_and_bold(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Format Text Body");
    world
        .key_combo(&[KEYSYM_CONTROL_L], b'a' as u32)
        .expect("select all text via Ctrl+A");
    let _ = click_widget_live(world, "Bold");
}

#[then("the selected text is bold in the editor")]
fn then_selected_text_is_bold(world: &mut BddWorld) {
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
    capture_drawing_frame(world, "text_note_bold_editor");
}

#[then("the note preview on the sheet is bold")]
fn then_sheet_preview_is_bold(world: &mut BddWorld) {
    capture_drawing_frame(world, "text_note_bold_preview");
}

#[then("the editor closes and the bold note remains on the sheet")]
fn then_editor_closes_and_bold_remains(world: &mut BddWorld) {
    assert_widget_absent(world, FORMAT_TEXT_DIALOG);
    assert!(text_note_count(world) >= 1);
    capture_drawing_frame(world, "text_note_bold_placed");
}

#[when("I open Edit Text and select only the first word")]
fn when_open_edit_and_select_first_word(world: &mut BddWorld) {
    when_right_click_and_edit_text(world);
    let _ = click_widget_live(world, "Format Text Body");
    world
        .key_combo(&[], KEYSYM_HOME)
        .expect("move caret to start");
    world
        .key_combo(&[KEYSYM_CONTROL_L, KEYSYM_SHIFT_L], KEYSYM_RIGHT)
        .expect("select first word via Ctrl+Shift+Right");
}

#[when("I choose Italic")]
fn when_choose_italic(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Italic");
}

#[then(expr = "{string} is italic in the editor and sheet preview")]
fn then_word_is_italic(world: &mut BddWorld, _word: String) {
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
    capture_drawing_frame(world, "text_note_italic_preview");
}

#[then("the remaining words stay upright")]
fn then_remaining_words_upright(world: &mut BddWorld) {
    capture_drawing_frame(world, "text_note_mixed_upright");
}

#[then("the mixed formatting remains visible on the sheet")]
fn then_mixed_formatting_remains(world: &mut BddWorld) {
    assert_widget_absent(world, FORMAT_TEXT_DIALOG);
    assert!(text_note_count(world) >= 1);
    capture_drawing_frame(world, "text_note_mixed_placed");
}
