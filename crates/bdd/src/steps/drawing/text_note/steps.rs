// SPDX-License-Identifier: GPL-2.0-only
//! A user places, edits, and turns a note.

use super::{NOTE_MM, PROMPT, open_new_note, place_note, start_text};
use crate::{
    steps::{
        drawing::{
            helpers::{click_until_widget, sheet_mm_to_screen},
            text_ui::{
                FORMAT_TEXT, choose_in_text_menu, focus_text, right_click_text, text_area_holds,
                text_on_sheet, write_text,
            },
            view_ui::wait_for_marks,
        },
        expect,
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::time::Duration;

const NOTE: &str = "Hull inspection note";
const REVISED: &str = "Hull inspection note - revised";
const KEYSYM_END: u32 = 0xFF57;
const TURN_TIME: Duration = Duration::from_secs(4);

#[when("I choose Text from the Annotate ribbon")]
fn choose_text(world: &mut BddWorld) {
    start_text(world);
}

#[then("the status prompt asks for a location or two corners")]
fn prompt_asks_for_a_location(world: &mut BddWorld) {
    expect::status(world, &["location", "two corners"]);
}

#[when("I specify a note location on the sheet")]
fn specify_location(world: &mut BddWorld) {
    let place = sheet_mm_to_screen(world, NOTE_MM);
    click_until_widget(world, place, FORMAT_TEXT);
}

#[then("the Format Text editor opens")]
#[given("I am placing a note and the Format Text editor is open")]
#[given("a new point note is open in Format Text")]
#[given("a new note is open in Format Text")]
fn window_is_open(world: &mut BddWorld) {
    expect::panel_open(world, &[FORMAT_TEXT], true);
}

#[then("it shows preset, note style, font, size, paragraph and formatting controls")]
fn shows_format_controls(world: &mut BddWorld) {
    let controls = [
        "Style Preset",
        "Note Style",
        "Font",
        "Size",
        "Paragraph",
        "Bold",
        "Italic",
    ];
    expect::text_shown(world, &controls);
}

#[then("it shows a text editing area and Type, Source, Parameter and Precision controls")]
fn shows_property_controls(world: &mut BddWorld) {
    text_area_holds(world, "");
    expect::text_shown(
        world,
        &["Type", "Source", "Parameter", "Precision", "Insert"],
    );
}

#[given("the user starts Text on the Annotate ribbon and clicks a location on the active sheet")]
#[given("the user starts Text and clicks a sheet location to open Format Text")]
#[when("I choose Text and click once at a sheet location")]
fn start_and_click(world: &mut BddWorld) {
    open_new_note(world);
}

#[then(expr = "{string} is visible at the sheet location while the editor remains open")]
#[then(expr = "the sheet displays {string} while the editor is open")]
#[then(expr = "the sheet displays {string} at the note location while the editor remains open")]
fn sheet_shows_text_behind_window(world: &mut BddWorld, text: String) {
    expect::panel_open(world, &[FORMAT_TEXT], true);
    assert_at_place(world, &text);
}

/// The lower left corner of a note is where the user clicked.
fn assert_at_place(world: &BddWorld, text: &str) {
    let [left, top, _, height] = text_on_sheet(world, text, "regular");
    let [x, y] = sheet_mm_to_screen(world, NOTE_MM);
    let gap = (left - x).abs().max((top + height - y).abs());
    assert!(
        gap <= height,
        "{text:?} at {left}, {top}: expected it near {x}, {y}"
    );
}

#[then("the editor closes and the note remains visible on the sheet")]
fn note_remains(world: &mut BddWorld) {
    expect::panel_open(world, &[FORMAT_TEXT], false);
    assert_at_place(world, NOTE);
}

#[then("the Text command remains active for another placement")]
fn command_continues(world: &mut BddWorld) {
    expect::status(world, &[PROMPT]);
    let place = sheet_mm_to_screen(world, [NOTE_MM[0], NOTE_MM[1] - 30.0]);
    click_until_widget(world, place, FORMAT_TEXT);
}

#[given(
    expr = "the user places a horizontal text note reading {string} on the active sheet and ends the Text command"
)]
fn place_and_end(world: &mut BddWorld, text: String) {
    place_note(world, &text);
}

#[given("a text note has been placed on the active sheet")]
#[given("a horizontal text note has been placed on the active sheet")]
#[then("the note returns to horizontal orientation")]
fn note_is_horizontal(world: &mut BddWorld) {
    let [_, _, width, height] = text_on_sheet(world, NOTE, "regular");
    assert!(
        width > 2 * height,
        "{width} x {height}: expected a level text"
    );
}

