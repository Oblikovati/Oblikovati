// SPDX-License-Identifier: GPL-2.0-only
//! Steps for the fonts, sizes, colors, and the text box of the Format Text window.

use super::{
    canvas,
    content::{self, BLUE, BLUE_SWATCH, COLOR},
    creation::edit_named_sketch,
    editor,
};
use crate::{
    steps::{
        drawing::text_ui::text_in_window,
        expect,
        shell::{
            live_controls::{click, click_menu_row, eventually, menu_row, nodes},
            open_document_wire,
            shared::press_live_combo,
            verify,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::CloseDocumentArgs;

/// The place of the row of the window before its spacing changes.
const EDITOR_ROW: &str = "editor row";
const FILL: &str = "Fill Color";
const BOX_DIRECTION: &str = "Text Box Orientation";
const QUARTER_TURN: &str = "Rotate 90°";
/// The styles that a text of the persistence scenarios has.
const SAVED_STYLES: [&str; 2] = ["Bold", "Italic"];

#[given("the user created bold italic lowercase ab text and selected it in Format Text")]
fn select_bold_italic(world: &mut BddWorld) {
    content::create(world, 0, "ab", &SAVED_STYLES);
    editor::reopen(world);
    editor::select_all(world);
}

#[when("the user opens the font list and choose Arial")]
fn choose_arial(world: &mut BddWorld) {
    canvas::note_picture(world);
    editor::choose(world, "Font", "Arial");
}

#[then("the font field shows Arial and the preview changes")]
fn arial_is_shown(world: &mut BddWorld) {
    expect::field_value(world, "Font", "Arial");
    canvas::expect_picture_change(world, true);
}

#[then("the font field shows Arial")]
fn font_is_arial(world: &mut BddWorld) {
    expect::field_value(world, "Font", "Arial");
}

#[when("the user opens the height list and choose 6.10 mm")]
fn choose_height(world: &mut BddWorld) {
    canvas::note_picture(world);
    editor::choose(world, "Size", "6.10 mm");
}

#[then("the preview enlarges and the height field shows 6.10 mm")]
fn height_is_shown(world: &mut BddWorld) {
    expect::field_value(world, "Size", "6.10 mm");
    canvas::expect_picture_change(world, true);
}

#[given("the user entered lowercase ab in Format Text, selected the content and left width at 100")]
fn draft_ab(world: &mut BddWorld) {
    content::draft(world, 0, "ab", &[]);
    expect::field_value(world, "Width", "100");
}

#[when("the user enables Underline and open Color")]
fn underline_and_color(world: &mut BddWorld) {
    editor::press(world, "Underline");
    editor::press(world, COLOR);
}

#[when("the user selects a blue basic swatch and accept Color")]
fn choose_blue(world: &mut BddWorld) {
    content::choose_blue(world);
}

#[then("Format Text shows a blue swatch")]
fn swatch_is_blue(world: &mut BddWorld) {
    editor::expect_open(world, true);
    expect::field_value(world, COLOR, BLUE);
}

#[when("the user replaces width 100 with separately entered digits 5 and 0 and press Tab")]
fn type_width_50(world: &mut BddWorld) {
    canvas::note_picture(world);
    editor::type_in(world, "Width", "50");
}

#[then("width is 50 and the preview changes")]
fn width_is_50(world: &mut BddWorld) {
    expect::field_value(world, "Width", "50");
    canvas::expect_picture_change(world, true);
}

#[then("blue underlined characters remain on canvas")]
fn blue_underlined_remain(world: &mut BddWorld) {
    let fits = |run: &oblikovati_api::types::SketchTextRun| run.underline && canvas::is_blue(run);
    canvas::expect_styled(world, "ab", "blue underlined", fits);
}

fn create_text_and_link(world: &mut BddWorld, styles: &[&str]) {
    // The text to edit is the last one, thus a step can open it again.
    content::create_linked(world, 1);
    content::create(world, 0, "ab", styles);
}

#[given(
    "the user creates and accepts bold italic lowercase ab Text and separate Text linked to the 10 mm d0 model parameter"
)]
fn bold_italic_and_link(world: &mut BddWorld) {
    create_text_and_link(world, &SAVED_STYLES);
}

#[given(
    "the user creates and accepts bold italic underlined blue lowercase ab Text and separate Text linked to the 10 mm d0 model parameter"
)]
fn all_styles_and_link(world: &mut BddWorld) {
    create_text_and_link(world, &["Bold", "Italic", "Underline", BLUE]);
}

#[given(
    "the user creates and accepts blue underlined lowercase ab Text and separate Text linked to the 10 mm d0 model parameter"
)]
fn blue_underlined_and_link(world: &mut BddWorld) {
    create_text_and_link(world, &["Underline", BLUE]);
}

#[given(
    "the user reopens the ab Text, selects its content, chooses Arial and 6.10 mm, enables underline, selects a blue swatch and sets width to 50"
)]
fn change_all_formats(world: &mut BddWorld) {
    editor::reopen(world);
    editor::select_all(world);
    editor::choose(world, "Font", "Arial");
    editor::choose(world, "Size", "6.10 mm");
    content::give_style(world, "Underline");
    content::give_style(world, BLUE);
    editor::type_in(world, "Width", "50");
}

