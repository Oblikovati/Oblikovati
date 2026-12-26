// SPDX-License-Identifier: GPL-2.0-only
//! Bold and italic letters in a note.

use crate::{
    KEYSYM_CONTROL_L, KEYSYM_SHIFT_L,
    steps::{
        drawing::text_ui::{
            FORMAT_TEXT, choose_in_text_menu, focus_text, text_in_window, text_on_sheet,
        },
        expect,
        shell::shared::click_control,
    },
    world::BddWorld,
};
use cucumber::{then, when};

const BOLD: &str = "Inspection required";
const MIXED: &str = "Hull inspection note - revised";
const KEYSYM_HOME: u32 = 0xFF50;
const KEYSYM_RIGHT: u32 = 0xFF53;

#[when("I select all of the note text and choose Bold")]
fn make_all_bold(world: &mut BddWorld) {
    focus_text(world);
    let select_all = world.key_combo(&[KEYSYM_CONTROL_L], u32::from(b'a'));
    select_all.expect("press Ctrl+A");
    click_control(world, "Bold");
}

#[then("the selected text is bold in the editor")]
fn window_is_bold(world: &mut BddWorld) {
    expect::widget_checked(world, &["Bold"], true);
    text_in_window(world, BOLD, "bold");
}

#[then("the note preview on the sheet is bold")]
fn preview_is_bold(world: &mut BddWorld) {
    text_on_sheet(world, BOLD, "bold");
}

#[then("the editor closes and the bold note remains on the sheet")]
fn bold_note_remains(world: &mut BddWorld) {
    expect::panel_open(world, &[FORMAT_TEXT], false);
    text_on_sheet(world, BOLD, "bold");
}

#[when("I open Edit Text and select only the first word")]
fn select_first_word(world: &mut BddWorld) {
    choose_in_text_menu(world, MIXED, "Edit Text");
    focus_text(world);
    world.key_combo(&[], KEYSYM_HOME).expect("press Home");
    // Ctrl+Shift+Right also takes the space after the word.
    for _ in "Hull".chars() {
        let selected = world.key_combo(&[KEYSYM_SHIFT_L], KEYSYM_RIGHT);
        selected.expect("press Shift+Right");
    }
}

#[when("I choose Italic")]
fn choose_italic(world: &mut BddWorld) {
    click_control(world, "Italic");
}

#[then(expr = "{string} is italic in the editor and sheet preview")]
fn word_is_italic(world: &mut BddWorld, word: String) {
    text_in_window(world, &word, "italic");
    text_on_sheet(world, MIXED, "italic");
}

#[then("the remaining words stay upright")]
fn other_words_are_upright(world: &mut BddWorld) {
    text_in_window(world, "inspection note - revised", "regular");
}

#[then("the mixed formatting remains visible on the sheet")]
fn mixed_note_remains(world: &mut BddWorld) {
    expect::panel_open(world, &[FORMAT_TEXT], false);
    text_on_sheet(world, MIXED, "italic");
}
