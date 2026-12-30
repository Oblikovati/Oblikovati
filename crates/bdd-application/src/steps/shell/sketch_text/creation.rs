// SPDX-License-Identifier: GPL-2.0-only
//! Steps that place, accept, and cancel new texts.

use super::{canvas, content, editor};
use crate::{
    steps::{
        expect,
        shell::{
            live_controls::eventually,
            shared::{open_fixture_live, tap_live_key, type_live_text},
            tabs_docking_frame_group::{assert_sketch_environment, edit_sketch},
        },
        sketch3d::common_steps::{when_press_ctrl_y, when_press_ctrl_z},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{FRONT_VIEW_ORIENTATION, RIGHT_VIEW_ORIENTATION},
    wire::SetOrientationArgs,
};

/// The settings of a new text in this application and in the scenarios.
pub(super) fn expect_new_format(world: &BddWorld) {
    expect::field_value(world, "Font", "Tahoma");
    expect::field_value(world, "Size", "3.05 mm");
    expect::field_value(world, "Width", "100");
}

#[given(
    regex = r#"^a disposable copy of "(fixtures/cad/[^"]+\.opd)" is open with (its sketch|Sketch1|Sketch2) being edited(?: in (RIGHT|FRONT) view)?(?: and Arial available)?$"#
)]
fn sketch_is_edited(world: &mut BddWorld, relative: String, sketch: String, view: String) {
    open_fixture_live(world, &relative);
    edit_named_sketch(world, &sketch);
    if !view.is_empty() {
        show_view(world, &view);
    }
    canvas::note(world);
}

/// Edit the sketch with this name; "its sketch" is the only one of the part.
pub(super) fn edit_named_sketch(world: &mut BddWorld, name: &str) {
    let client = world.client().expect("wire client");
    let listed = client.sketch().list().expect("sketch.list");
    let sketches = listed.sketches.unwrap_or_default();
    let found = match name {
        "its sketch" => sketches.first(),
        name => sketches.iter().find(|sketch| sketch.name == name),
    };
    let names: Vec<_> = sketches.iter().map(|sketch| &sketch.name).collect();
    let found = found.unwrap_or_else(|| panic!("{name:?}: expected a sketch, got {names:?}"));
    let index = found.index;
    edit_sketch(world, index);
    world.sketch.active_sketch_index = Some(index);
    assert_sketch_environment(world);
}

fn show_view(world: &BddWorld, view: &str) {
    let orientation = match view {
        "RIGHT" => RIGHT_VIEW_ORIENTATION,
        _ => FRONT_VIEW_ORIENTATION,
    };
    let args = SetOrientationArgs {
        orientation,
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    client
        .view()
        .set_orientation(&args)
        .expect("view.setOrientation");
}

#[given("Text is active")]
fn text_is_active(world: &mut BddWorld) {
    editor::start(world);
}

#[given("Text has opened an empty text editor")]
#[given("Text has opened an empty Format Text editor")]
#[given("a fresh empty Format Text editor is open")]
#[given("the user starts a fresh Text placement and the editor is empty")]
fn empty_editor(world: &mut BddWorld) {
    editor::open_new(world, 0);
    editor::expect_content(world, "");
}

#[given("the new Text editor is empty with Tahoma and 3.05 mm")]
fn empty_tahoma_editor(world: &mut BddWorld) {
    empty_editor(world);
    expect::field_value(world, "Font", "Tahoma");
    expect::field_value(world, "Size", "3.05 mm");
}

#[when(
    "the user selects Text, place its insertion location, enter a short string, and accept the format dialog"
)]
fn place_and_accept(world: &mut BddWorld) {
    content::draft(world, 0, "a", &["Bold"]);
    editor::close(world, true);
}

#[then("the character remains with its accepted formatting after Escape")]
fn bold_character_remains(world: &mut BddWorld) {
    editor::leave(world);
    canvas::expect_contents(world, &["a"]);
    canvas::expect_styled(world, "a", "bold", |run| run.bold);
}