#[given("the Text command is no longer active")]
fn command_ended(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[when("I right-click the note")]
fn right_click_note(world: &mut BddWorld) {
    right_click_text(world, NOTE);
}

#[then("the note is highlighted and its grips are displayed")]
fn note_has_grips(world: &mut BddWorld) {
    let frame = wait_for_marks(world, "Selected Text", 1)[0];
    let text = text_on_sheet(world, NOTE, "regular");
    let gap = (0..4).map(|k| (frame[k] - text[k]).abs()).max();
    assert!(gap <= Some(2), "frame {frame:?}: expected it at {text:?}");
    wait_for_marks(world, "Text Grip", 4);
}

#[then("the context menu offers Edit Text, Rotate 90 CW and Rotate 90 CCW")]
fn menu_edits_and_turns(world: &mut BddWorld) {
    let commands = ["Edit Text", "Rotate 90 CW", "Rotate 90 CCW"];
    expect::widget_enabled(world, &commands, true);
}

#[then("it offers Edit Unit Attributes and Edit Text Style")]
fn menu_offers_unit_and_style(world: &mut BddWorld) {
    // The application shows the two commands but cannot start them yet (#4434).
    expect::widget_enabled(world, &["Edit Unit Attributes", "Edit Text Style"], true);
}

#[given(expr = "the active sheet contains a text note reading {string}")]
#[given(expr = "a note reads {string} in upright text")]
fn sheet_has_note(world: &mut BddWorld, text: String) {
    text_on_sheet(world, &text, "regular");
}

#[when("I right-click the note and choose Edit Text")]
fn edit_note(world: &mut BddWorld) {
    choose_in_text_menu(world, NOTE, "Edit Text");
}

#[then(expr = "Format Text opens containing {string}")]
fn window_has_text(world: &mut BddWorld, text: String) {
    expect::panel_open(world, &[FORMAT_TEXT], true);
    text_area_holds(world, &text);
}

#[when(expr = "I append {string} in the text area")]
fn append_text(world: &mut BddWorld, suffix: String) {
    focus_text(world);
    world.key_combo(&[], KEYSYM_END).expect("press End");
    world.type_text(&suffix).expect("type at the end");
}

#[then("the editor closes and the revised note remains visible on the sheet")]
fn revised_note_remains(world: &mut BddWorld) {
    expect::panel_open(world, &[FORMAT_TEXT], false);
    assert_at_place(world, REVISED);
}

#[when("I right-click the note and choose Rotate 90 CW")]
#[given("the user chooses Rotate 90 CW from the note context menu")]
fn turn_clockwise(world: &mut BddWorld) {
    choose_in_text_menu(world, NOTE, "Rotate 90 CW");
}

#[then("the context menu closes")]
fn menu_closes(world: &mut BddWorld) {
    expect::text_absent(world, &["Rotate 90 CW"]);
    expect::menu_open(world, false);
}

#[then("the note is vertical and reads downward on the sheet")]
#[given("a horizontal note was rotated 90 degrees clockwise and reads downward")]
fn note_reads_downward(world: &mut BddWorld) {
    let mut seen = [0; 4];
    // The menu closes some frames before the sheet shows the turned text.
    let turned = wait_for(TURN_TIME, || {
        seen = text_on_sheet(world, NOTE, "regular");
        (seen[3] > 2 * seen[2]).then_some(())
    });
    let [_, top, width, height] = seen;
    assert!(
        turned.is_some(),
        "{width} x {height}: expected an upright text"
    );
    // The first letter stays at the location, and a text that reads downward goes below it.
    let [_, y] = sheet_mm_to_screen(world, NOTE_MM);
    assert!((top - y).abs() <= width, "top {top}: expected it at {y}");
}

#[when("I right-click the note and choose Rotate 90 CCW")]
fn turn_back(world: &mut BddWorld) {
    choose_in_text_menu(world, NOTE, "Rotate 90 CCW");
}

#[given(expr = "the user enters {string} in Format Text")]
#[when(expr = "I enter {string} in the text area")]
fn enter_text(world: &mut BddWorld, text: String) {
    write_text(world, &text);
}

#[given(expr = "a new note is open in Format Text with {string} entered")]
fn new_note_has_text(world: &mut BddWorld, text: String) {
    window_has_text(world, text);
}

#[then("the note remains visible on the sheet")]
fn parameter_note_remains(world: &mut BddWorld) {
    expect::panel_open(world, &[FORMAT_TEXT], false);
    assert_at_place(world, "5.906");
}

#[then("the editor closes and the displayed value remains on the sheet")]
fn sheet_number_remains(world: &mut BddWorld) {
    expect::panel_open(world, &[FORMAT_TEXT], false);
    assert_at_place(world, "2");
}
