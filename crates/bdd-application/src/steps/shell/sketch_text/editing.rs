// SPDX-License-Identifier: GPL-2.0-only
//! Steps that change an accepted text, and the history of these changes.

use super::{canvas, content, editor};
use crate::{
    steps::{drawing::text_ui::text_in_window, expect, shell::shared::press_live_combo},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user has created and accepted lowercase b text, then exited Text to Ready")]
fn create_b(world: &mut BddWorld) {
    content::create(world, 0, "b", &[]);
}

#[given(
    "the user created and accepted lowercase b text, then opened its editor, previewed c and canceled the replacement"
)]
fn create_b_and_cancel_c(world: &mut BddWorld) {
    content::create(world, 0, "b", &[]);
    editor::reopen(world);
    editor::replace(world, "c");
    editor::close(world, false);
    canvas::expect_as_noted(world);
}

#[given("the user created and accepted unbolded lowercase c text and exited Text to Ready")]
fn create_c(world: &mut BddWorld) {
    content::create(world, 0, "c", &[]);
}

#[given("the user has created and accepted bold lowercase ab text")]
fn create_bold(world: &mut BddWorld) {
    content::create(world, 0, "ab", &["Bold"]);
    canvas::expect_styled(world, "ab", "bold", |run| run.bold);
}

#[given(
    "the user created and accepted bold lowercase ab text, exited Text, then undid and redid its creation"
)]
fn create_bold_and_redo(world: &mut BddWorld) {
    create_bold(world);
    press_live_combo(world, "Control", "z");
    canvas::expect_contents(world, &[]);
    press_live_combo(world, "Control", "y");
    canvas::expect_as_noted(world);
}

#[given(
    "the user has created and accepted lowercase ab text and reopened its editor with the content unselected"
)]
#[given("the user creates and accepts lowercase ab Text, then reopens its Format Text editor")]
#[given(
    "the user creates and accepts lowercase ab Text near the sketch origin, then reopens its Format Text editor"
)]
fn reopen_ab(world: &mut BddWorld) {
    content::create(world, 0, "ab", &[]);
    editor::reopen(world);
    editor::expect_content(world, "ab");
}

#[given(
    "the user created and accepted lowercase ab text, reopened Format Text and selected the content"
)]
#[given(
    "the user has created and accepted lowercase ab text, reopened its editor and selected the content"
)]
fn reopen_ab_and_select(world: &mut BddWorld) {
    reopen_ab(world);
    editor::select_all(world);
    canvas::note_picture(world);
}

/// A document that opens again can have another view, thus the text can be at another pixel.
#[when("the user reopens the blue Text editor and observe its settled state")]
fn reopen_blue(world: &mut BddWorld) {
    let at = canvas::pixel_of_text(world, "in blue letters", |text| {
        let mut runs = text.formatting_runs.iter().flatten();
        runs.any(canvas::is_blue)
    });
    editor::open_at(world, at);
}

#[when("the user right-clicks the glyph and choose Edit text")]
#[when("the user chooses Edit text again")]
#[given("the user reopens the blue Text in Format Text")]
#[given("the user reopens the stacked fraction in Format Text")]
fn reopen(world: &mut BddWorld) {
    editor::reopen(world);
}

#[then("Format Text opens containing b and its current formatting")]
fn window_has_b_and_format(world: &mut BddWorld) {
    editor::expect_content(world, "b");
    text_in_window(world, "b", "regular");
    super::creation::expect_new_format(world);
}

#[then("Format Text contains b")]
fn window_has_b(world: &mut BddWorld) {
    editor::expect_content(world, "b");
}

#[when("the user focuses the editor, press Ctrl+A, and type c")]
fn replace_with_c(world: &mut BddWorld) {
    canvas::note_picture(world);
    editor::replace(world, "c");
}

#[then("c replaces b in the editor and live canvas preview")]
fn c_is_shown(world: &mut BddWorld) {
    editor::expect_content(world, "c");
    canvas::expect_picture_change(world, true);
}

#[then("the original b returns on the canvas")]
fn b_is_drawn_again(world: &mut BddWorld) {
    canvas::expect_contents(world, &["b"]);
    canvas::expect_picture_change(world, false);
}

#[then("the sketch returns directly to Ready with its baseline solver count")]
#[then("the baseline solver count is retained")]
#[then("the solver count remains at its pre-edit value")]
fn ready_with_same_freedom(world: &mut BddWorld) {
    editor::expect_placing(world, false);
    expect::status(world, &["Ready"]);
    canvas::expect_noted_freedom(world);
}