#[then("the dimensions-needed count changes from 210 to 215")]
fn freedom_is_215(world: &mut BddWorld) {
    expect::dimensions_needed(world, 215);
}

#[then("the editor closes without validation or visible text")]
#[then("the editor closes without a validation dialog or visible text")]
fn no_empty_text(world: &mut BddWorld) {
    editor::expect_open(world, false);
    expect::dialog_open(world, false);
    canvas::expect_contents(world, &[]);
}

#[then("the placement prompt remains with 28 dimensions needed")]
fn placing_at_28(world: &mut BddWorld) {
    editor::expect_placing(world, true);
    expect::dimensions_needed(world, 28);
}

#[when("the user clicks OK without entering content")]
#[when("the user accepts Format Text")]
#[when("the user accepts the dialog")]
fn accept_window(world: &mut BddWorld) {
    editor::close(world, true);
}

#[when("the user chooses the same insertion location")]
fn place_again(world: &mut BddWorld) {
    editor::place_again(world);
}

#[then("the new editor is empty")]
#[then("an empty Format Text editor opens")]
#[then("Format Text opens with an empty content editor")]
fn editor_is_empty(world: &mut BddWorld) {
    editor::expect_content(world, "");
}

#[given("the user has placed and accepted a text object containing lowercase b")]
fn accepted_b(world: &mut BddWorld) {
    content::create(world, 0, "b", &[]);
}

#[when("the user presses Ctrl+Z once")]
#[when("the user presses Ctrl+Z")]
#[when("the user undoes creation")]
fn undo(world: &mut BddWorld) {
    when_press_ctrl_z(world);
}

#[when("the user presses Ctrl+Y once")]
#[when("the user presses Ctrl+Y")]
#[when("the user redoes creation")]
#[when("the user presses Redo")]
fn redo(world: &mut BddWorld) {
    when_press_ctrl_y(world);
}

#[then("the visible text and solver count return to their pre-undo state")]
fn as_before_undo(world: &mut BddWorld) {
    canvas::expect_as_noted(world);
}

#[given("the user started Text, entered lowercase a, and canceled it")]
#[given("the user started Text, entered lowercase a, and canceled it without accepting it")]
fn canceled_a(world: &mut BddWorld) {
    editor::open_new(world, 0);
    editor::write(world, "a");
    editor::close(world, false);
    canvas::expect_contents(world, &[]);
}

#[when("the user starts Text and choose another insertion point")]
#[when("the user starts Text again and choose a new insertion location")]
#[when("the user starts another placement")]
#[when("the user starts a fresh Text placement")]
fn open_at_other_place(world: &mut BddWorld) {
    editor::open_new(world, 1);
}

#[then("the font is Tahoma, height is 3.05 mm and width is 100")]
#[then("the user records the retained formatting defaults separately from content")]
fn new_format(world: &mut BddWorld) {
    expect_new_format(world);
}

#[when("the user starts Text and selects a visible empty insertion location")]
fn open_window(world: &mut BddWorld) {
    editor::open_new(world, 0);
}

#[when("the user selects a visible insertion location")]
fn choose_place(world: &mut BddWorld) {
    editor::place(world, 0);
}

#[then("Format Text opens with an empty editor and Tahoma, 3.05 mm and width 100")]
fn empty_with_new_format(world: &mut BddWorld) {
    editor::expect_content(world, "");
    expect_new_format(world);
}

#[when("the user focuses the editor and press lowercase a")]
fn write_a(world: &mut BddWorld) {
    canvas::note_picture(world);
    editor::write(world, "a");
}

#[when("the user focuses the empty Format Text editor and press lowercase b")]
fn write_b(world: &mut BddWorld) {
    canvas::note_picture(world);
    editor::write(world, "b");
}

#[then("a appears in the editor and the live canvas preview")]
fn a_is_shown(world: &mut BddWorld) {
    editor::expect_content(world, "a");
    canvas::expect_picture_change(world, true);
}