#[given("the user accepts the formatting, finishes Sketch2 and saves the disposable document")]
fn accept_and_save(world: &mut BddWorld) {
    content::accept(world);
    finish_and_save(world);
}

#[when("the user finishes the sketch and saves the disposable document")]
fn finish_and_save(world: &mut BddWorld) {
    click(world, "button", "Finish Sketch");
    crate::steps::shell::live_controls::await_absent(world, "button", "Finish Sketch");
    press_live_combo(world, "Control", "s");
    eventually("saved document", || {
        let is_dirty = verify::active_doc(world).dirty;
        (!is_dirty)
            .then_some(())
            .ok_or_else(|| "expected no change after Ctrl+S".into())
    });
}

#[when("the user closes and reopens that document in the same application session")]
fn close_and_reopen(world: &mut BddWorld) {
    let path = world.shell.active_document_path.clone();
    let path = path.expect("the file of the open document");
    let id = verify::active_doc(world).id;
    let client = world.client().expect("wire client");
    let args = CloseDocumentArgs { id, force: false };
    client.documents().close(&args).expect("documents.close");
    open_document_wire(world, &path);
}

#[when("the user chooses Edit Sketch for Sketch2")]
fn edit_second_sketch(world: &mut BddWorld) {
    edit_named_sketch(world, "Sketch2");
}

#[when(
    "the user closes the disposable document, reopens it and edits Sketch2 in the same application session"
)]
fn reopen_and_edit(world: &mut BddWorld) {
    close_and_reopen(world);
    edit_second_sketch(world);
}

#[then("both text objects remain and the sketch shows 38 dimensions needed")]
fn two_texts_at_38(world: &mut BddWorld) {
    canvas::expect_texts(world, "two texts", |texts| texts.len() == 2);
    content::expect_linked(world, "10.000");
    expect::dimensions_needed(world, 38);
}

#[then("height is 6.10 mm, width is 50 and the color swatch is blue")]
fn saved_formats_are_shown(world: &mut BddWorld) {
    expect::field_value(world, "Size", "6.10 mm");
    expect::field_value(world, "Width", "50");
    expect::field_value(world, COLOR, BLUE);
}

#[then("Bold, Italic and Underline are highlighted")]
fn styles_are_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Bold", "Italic", "Underline"], true);
}

#[then("the font field shows Tahoma rather than the earlier Arial preview")]
fn font_is_tahoma(world: &mut BddWorld) {
    expect::field_value(world, "Font", "Tahoma");
}

#[given("the Text Box control is available")]
fn text_box_is_offered(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Text Box"], true);
}

#[when("the user clicks it and open its newly enabled selector")]
fn open_box_directions(world: &mut BddWorld) {
    editor::press(world, "Text Box");
    editor::open_list(world, BOX_DIRECTION);
}

fn box_directions(world: &BddWorld) -> Vec<String> {
    let rows = nodes(world).into_iter();
    let rows = rows.filter(|it| it.role == "list item" && it.name.starts_with("Rotate"));
    rows.map(|it| it.name).collect()
}

#[then("four orientation glyph choices appear")]
fn four_directions(world: &mut BddWorld) {
    eventually("orientations of the text box", || {
        let rows = box_directions(world);
        let message = || format!("expected four, got {rows:?}");
        (rows.len() == 4).then_some(()).ok_or_else(message)
    });
}

#[when("the user chooses the second option and center the preview")]
fn choose_second_direction(world: &mut BddWorld) {
    canvas::note_picture(world);
    let second = box_directions(world).into_iter().nth(1);
    click_menu_row(world, &second.expect("a second orientation"));
    editor::press(world, "Center");
}

#[given(
    "the user enables Text Box, selects the second orientation option and chooses center alignment"
)]
fn turn_box_and_center(world: &mut BddWorld) {
    open_box_directions(world);
    choose_second_direction(world);
}

/// The scenario tells the direction of the letters. The user did not accept the text, thus only
/// the window and the canvas have the new direction.
#[then("the RIGHT-view text becomes horizontally readable")]
fn text_is_turned(world: &mut BddWorld) {
    canvas::expect_picture_change(world, true);
    expect::field_value(world, BOX_DIRECTION, QUARTER_TURN);
    let camera = world.client().expect("wire client").view().camera();
    let up = camera.expect("view.getCamera").up;
    // In the RIGHT view, the X axis of the YZ sketch is upright when model Y is up.
    assert!(up.y.abs() > 0.99, "model Y up: expected it, got {up:?}");
}

#[when("the user opens Background Fill")]
fn open_fill(world: &mut BddWorld) {
    canvas::note_picture(world);
    editor::press(world, "Background Fill");
    expect::panel_open(world, &[FILL], true);
}

#[then("Fill Color has Sheet Color checked and color controls unavailable")]
fn fill_has_sheet_color(world: &mut BddWorld) {
    expect::widget_checked(world, &["Sheet Color"], true);
    expect::widget_enabled(world, &[BLUE_SWATCH], false);
}