#[then("no new text object is created")]
#[then("the accepted text remains")]
#[then("the saved text remains")]
fn texts_are_unchanged(world: &mut BddWorld) {
    canvas::expect_as_noted(world);
}

#[when("the user focuses the editor, press Ctrl+A, type c, and click OK")]
fn accept_c(world: &mut BddWorld) {
    replace_with_c(world);
    editor::close(world, true);
}

#[then("c replaces b and the sketch returns directly to Ready")]
fn c_is_accepted(world: &mut BddWorld) {
    editor::expect_placing(world, false);
    expect::status(world, &["Ready"]);
    canvas::expect_contents(world, &["c"]);
}

#[then("b returns without removing the text object")]
fn edit_is_undone(world: &mut BddWorld) {
    canvas::expect_as_noted(world);
    canvas::expect_picture_change(world, false);
}

#[then("c returns at the same visible location")]
fn edit_is_redone(world: &mut BddWorld) {
    canvas::expect_contents(world, &["c"]);
    canvas::expect_picture_change(world, true);
}

#[when("the user chooses Edit text, focus the editor, and press Ctrl+A")]
#[when("the user reopens Text, focus the editor and select both characters")]
fn reopen_and_select(world: &mut BddWorld) {
    canvas::note_picture(world);
    editor::reopen(world);
    editor::select_all(world);
}

#[when("the user clicks the Bold control")]
fn click_bold(world: &mut BddWorld) {
    editor::press(world, "Bold");
}

#[then("Bold is highlighted and c thickens in the editor and live preview")]
fn c_is_thick(world: &mut BddWorld) {
    expect::widget_checked(world, &["Bold"], true);
    text_in_window(world, "c", "bold");
    canvas::expect_picture_change(world, true);
}

#[then("the character content remains c")]
fn content_is_c(world: &mut BddWorld) {
    editor::expect_content(world, "c");
}

#[then("the original thinner c returns and the sketch is Ready")]
fn thin_c_returns(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    canvas::expect_as_noted(world);
    canvas::expect_picture_change(world, false);
}

#[when("the user double-clicks the text in one supported gesture")]
fn double_click_text(world: &mut BddWorld) {
    let at = editor::last_place(world);
    world.double_click_at(at).expect("double-click the text");
}

#[then("Format Text shows Bold highlighted, Tahoma, 3.05 mm and both entered characters")]
fn window_has_bold_ab(world: &mut BddWorld) {
    editor::expect_content(world, "ab");
    text_in_window(world, "ab", "bold");
    expect::widget_checked(world, &["Bold"], true);
    expect::field_value(world, "Font", "Tahoma");
    expect::field_value(world, "Size", "3.05 mm");
}

#[when("the user applies Italic and accept")]
fn accept_italic(world: &mut BddWorld) {
    editor::press(world, "Italic");
    editor::close(world, true);
}

#[then("slanted bold characters remain at Ready with 33 dimensions needed")]
#[then("the slanted appearance returns without changing the 33-dimension count")]
fn ab_is_bold_and_italic(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    canvas::expect_styled(world, "ab", "bold italic", |run| run.bold && run.italic);
    expect::dimensions_needed(world, 33);
}

#[then("upright bold characters remain")]
fn ab_is_only_bold(world: &mut BddWorld) {
    canvas::expect_styled(world, "ab", "upright bold", |run| run.bold && !run.italic);
}

#[when("the user chooses UPPERCASE")]
fn uppercase(world: &mut BddWorld) {
    editor::press(world, "UPPERCASE");
}

#[then("the lowercase content remains")]
fn content_is_lowercase(world: &mut BddWorld) {
    editor::expect_content(world, "ab");
}

#[when("the user focuses and select the content and choose UPPERCASE")]
fn uppercase_of_selection(world: &mut BddWorld) {
    canvas::note_picture(world);
    editor::select_all(world);
    editor::press(world, "UPPERCASE");
}

#[then("AB appears in the editor and preview")]
fn content_is_uppercase(world: &mut BddWorld) {
    editor::expect_content(world, "AB");
    canvas::expect_picture_change(world, true);
}

#[when("the user enables strike-through")]
fn strike_through(world: &mut BddWorld) {
    canvas::note_picture(world);
    editor::press(world, "Strikethrough");
}

#[then("a line crosses the selected uppercase characters")]
fn line_crosses_text(world: &mut BddWorld) {
    expect::widget_checked(world, &["Strikethrough"], true);
    canvas::expect_picture_change(world, true);
}