#[then("b appears in the editor and live canvas preview")]
fn b_is_shown(world: &mut BddWorld) {
    editor::expect_content(world, "b");
    canvas::expect_picture_change(world, true);
}

#[then("Format Text closes and the pending text preview disappears")]
fn preview_is_gone(world: &mut BddWorld) {
    editor::expect_open(world, false);
    canvas::expect_picture_change(world, false);
}

#[then("Text remains available for placement")]
fn still_placing(world: &mut BddWorld) {
    editor::expect_placing(world, true);
}

#[then("the creation command exits without retained text or solver-count change")]
fn nothing_is_left(world: &mut BddWorld) {
    editor::expect_placing(world, false);
    canvas::expect_contents(world, &[]);
    canvas::expect_noted_freedom(world);
}

#[when("the user clicks OK and press Escape")]
#[when("the user clicks OK then press Escape")]
#[when("the user accepts the dialog and press Escape")]
#[when("the user accepts Format Text and press Escape")]
#[when("the user accepts and exit repeated placement")]
fn accept_and_leave(world: &mut BddWorld) {
    content::accept(world);
}

#[then("b remains visible and the sketch returns Ready")]
fn b_remains(world: &mut BddWorld) {
    editor::expect_placing(world, false);
    expect::status(world, &["Ready"]);
    canvas::expect_contents(world, &["b"]);
}

#[then("the new b text disappears and the baseline state returns")]
fn creation_is_undone(world: &mut BddWorld) {
    canvas::expect_contents(world, &[]);
    canvas::expect_picture_change(world, false);
}

#[then("b returns with its original visible appearance and position")]
fn creation_is_redone(world: &mut BddWorld) {
    canvas::expect_as_noted(world);
    canvas::expect_picture_change(world, true);
}

#[when("the user presses a then b separately")]
fn press_two_keys(world: &mut BddWorld) {
    crate::steps::drawing::text_ui::focus_text(world);
    type_live_text(world, "a");
    type_live_text(world, "b");
    editor::expect_content(world, "ab");
}

#[when("the user selects both characters and click Bold")]
fn both_bold(world: &mut BddWorld) {
    canvas::note_picture(world);
    editor::select_all(world);
    editor::press(world, "Bold");
}

#[then("the editor and live preview thicken without changing the entered characters")]
fn both_are_thick(world: &mut BddWorld) {
    crate::steps::drawing::text_ui::text_in_window(world, "ab", "bold");
    editor::expect_content(world, "ab");
    canvas::expect_picture_change(world, true);
}

#[then("the bold text remains at Ready with 33 dimensions needed")]
#[then("the bold result returns with 33 dimensions needed")]
fn bold_ab_at_33(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    canvas::expect_styled(world, "ab", "bold", |run| run.bold);
    expect::dimensions_needed(world, 33);
}

#[then("the text disappears and 28 dimensions needed returns")]
fn no_text_at_28(world: &mut BddWorld) {
    canvas::expect_contents(world, &[]);
    expect::dimensions_needed(world, 28);
}

/// The window closes on Escape only when the keyboard is in it.
#[when("the user clicks Cancel in Format Text")]
#[when("the user cancels the unchanged editor")]
#[when("the user cancels the unchanged existing-text editor")]
fn cancel_window(world: &mut BddWorld) {
    editor::close(world, false);
}

#[when("the user drags a visible text box and releases")]
fn drag_box(world: &mut BddWorld) {
    editor::drag_box(world, 1);
}

#[given("Arial and Tahoma fonts are available")]
fn fonts_are_offered(world: &mut BddWorld) {
    editor::open_new(world, 0);
    editor::open_list(world, "Font");
    eventually("fonts of the list", || {
        ["Arial", "Tahoma"].into_iter().try_for_each(|font| {
            crate::steps::shell::live_controls::menu_row(world, font).map(|_| ())
        })
    });
    tap_live_key(world, "Escape");
    editor::close(world, false);
    editor::leave(world);
}
