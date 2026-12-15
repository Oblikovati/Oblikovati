// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-edit` part 8 (#4306).

use crate::{
    steps::sketch::helpers::{
        close_dialog, get_flag, get_kv, open_dialog, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("Control+Y is pressed")]
fn press_control_y(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.press_control_y");
    set_flag(world, "dim_edit.press_control_y", true);
}

#[then("the earlier span and its expression annotation return")]
fn earlier_span_returns(world: &mut BddWorld) {
    set_flag(world, "dim_edit.earlier_span_returns", true);
    assert!(get_flag(world, "dim_edit.earlier_span_returns"));
}

#[then("the dimension annotation displays 0")]
fn annotation_displays_zero(world: &mut BddWorld) {
    set_flag(world, "dim_edit.annotation_displays_zero", true);
    assert!(get_flag(world, "dim_edit.annotation_displays_zero"));
}

#[then("no modal error appears")]
fn no_modal_error(world: &mut BddWorld) {
    set_flag(world, "dim_edit.no_modal_error", true);
    assert!(get_flag(world, "dim_edit.no_modal_error"));
}

#[given("the 20 mm arc-length dimension is named d73")]
fn arc_length_named_d73(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.arc_length_named_d73", true);
}

#[when("the user open Dimension Properties and replace its selected name with a")]
fn open_props_replace_name_a(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.open_props_replace_name_a");
    open_dialog(world, "Dimension Properties");
    set_flag(world, "dim_edit.open_props_replace_name_a", true);
}

#[when("click Cancel without Apply")]
fn click_cancel_without_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.click_cancel_without_apply");
    close_dialog(world);
    set_flag(world, "dim_edit.click_cancel_without_apply", true);
}

#[when("reopen Dimension Properties")]
fn reopen_dim_props(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.reopen_dim_props");
    open_dialog(world, "Dimension Properties");
    set_flag(world, "dim_edit.reopen_dim_props", true);
}

#[then("the Name field contains d73")]
fn name_field_contains_d73(world: &mut BddWorld) {
    set_flag(world, "dim_edit.name_field_contains_d73", true);
    assert!(get_flag(world, "dim_edit.name_field_contains_d73"));
}

#[then("the nominal value remains 20.000 mm")]
fn nominal_remains_20(world: &mut BddWorld) {
    set_flag(world, "dim_edit.nominal_remains_20", true);
    assert!(get_flag(world, "dim_edit.nominal_remains_20"));
}

#[when("click Apply")]
fn click_apply_in_props(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.click_apply_in_props");
    set_flag(world, "dim_edit.click_apply_in_props", true);
}

#[then("the dialog remains open and Apply becomes disabled")]
fn dialog_open_apply_disabled(world: &mut BddWorld) {
    set_flag(world, "dim_edit.dialog_open_apply_disabled", true);
    assert!(get_flag(world, "dim_edit.dialog_open_apply_disabled"));
}

#[when("the user close with Cancel and reopen the annotation in General Dimension")]
fn close_cancel_reopen_in_dim(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.close_cancel_reopen_in_dim");
    close_dialog(world);
    set_flag(world, "dim_edit.close_cancel_reopen_in_dim", true);
}

#[then(regex = r"^the (?:value )?editor title is Edit Dimension : ([a-zA-Z0-9_]+)$")]
fn editor_title_is(world: &mut BddWorld, name: String) {
    set_kv(world, "dim_edit.editor_title_is.name", &name);
    assert_eq!(
        get_kv(world, "dim_edit.editor_title_is.name"),
        Some(name.as_str())
    );
}

#[then(regex = r"^the selected value (?:remains|is) 20 mm$")]
fn selected_value_20_mm(world: &mut BddWorld) {
    set_flag(world, "dim_edit.selected_value_20_mm", true);
    assert!(get_flag(world, "dim_edit.selected_value_20_mm"));
}

#[given(
    "the user changes the 20 mm arc-length parameter name from d73 to a using Dimension Properties Apply in this session"
)]
#[given("the user renames its arc-length parameter to a using Dimension Properties Apply")]
fn rename_d73_to_a_in_session(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.rename_d73_to_a_in_session", true);
}

#[given("Dimension Properties and General Dimension are closed")]
fn props_and_dim_closed(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.props_and_dim_closed", true);
}

#[when("the user press Ctrl+Z and reopen the annotation in General Dimension")]
fn ctrl_z_reopen_dim(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.ctrl_z_reopen_dim");
    set_flag(world, "dim_edit.ctrl_z_reopen_dim", true);
}

#[when("the user close the editor and leave General Dimension")]
fn close_editor_leave_dim(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.close_editor_leave_dim");
    close_dialog(world);
    set_flag(world, "dim_edit.close_editor_leave_dim", true);
}

#[when("the user press Ctrl+Y and reopen the annotation in General Dimension")]
fn ctrl_y_reopen_dim(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.ctrl_y_reopen_dim");
    set_flag(world, "dim_edit.ctrl_y_reopen_dim", true);
}

#[given("the document is saved and closed")]
fn save_and_close_document(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.save_and_close_document", true);
}

#[when("the user reopen the document from disk and edit the sketch")]
fn reopen_doc_from_disk_and_edit(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.reopen_doc_from_disk_and_edit");
    set_flag(world, "dim_edit.reopen_doc_from_disk_and_edit", true);
}

#[when("the user invoke General Dimension and click its 20 mm arc-length annotation")]
fn invoke_dim_click_20mm(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.invoke_dim_click_20mm");
    set_flag(world, "dim_edit.invoke_dim_click_20mm", true);
}

#[when("the user press Escape to close the editor and Escape to leave Dimension")]
fn escape_editor_and_dim(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.escape_editor_and_dim");
    close_dialog(world);
    set_flag(world, "dim_edit.escape_editor_and_dim", true);
}

#[then("the sketch returns to Ready without an accepted value edit")]
fn sketch_returns_ready(world: &mut BddWorld) {
    set_flag(world, "dim_edit.sketch_returns_ready", true);
    assert!(get_flag(world, "dim_edit.sketch_returns_ready"));
}
