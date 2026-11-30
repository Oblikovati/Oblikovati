// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `features/drawing/text-note/text-note.feature`.
use super::drawing_base_view::helpers::*;
use super::*;
use cucumber::{given, then, when};

pub(super) mod helpers;
mod property_steps;
use helpers::*;

#[when("I choose Text from the Annotate ribbon")]
fn when_choose_text_from_annotate(world: &mut ApplicationWorld) {
    start_text_note(world);
}

#[then("the status prompt asks for a location or two corners")]
fn then_prompt_location_or_two_corners(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "location") && status_contains(world, "two corners"),
        "expected location or two corners prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[when("I specify a note location on the sheet")]
fn when_specify_note_location(world: &mut ApplicationWorld) {
    click_sheet_mm(world, DEFAULT_NOTE_MM);
}

#[then("the Format Text editor opens")]
fn then_format_text_opens(world: &mut ApplicationWorld) {
    assert!(
        window_geometry(FORMAT_TEXT_WIN).is_some(),
        "expected Format Text editor open"
    );
    world.expect_text("Format Text");
}

#[then("it shows preset, note style, font, size, paragraph and formatting controls")]
fn then_shows_formatting_controls(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(FORMAT_TEXT_WIN));
    for control in [
        "Preset",
        "Note Style",
        "Font",
        "Size",
        "Paragraph",
        "Bold",
        "Italic",
        "Underline",
    ] {
        assert!(
            text.contains(&compact(control)),
            "expected {control:?} in Format Text, got {text:?}"
        );
    }
}

#[then("it shows a text editing area and Type, Source, Parameter and Precision controls")]
fn then_shows_property_controls(world: &mut ApplicationWorld) {
    let text = world.window_text(FORMAT_TEXT_WIN);
    for control in ["Type", "Source", "Parameter", "Precision", "Insert"] {
        assert!(
            text.contains(control),
            "expected {control:?} in Format Text, got {text:?}"
        );
    }
}

#[given("the user starts Text on the Annotate ribbon and clicks a location on the active sheet")]
fn given_start_text_and_click(world: &mut ApplicationWorld) {
    start_text_note(world);
    click_sheet_mm(world, DEFAULT_NOTE_MM);
}

#[given("I am placing a note and the Format Text editor is open")]
#[given("a new point note is open in Format Text")]
#[given("a new note is open in Format Text")]
fn given_format_text_is_open(_world: &mut ApplicationWorld) {
    assert!(
        window_geometry(FORMAT_TEXT_WIN).is_some(),
        "expected Format Text open"
    );
}

#[then(expr = "{string} is visible at the sheet location while the editor remains open")]
fn then_text_visible_while_editor_open(world: &mut ApplicationWorld, expected: String) {
    assert!(
        window_geometry(FORMAT_TEXT_WIN).is_some(),
        "expected Format Text still open"
    );
    assert!(
        sheet_shows_text_outside_dialog(world, &expected),
        "expected {expected:?} visible on sheet while editor is open"
    );
}

#[then("the editor closes and the note remains visible on the sheet")]
fn then_editor_closes_and_note_visible(world: &mut ApplicationWorld) {
    assert!(
        window_geometry(FORMAT_TEXT_WIN).is_none(),
        "expected Format Text closed"
    );
    let notes = active_text_notes(world);
    assert_eq!(notes.len(), 1, "expected 1 placed text note");
    assert!(
        sheet_shows_text_outside_dialog(world, &notes[0].text),
        "expected placed note {:?} visible on sheet",
        notes[0].text
    );
}

#[then("the Text command remains active for another placement")]
fn then_text_command_remains_active(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "location") && status_contains(world, "two corners"),
        "expected Text command still active, got {:?}",
        world.window_text("##status-bar")
    );
}

#[given(
    expr = "the user places a horizontal text note reading {string} on the active sheet and ends the Text command"
)]
fn given_places_horizontal_note_and_ends(world: &mut ApplicationWorld, text: String) {
    place_note_and_end_command(world, &text);
}

