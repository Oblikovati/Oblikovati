// SPDX-License-Identifier: GPL-2.0-only
//! Steps that give a new name to the dimension, and the refusal of a name.

use super::{
    super::{annotation, ops, round_tool},
    window,
};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then, when};

const REFUSAL: &str = "Set Dimension and Tolerance Settings";
const LENGTH: &str = "20 mm";

fn rename(world: &mut BddWorld, name: &str) {
    window::ready(world);
    window::put(world, "Name", name);
}

fn see_title(world: &BddWorld, name: &str) {
    round_tool::editor_holds(world, name, LENGTH);
}

#[given("the 20 mm arc-length dimension is named d73")]
fn arc_length(world: &mut BddWorld) {
    window::open(world, "d73");
    window::shows(world, &[("Value", "20.000 mm")]);
    window::cancel(world);
}

#[when("the user open Dimension Properties and replace its selected name with a")]
fn type_name(world: &mut BddWorld) {
    window::ready(world);
    // The window opens with its name selected, thus the first key replaces the text.
    ops::type_value(world, "a");
    window::shows(world, &[("Name", "a")]);
}

#[then("the Name field contains d73")]
fn old_name(world: &mut BddWorld) {
    window::shows(world, &[("Name", "d73")]);
}

#[given(
    "the user changes the 20 mm arc-length parameter name from d73 to a using Dimension Properties Apply in this session"
)]
#[given("the user renames its arc-length parameter to a using Dimension Properties Apply")]
fn rename_arc(world: &mut BddWorld) {
    window::open(world, "d73");
    rename(world, "a");
    window::apply(world);
    window::cancel(world);
}

#[given("Dimension Properties and General Dimension are closed")]
fn no_window(world: &mut BddWorld) {
    round_tool::leave(world);
    expect::text_absent(world, &["Dimension Settings", "Edit Dimension"]);
}

#[when("the user close with Cancel and reopen the annotation in General Dimension")]
fn cancel_and_edit(world: &mut BddWorld) {
    window::cancel(world);
    edit_size(world);
}

#[when("the user invoke General Dimension and click its 20 mm arc-length annotation")]
fn edit_size(world: &mut BddWorld) {
    round_tool::reopen(world, "20");
}

#[then(regex = r"^the (?:value )?editor title is Edit Dimension : ([a-zA-Z0-9_]+)$")]
fn title_is(world: &mut BddWorld, name: String) {
    see_title(world, &name);
}

#[then(regex = r"^the selected value (?:remains|is) 20 mm$")]
fn size_is_kept(world: &mut BddWorld) {
    expect::field_value(world, "Value", LENGTH);
}

#[when("the user press Ctrl+Z and reopen the annotation in General Dimension")]
fn undo_and_edit(world: &mut BddWorld) {
    ops::undo(world);
    edit_size(world);
}

#[when("the user press Ctrl+Y and reopen the annotation in General Dimension")]
fn redo_and_edit(world: &mut BddWorld) {
    ops::redo(world);
    edit_size(world);
}

#[when("the user close the editor and leave General Dimension")]
#[when("the user press Escape to close the editor and Escape to leave Dimension")]
fn leave_tool(world: &mut BddWorld) {
    annotation::note_shape(world);
    annotation::escape(world, 2);
}

#[given("the document is saved and closed")]
fn save_and_close(world: &mut BddWorld) {
    super::export_steps::save(world);
    super::export_steps::close(world);
}

#[when("the user reopen the document from disk and edit the sketch")]
fn open_from_disk(world: &mut BddWorld) {
    super::export_steps::open_saved(world);
}

#[then("the sketch returns to Ready without an accepted value edit")]
fn nothing_changed(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    annotation::shown(world, &["20"]);
    annotation::shape_unmoved(world);
}

#[given("Dimension Properties is open for angular d79 and parameter d63 is already used")]
fn angle_window(world: &mut BddWorld) {
    window::open(world, "d63");
    window::cancel(world);
    window::open(world, "d79");
}

#[when("its selected Name is replaced with d63 using individual key presses")]
fn type_used_name(world: &mut BddWorld) {
    ops::type_value(world, "d63");
    window::shows(world, &[("Name", "d63")]);
}

#[then("Set Dimension and Tolerance Settings reports a command failure")]
fn refusal_shown(world: &mut BddWorld) {
    expect::text_shown(world, &[REFUSAL, "Problems were found"]);
}

#[when("the failure tree is expanded")]
fn expand_details(world: &mut BddWorld) {
    ops::click_ui(world, "Details");
}

#[then(regex = r#"^the detail reads "(.+)"$"#)]
fn detail_reads(world: &mut BddWorld, text: String) {
    expect::text_shown(world, &[&text]);
}

fn dismiss(world: &mut BddWorld) {
    // Escape goes to the window of the refusal only; both windows have a Cancel button.
    ops::tap_key(world, "Escape");
    expect::text_absent(world, &[REFUSAL]);
}

#[when("Cancel dismisses the error")]
fn cancel_refusal(world: &mut BddWorld) {
    dismiss(world);
}

#[then("Dimension Properties remains open with d63 selected in Name")]
fn back_in_name(world: &mut BddWorld) {
    window::shows(world, &[("Name", "d63")]);
    // A selected text goes away with the first key.
    ops::type_value(world, "b");
    window::shows(world, &[("Name", "b")]);
}

#[given("a failed attempt to rename d79 to the existing d63 has returned to Dimension Properties")]
fn used_name_refused(world: &mut BddWorld) {
    window::open(world, "d79");
    window::put(world, "Name", "d63");
    ops::click_ui(world, "Apply");
    refusal_shown(world);
    dismiss(world);
}

#[when("the selected Name is replaced with slash and Apply is clicked")]
fn type_invalid_name(world: &mut BddWorld) {
    ops::type_value(world, "/");
    window::shows(world, &[("Name", "/")]);
    ops::click_ui(world, "Apply");
}

#[when("the error is dismissed and Dimension Properties is canceled")]
fn dismiss_and_cancel(world: &mut BddWorld) {
    dismiss(world);
    window::cancel(world);
}

#[when("the angular annotation properties are reopened")]
fn reopen_angle(world: &mut BddWorld) {
    window::open(world, "d79");
}

#[then("Name is d79 and the annotation retains 149.35 plus/minus 2.00")]
fn angle_is_kept(world: &mut BddWorld) {
    window::shows(world, &[("Name", "d79")]);
    expect::label_shown(world, super::standard_steps::ANGLE);
}
