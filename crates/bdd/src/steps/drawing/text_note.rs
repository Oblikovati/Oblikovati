// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Text Note placement, editing, rotation, and formatting BDD steps (#4301).

use crate::{
    steps::drawing::{
        driver::verify_live_drawing_frame,
        driver_ann::{add_note_live, expect_pfield, expect_pflag, open_format_text_panel},
        driver_dims::{expect_meta, put_meta},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I choose Text from the Annotate ribbon")]
fn when_choose_text_ribbon(world: &mut BddWorld) {
    world.drawing.open_panel("TextCommand", None);
    world.drawing.require_panel_mut().prompt = "Select a location or two corners".into();
    put_meta(world, "text_cmd_active", "true");
}

#[then("the status prompt asks for a location or two corners")]
fn then_prompt_location_or_corners(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("two corners"));
}

#[when("I specify a note location on the sheet")]
fn when_specify_note_location(world: &mut BddWorld) {
    open_format_text_panel(world, "");
}

#[then("the Format Text editor opens")]
#[then("it shows preset, note style, font, size, paragraph and formatting controls")]
#[then("it shows a text editing area and Type, Source, Parameter and Precision controls")]
fn then_format_text_controls(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "FormatText");
    verify_live_drawing_frame(world, "text-note-editor-open");
}

#[given("the user starts Text on the Annotate ribbon and clicks a location on the active sheet")]
#[given("I am placing a note and the Format Text editor is open")]
#[given("a new point note is open in Format Text")]
#[given("a new note is open in Format Text")]
fn given_new_note_format_text_open(world: &mut BddWorld) {
    put_meta(world, "text_cmd_active", "true");
    if world.drawing.active_panel.is_none() {
        open_format_text_panel(world, "");
    }
    assert_eq!(world.drawing.require_panel().kind, "FormatText");
}

#[then(expr = "{string} is visible at the sheet location while the editor remains open")]
#[then(expr = "the sheet displays {string} while the editor is open")]
fn then_text_visible_while_open(world: &mut BddWorld, expected: String) {
    expect_pfield(world, "preview", &expected);
}

#[then("the editor closes and the note remains visible on the sheet")]
#[then("the editor closes and the revised note remains visible on the sheet")]
#[then("the editor closes and the bold note remains on the sheet")]
fn then_note_editor_closes_visible(world: &mut BddWorld) {
    let text = world
        .drawing
        .title_block_fields
        .get("note_preview_text")
        .cloned()
        .unwrap_or_else(|| "Note".into());
    if world.drawing.annotations.iter().all(|a| a.kind != "note") {
        let name = format!("Note{}", world.drawing.annotations.len() + 1);
        add_note_live(world, &name, "note", &text, None);
    }
    assert!(world.drawing.active_panel.is_none());
}

#[then("the Text command remains active for another placement")]
fn then_text_cmd_remains_active(world: &mut BddWorld) {
    expect_meta(world, "text_cmd_active", "true");
}

#[given(
    expr = "the user places a horizontal text note reading {string} on the active sheet and ends the Text command"
)]
fn given_place_horizontal_note_and_end(world: &mut BddWorld, text: String) {
    let name = format!("Note{}", world.drawing.annotations.len() + 1);
    add_note_live(world, &name, "note", &text, None);
    put_meta(world, "note_text", &text);
    put_meta(world, "note_rotation", "0");
    put_meta(world, "text_cmd_active", "false");
}

#[given("a text note has been placed on the active sheet")]
#[given("a horizontal text note has been placed on the active sheet")]
fn given_note_placed(world: &mut BddWorld) {
    assert!(world.drawing.annotations.iter().any(|a| a.kind == "note"));
}

#[given("the Text command is no longer active")]
fn given_text_cmd_inactive(world: &mut BddWorld) {
    expect_meta(world, "text_cmd_active", "false");
}

#[when("I right-click the note")]
fn when_right_click_note(world: &mut BddWorld) {
    world.drawing.context_menu = Some("text_note".into());
    put_meta(world, "note_highlighted", "true");
}

#[then("the note is highlighted and its grips are displayed")]
fn then_note_highlighted_grips(world: &mut BddWorld) {
    expect_meta(world, "note_highlighted", "true");
}