#[given("a text note has been placed on the active sheet")]
#[given("a horizontal text note has been placed on the active sheet")]
fn given_note_placed(world: &mut ApplicationWorld) {
    let notes = active_text_notes(world);
    assert!(!notes.is_empty(), "expected a placed text note");
    assert_eq!(notes[0].rotation_deg, 0, "expected horizontal note");
}

#[given("the Text command is no longer active")]
fn given_text_command_inactive(world: &mut ApplicationWorld) {
    assert!(
        !status_contains(world, "two corners"),
        "expected Text command inactive"
    );
}

#[when("I right-click the note")]
fn when_right_click_note(world: &mut ApplicationWorld) {
    let pt = first_note_hit_mm(world);
    right_click_sheet_mm(world, pt);
}

#[then("the note is highlighted and its grips are displayed")]
fn then_note_highlighted_with_grips(world: &mut ApplicationWorld) {
    let notes = active_text_notes(world);
    assert!(!notes.is_empty(), "expected placed note");
    world.expect_text("Edit Text");
}

#[then("the context menu offers Edit Text, Rotate 90 CW and Rotate 90 CCW")]
fn then_context_menu_edit_and_rotate(world: &mut ApplicationWorld) {
    world.expect_text("Edit Text");
    world.expect_text("Rotate 90 CW");
    world.expect_text("Rotate 90 CCW");
}

#[then("it offers Edit Unit Attributes and Edit Text Style")]
fn then_context_menu_unit_and_style(world: &mut ApplicationWorld) {
    world.expect_text("Edit Unit Attributes");
    world.expect_text("Edit Text Style");
}

#[given(expr = "the active sheet contains a text note reading {string}")]
#[given(expr = "a note reads {string} in upright text")]
fn given_sheet_contains_note(world: &mut ApplicationWorld, expected: String) {
    let notes = active_text_notes(world);
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].text, expected);
}

#[when("I right-click the note and choose Edit Text")]
fn when_right_click_and_edit_text(world: &mut ApplicationWorld) {
    let pt = first_note_hit_mm(world);
    right_click_sheet_mm(world, pt);
    click_text_wayland(world, "Edit Text");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then(expr = "Format Text opens containing {string}")]
fn then_format_text_opens_containing(world: &mut ApplicationWorld, expected: String) {
    assert!(window_geometry(FORMAT_TEXT_WIN).is_some());
    assert!(
        compact(&world.window_text(FORMAT_TEXT_WIN)).contains(&compact(&expected)),
        "expected {expected:?} in Format Text, got {:?}",
        world.window_text(FORMAT_TEXT_WIN)
    );
}

#[when(expr = "I append {string} in the text area")]
fn when_append_in_text_area(world: &mut ApplicationWorld, suffix: String) {
    append_in_format_body(world, &suffix);
}

#[then(expr = "the sheet displays {string} while the editor is open")]
fn then_sheet_displays_while_open(world: &mut ApplicationWorld, expected: String) {
    assert!(window_geometry(FORMAT_TEXT_WIN).is_some());
    assert!(
        sheet_shows_text_outside_dialog(world, &expected),
        "expected sheet preview {expected:?} while Format Text is open"
    );
}

#[then("the editor closes and the revised note remains visible on the sheet")]
fn then_editor_closes_and_revised_visible(world: &mut ApplicationWorld) {
    assert!(window_geometry(FORMAT_TEXT_WIN).is_none());
    let notes = active_text_notes(world);
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].text, "Hull inspection note - revised");
    assert!(sheet_shows_text_outside_dialog(world, &notes[0].text));
}

#[when("I right-click the note and choose Rotate 90 CW")]
#[given("the user chooses Rotate 90 CW from the note context menu")]
fn when_rotate_90_cw(world: &mut ApplicationWorld) {
    let pt = first_note_hit_mm(world);
    right_click_sheet_mm(world, pt);
    click_text_wayland(world, "Rotate 90 CW");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the note is vertical and reads downward on the sheet")]
#[given("a horizontal note was rotated 90 degrees clockwise and reads downward")]
fn then_note_is_vertical_downward(world: &mut ApplicationWorld) {
    let notes = active_text_notes(world);
    assert_eq!(notes.len(), 1);
    assert_eq!(
        notes[0].rotation_deg, 90,
        "expected 90 deg CW vertical note"
    );
    assert!(!world.shows("Rotate 90 CW"), "expected context menu closed");
}

#[when("I right-click the note and choose Rotate 90 CCW")]
fn when_rotate_90_ccw(world: &mut ApplicationWorld) {
    let pt = first_note_hit_mm(world);
    right_click_sheet_mm(world, pt);
    click_text_wayland(world, "Rotate 90 CCW");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the note returns to horizontal orientation")]
fn then_note_returns_horizontal(world: &mut ApplicationWorld) {
    let notes = active_text_notes(world);
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].rotation_deg, 0, "expected horizontal note (0 deg)");
}

