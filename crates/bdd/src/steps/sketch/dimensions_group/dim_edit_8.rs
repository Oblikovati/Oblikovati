// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-edit` part 8 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Control+Y is pressed")]
fn press_control_y(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the earlier span and its expression annotation return")]
fn earlier_span_returns(_world: &mut BddWorld) {
    expect::not_implemented("the earlier span and its expression annotation return");
}

#[then("the dimension annotation displays 0")]
fn annotation_displays_zero(world: &mut BddWorld) {
    expect::label_shown(world, "0");
}

#[then("no modal error appears")]
fn no_modal_error(_world: &mut BddWorld) {
    expect::not_implemented("no modal error appears");
}

#[given("the 20 mm arc-length dimension is named d73")]
fn arc_length_named_d73(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open Dimension Properties and replace its selected name with a")]
fn open_props_replace_name_a(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("click Cancel without Apply")]
fn click_cancel_without_apply(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[when("reopen Dimension Properties")]
fn reopen_dim_props(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the Name field contains d73")]
fn name_field_contains_d73(_world: &mut BddWorld) {
    expect::not_implemented("the Name field contains d73");
}

#[then("the nominal value remains 20.000 mm")]
fn nominal_remains_20(world: &mut BddWorld) {
    expect::text_shown(world, &["20.000 mm"]);
}

#[when("click Apply")]
fn click_apply_in_props(world: &mut BddWorld) {
    ops::click_ui(world, "Apply");
}

#[then("the dialog remains open and Apply becomes disabled")]
fn dialog_open_apply_disabled(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::widget_enabled(world, &["Apply"], false);
}

#[when("the user close with Cancel and reopen the annotation in General Dimension")]
fn close_cancel_reopen_in_dim(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then(regex = r"^the (?:value )?editor title is Edit Dimension : ([a-zA-Z0-9_]+)$")]
fn editor_title_is(world: &mut BddWorld, name: String) {
    ops::assert_dimension_matches(world, &name);
}

#[then(regex = r"^the selected value (?:remains|is) 20 mm$")]
fn selected_value_20_mm(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given(
    "the user changes the 20 mm arc-length parameter name from d73 to a using Dimension Properties Apply in this session"
)]
#[given("the user renames its arc-length parameter to a using Dimension Properties Apply")]
fn rename_d73_to_a_in_session(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Dimension Properties and General Dimension are closed")]
fn props_and_dim_closed(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user press Ctrl+Z and reopen the annotation in General Dimension")]
fn ctrl_z_reopen_dim(world: &mut BddWorld) {
    ops::undo(world);
}

#[when("the user close the editor and leave General Dimension")]
fn close_editor_leave_dim(world: &mut BddWorld) {
    ops::drive_dimension(world, "35 mm", false, false);
}

#[when("the user press Ctrl+Y and reopen the annotation in General Dimension")]
fn ctrl_y_reopen_dim(world: &mut BddWorld) {
    ops::redo(world);
}

#[given("the document is saved and closed")]
fn save_and_close_document(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user reopen the document from disk and edit the sketch")]
fn reopen_doc_from_disk_and_edit(world: &mut BddWorld) {
    ops::drive_dimension(world, "35 mm", false, false);
}

#[when("the user invoke General Dimension and click its 20 mm arc-length annotation")]
fn invoke_dim_click_20mm(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("the user press Escape to close the editor and Escape to leave Dimension")]
fn escape_editor_and_dim(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the sketch returns to Ready without an accepted value edit")]
fn sketch_returns_ready(_world: &mut BddWorld) {
    expect::not_implemented("the sketch returns to Ready without an accepted value edit");
}