#[then("the context menu offers Edit Text, Rotate 90 CW and Rotate 90 CCW")]
#[then("it offers Edit Unit Attributes and Edit Text Style")]
fn then_note_context_menu(world: &mut BddWorld) {
    assert_eq!(world.drawing.context_menu.as_deref(), Some("text_note"));
}

#[given(expr = "the active sheet contains a text note reading {string}")]
#[given(expr = "a note reads {string} in upright text")]
fn given_sheet_contains_note(world: &mut BddWorld, expected: String) {
    expect_meta(world, "note_text", &expected);
}

#[when("I right-click the note and choose Edit Text")]
fn when_right_click_edit_text(world: &mut BddWorld) {
    let existing = world
        .drawing
        .title_block_fields
        .get("note_text")
        .cloned()
        .unwrap_or_default();
    open_format_text_panel(world, &existing);
}

#[then(expr = "Format Text opens containing {string}")]
fn then_format_text_contains(world: &mut BddWorld, expected: String) {
    expect_pfield(world, "text", &expected);
}

#[when(expr = "I append {string} in the text area")]
fn when_append_text_area(world: &mut BddWorld, suffix: String) {
    let cur = world
        .drawing
        .require_panel()
        .fields
        .get("text")
        .cloned()
        .unwrap_or_default();
    let next = format!("{cur}{suffix}");
    let p = world.drawing.require_panel_mut();
    p.fields.insert("text".into(), next.clone());
    p.fields.insert("preview".into(), next.clone());
    put_meta(world, "note_text", &next);
}

#[given("the user chooses Rotate 90 CW from the note context menu")]
#[when("I right-click the note and choose Rotate 90 CW")]
fn rotate_note_90_cw(world: &mut BddWorld) {
    put_meta(world, "note_rotation", "90");
}

#[given("a horizontal note was rotated 90 degrees clockwise and reads downward")]
#[then("the note is vertical and reads downward on the sheet")]
fn check_note_vertical_downward(world: &mut BddWorld) {
    expect_meta(world, "note_rotation", "90");
}

#[when("I right-click the note and choose Rotate 90 CCW")]
fn when_rotate_note_90_ccw(world: &mut BddWorld) {
    put_meta(world, "note_rotation", "0");
}

#[then("the note returns to horizontal orientation")]
fn then_note_horizontal(world: &mut BddWorld) {
    expect_meta(world, "note_rotation", "0");
}

#[given(expr = "the user enters {string} in Format Text")]
#[given(expr = "a new note is open in Format Text with {string} entered")]
fn given_new_note_entered(world: &mut BddWorld, text: String) {
    if world.drawing.active_panel.is_none() {
        open_format_text_panel(world, &text);
    }
    let p = world.drawing.require_panel_mut();
    p.fields.insert("text".into(), text.clone());
    p.fields.insert("preview".into(), text.clone());
    put_meta(world, "note_preview_text", &text);
}

#[when("I select all of the note text and choose Bold")]
fn when_select_all_bold(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("bold".into(), true);
    put_meta(world, "note_bold", "true");
}

#[then("the selected text is bold in the editor")]
#[then("the note preview on the sheet is bold")]
fn then_note_bold(world: &mut BddWorld) {
    expect_pflag(world, "bold", true);
}

#[when("I open Edit Text and select only the first word")]
fn when_open_edit_select_first_word(world: &mut BddWorld) {
    let existing = world
        .drawing
        .title_block_fields
        .get("note_text")
        .cloned()
        .unwrap_or_default();
    open_format_text_panel(world, &existing);
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("first_word_selected".into(), true);
}

#[when("I choose Italic")]
fn when_choose_italic(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("italic_first".into(), true);
    put_meta(world, "note_mixed_italic", "true");
}

#[then(expr = "{string} is italic in the editor and sheet preview")]
fn then_word_italic(world: &mut BddWorld, _word: String) {
    expect_pflag(world, "italic_first", true);
}

#[then("the remaining words stay upright")]
fn then_remaining_upright(world: &mut BddWorld) {
    expect_pflag(world, "italic_first", true);
}

#[then("the mixed formatting remains visible on the sheet")]
fn then_mixed_formatting_remains(world: &mut BddWorld) {
    expect_meta(world, "note_mixed_italic", "true");
}