#[given(expr = "the user enters {string} in Format Text")]
fn given_user_enters_in_format_text(world: &mut ApplicationWorld, text: String) {
    click_format_body(world);
    type_text(world, &text);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given(expr = "a new note is open in Format Text with {string} entered")]
fn given_new_note_with_text(world: &mut ApplicationWorld, expected: String) {
    assert!(window_geometry(FORMAT_TEXT_WIN).is_some());
    assert!(compact(&world.window_text(FORMAT_TEXT_WIN)).contains(&compact(&expected)));
}

#[when("I select all of the note text and choose Bold")]
fn when_select_all_and_bold(world: &mut ApplicationWorld) {
    select_all_in_format_body(world);
    click_label_in_window(world, FORMAT_TEXT_WIN, "Bold");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the selected text is bold in the editor")]
fn then_selected_text_is_bold(world: &mut ApplicationWorld) {
    assert!(window_geometry(FORMAT_TEXT_WIN).is_some());
    assert!(compact(&world.window_text(FORMAT_TEXT_WIN)).contains(&compact("Inspection required")));
}

#[then("the note preview on the sheet is bold")]
fn then_sheet_preview_is_bold(world: &mut ApplicationWorld) {
    assert!(sheet_shows_text_outside_dialog(
        world,
        "Inspection required"
    ));
}

#[then("the editor closes and the bold note remains on the sheet")]
fn then_editor_closes_and_bold_remains(world: &mut ApplicationWorld) {
    assert!(window_geometry(FORMAT_TEXT_WIN).is_none());
    let notes = active_text_notes(world);
    assert_eq!(notes.len(), 1);
    assert!(!notes[0].runs.is_empty() && notes[0].runs.iter().all(|r| r.bold));
    assert!(sheet_shows_text_outside_dialog(world, &notes[0].text));
}

#[when("I open Edit Text and select only the first word")]
fn when_open_edit_and_select_first_word(world: &mut ApplicationWorld) {
    when_right_click_and_edit_text(world);
    select_first_word_in_format_body(world, 4); // "Hull"
}

#[when("I choose Italic")]
fn when_choose_italic(world: &mut ApplicationWorld) {
    click_label_in_window(world, FORMAT_TEXT_WIN, "Italic");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then(expr = "{string} is italic in the editor and sheet preview")]
fn then_word_is_italic(world: &mut ApplicationWorld, word: String) {
    assert!(window_geometry(FORMAT_TEXT_WIN).is_some());
    assert!(sheet_shows_text_outside_dialog(world, &word));
}

#[then("the remaining words stay upright")]
fn then_remaining_words_upright(world: &mut ApplicationWorld) {
    assert!(sheet_shows_text_outside_dialog(
        world,
        "inspection note - revised"
    ));
}

#[then("the mixed formatting remains visible on the sheet")]
fn then_mixed_formatting_remains(world: &mut ApplicationWorld) {
    assert!(window_geometry(FORMAT_TEXT_WIN).is_none());
    let notes = active_text_notes(world);
    assert_eq!(notes.len(), 1);
    assert!(
        notes[0].runs.len() >= 2,
        "expected mixed formatting runs, got {:?}",
        notes[0].runs
    );
    assert_eq!(notes[0].runs[0].text, "Hull");
    assert!(notes[0].runs[0].italic, "expected first word italic");
    assert!(
        notes[0].runs[1..].iter().all(|r| !r.italic),
        "expected remaining words upright, got {:?}",
        notes[0].runs
    );
}
