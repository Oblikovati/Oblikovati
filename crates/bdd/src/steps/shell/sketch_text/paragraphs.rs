// SPDX-License-Identifier: GPL-2.0-only
//! Steps for the paragraphs of a text: alignment, spacing, numbers, and bullets.

use super::{
    canvas,
    content::{self, BLUE},
    editor,
    formatting::expect_rows,
};
use crate::{
    steps::{
        expect,
        shell::{
            live_controls::{click_menu_row, menu_row},
            shared::{tap_live_key, type_live_text},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const NUMBERING: &str = "Numbering";
/// The styles by their first two marks.
const NUMBER_STYLES: [&str; 5] = ["1. 2.", "a. b.", "A. B.", "i. ii.", "I. II."];
/// The saved text of the fixture has this content: the numbers and their indentation are letters.
const NUMBERED: &str = "  1. a\n  2. b";

#[when("the user opens the numbering dropdown")]
fn open_numbering(world: &mut BddWorld) {
    editor::open_list(world, NUMBERING);
}

#[then("numeric, lower and upper alphabetic, and lower and upper Roman styles are offered")]
fn styles_are_offered(world: &mut BddWorld) {
    expect_rows(world, &NUMBER_STYLES);
}

/// One scenario opens the list in the step before, and a different one does not.
#[when("the user chooses numeric numbering")]
fn choose_numbers(world: &mut BddWorld) {
    canvas::note_picture(world);
    if menu_row(world, NUMBER_STYLES[0]).is_err() {
        open_numbering(world);
    }
    click_menu_row(world, NUMBER_STYLES[0]);
}

#[then("a 1. prefix and indentation appear for the content")]
fn one_number(world: &mut BddWorld) {
    editor::expect_content(world, "  1. ab");
    canvas::expect_picture_change(world, true);
}

#[when("the user positions the caret at the end and insert diameter from the symbol palette")]
fn append_diameter(world: &mut BddWorld) {
    canvas::note_picture(world);
    content::append_diameter(world);
}

#[given(
    "the user reopens the ab Text, selects its content and previews centered horizontal and middle vertical alignment, double spacing, numeric numbering and a diameter symbol"
)]
fn draft_paragraph_edits(world: &mut BddWorld) {
    canvas::note_picture(world);
    editor::reopen(world);
    editor::select_all(world);
    editor::press(world, "Center");
    editor::press(world, "Middle");
    editor::choose(world, "Line Spacing", "Double");
    editor::choose(world, NUMBERING, NUMBER_STYLES[0]);
    content::append_diameter(world);
}

#[given("those paragraph and symbol edits have not been accepted")]
fn edits_are_pending(world: &mut BddWorld) {
    editor::expect_content(world, "  1. ab\u{2300}");
    canvas::expect_as_noted(world);
}

#[then("the saved unnumbered character content and placement return")]
fn saved_content_returns(world: &mut BddWorld) {
    editor::expect_open(world, false);
    canvas::expect_as_noted(world);
    canvas::expect_picture_change(world, false);
}

#[then("the blue underline and linked 10.000 remain")]
fn blue_and_link_remain(world: &mut BddWorld) {
    let style = format!("{BLUE} underlined");
    canvas::expect_styled(world, "ab", &style, |run| {
        run.underline && canvas::is_blue(run)
    });
    content::expect_linked(world, "10.000");
}

fn type_two_paragraphs(world: &mut BddWorld) {
    type_live_text(world, "a");
    tap_live_key(world, "Return");
    type_live_text(world, "b");
    editor::expect_content(world, "a\nb");
}

#[when("the user focuses the editor and press a, Return, and b")]
fn write_two_paragraphs(world: &mut BddWorld) {
    crate::steps::drawing::text_ui::focus_text(world);
    type_two_paragraphs(world);
}

#[when("the user selects both paragraphs and click Bullets")]
fn add_bullets(world: &mut BddWorld) {
    editor::select_all(world);
    editor::press(world, "Bullets");
}

#[then("each paragraph has a bullet marker")]
fn two_bullets(world: &mut BddWorld) {
    editor::expect_content(world, "  \u{2022} a\n  \u{2022} b");
}

#[then("the editor shows 1. for a and 2. for b")]
fn two_numbers(world: &mut BddWorld) {
    editor::expect_content(world, NUMBERED);
}

fn expect_numbered(world: &BddWorld) {
    canvas::expect_texts(world, &format!("{NUMBERED:?}"), |texts| {
        texts.iter().any(|text| text.content == NUMBERED)
    });
}

#[then("the numbered Text remains and Ready shows 42 dimensions needed")]
fn numbered_at_42(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect_numbered(world);
    expect::dimensions_needed(world, 42);
}

#[given(
    "Sketch2 contains two stacked fractions, a and b paragraphs with literal numeric prefixes, Text linked to d0, and Text with filename and two-decimal d0 fields"
)]
fn file_has_all_texts(world: &mut BddWorld) {
    content::expect_fractions(world, 2);
    expect_numbered(world);
    content::expect_linked(world, "10.000");
    content::expect_linked(world, "10.00");
}

#[given(
    "the user edits the paragraph Text, replaces its content with a and b on separate lines, applies numeric numbering to both paragraphs and accepts the edit"
)]
fn number_paragraphs(world: &mut BddWorld) {
    let at = canvas::pixel_of_text(world, NUMBERED, |text| text.content == NUMBERED);
    editor::open_at(world, at);
    editor::select_all(world);
    type_two_paragraphs(world);
    editor::select_all(world);
    choose_numbers(world);
    two_numbers(world);
    content::accept(world);
}

#[then("both stacked fractions remain")]
fn two_fractions(world: &mut BddWorld) {
    content::expect_fractions(world, 2);
}

#[then("the two numbered paragraphs retain a and b with prefixes 1. and 2.")]
fn numbers_remain(world: &mut BddWorld) {
    expect_numbered(world);
}