#[when("the user cancels Fill Color")]
fn cancel_fill(world: &mut BddWorld) {
    click(world, "button", "Cancel");
    expect::dialog_absent(world, FILL);
}

#[then("Format Text returns without a fill-color edit")]
fn fill_is_unchanged(world: &mut BddWorld) {
    editor::expect_open(world, true);
    canvas::expect_picture_change(world, false);
}

#[given(
    "the user reopens the lowercase Text, chooses the diameter symbol from the symbol palette and cancels that edit"
)]
fn use_and_cancel_diameter(world: &mut BddWorld) {
    editor::reopen(world);
    content::append_diameter(world);
    editor::close(world, false);
    canvas::expect_as_noted(world);
}

#[given(
    "the user reopens the lowercase Text, selects its content and previews uppercase and strike-through"
)]
fn draft_uppercase(world: &mut BddWorld) {
    editor::reopen(world);
    editor::select_all(world);
    editor::press(world, "UPPERCASE");
    editor::press(world, "Strikethrough");
    editor::expect_content(world, "AB");
}

/// The button beside the palette puts in the symbol of the last choice.
#[when("the user positions the caret at the end and uses the remembered diameter button")]
fn insert_last_symbol(world: &mut BddWorld) {
    content::caret_to_end(world);
    editor::press(world, content::DIAMETER);
}

const DIAMETER_TEXT: &str = "AB\u{2300}";

#[then("horizontal blue AB with diameter remains at Ready with 35 dimensions needed")]
#[then("the combined uppercase symbol result returns with 35 dimensions needed")]
fn blue_diameter_at_35(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    canvas::expect_styled(world, DIAMETER_TEXT, "blue", canvas::is_blue);
    expect::dimensions_needed(world, 35);
}

#[then("linked Text still displays 10.000")]
#[then("the linked Text remains 10.000")]
#[then("the earlier linked Text still displays 10.000")]
#[then("the earlier linked field remains 10.000")]
fn link_is_unchanged(world: &mut BddWorld) {
    content::expect_linked(world, "10.000");
}

#[then("the prior lowercase vertical baseline returns with 38 dimensions needed")]
fn lowercase_at_38(world: &mut BddWorld) {
    canvas::expect_as_noted(world);
    expect::dimensions_needed(world, 38);
}

#[when("the user acknowledges the message, enter 6, and press Tab")]
fn acknowledge_and_type_6(world: &mut BddWorld) {
    click(world, "button", "OK");
    editor::type_in(world, "Size", "6");
}

#[when("the user opens line spacing")]
fn open_spacing(world: &mut BddWorld) {
    editor::open_list(world, "Line Spacing");
}

#[then("Single is checked and Double, 1.5 Lines, Multiple and Exactly are offered")]
fn spacings_are_offered(world: &mut BddWorld) {
    expect::field_value(world, "Line Spacing", "Single");
    expect_rows(
        world,
        &["Single", "Double", "1.5 Lines", "Multiple", "Exactly"],
    );
}

/// The open list has a row with each of these names.
pub(super) fn expect_rows(world: &BddWorld, names: &[&str]) {
    eventually("rows of the list", || {
        let mut names = names.iter();
        names.try_for_each(|name| menu_row(world, name).map(|_| ()))
    });
}

#[when("the user chooses Double")]
fn choose_double(world: &mut BddWorld) {
    let top = editor::row_top(world, "ab");
    let memory = &mut world.shell.places_before;
    memory.insert(EDITOR_ROW.into(), [0, top, 0, 0]);
    click_menu_row(world, "Double");
}

#[then("the displayed editor rows have increased separation")]
fn rows_are_apart(world: &mut BddWorld) {
    expect::field_value(world, "Line Spacing", "Double");
    let place = world.shell.places_before.get(EDITOR_ROW);
    let [_, before, ..] = *place.expect("the place of the row before this step");
    eventually("room above the row of the window", || {
        let top = editor::row_top(world, "ab");
        let message = || format!("expected the row below {before}, got {top}");
        (top > before).then_some(()).ok_or_else(message)
    });
}

#[when("the user selects center horizontal and middle vertical alignment")]
fn center_and_middle(world: &mut BddWorld) {
    canvas::note_picture(world);
    editor::press(world, "Center");
    editor::press(world, "Middle");
}

#[then("the selected controls are highlighted and canvas placement changes")]
fn alignment_is_shown(world: &mut BddWorld) {
    expect::widget_checked(world, &["Center", "Middle"], true);
    canvas::expect_picture_change(world, true);
}

#[then("the diameter symbol appears in the editor and preview")]
fn diameter_is_shown(world: &mut BddWorld) {
    // The numbering of the step before this one is in front of the letters.
    text_in_window(world, "1. ab\u{2300}", "regular");
    canvas::expect_picture_change(world, true);
}

#[then("the height display returns to 6.10 mm")]
fn height_is_610(world: &mut BddWorld) {
    expect::field_value(world, "Size", "6.10 mm");
}
