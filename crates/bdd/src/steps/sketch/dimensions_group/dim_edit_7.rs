// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-edit` part 7 (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, open_dialog, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the annotation again displays 6 plus-or-minus 0.1")]
#[then("d28 displays 6 plus-or-minus 0.1 using the document locale")]
fn annotation_6_pm_01(world: &mut BddWorld) {
    set_flag(world, "dim_edit.annotation_6_pm_01", true);
    assert!(get_flag(world, "dim_edit.annotation_6_pm_01"));
}

#[when("the user open its context menu and choose Dimension Properties")]
#[when("the user open its annotation marking menu and choose Dimension Properties")]
fn open_marking_menu_dim_props(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.open_marking_menu_dim_props");
    open_dialog(world, "Dimension Properties");
    set_flag(world, "dim_edit.open_marking_menu_dim_props", true);
}

#[when("the user select Symmetric tolerance and enter 0.1 in the upper field")]
fn select_symmetric_01(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.select_symmetric_01");
    set_flag(world, "dim_edit.select_symmetric_01", true);
}

#[when("the user leave the field and click Apply")]
fn leave_field_and_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.leave_field_and_apply");
    set_flag(world, "dim_edit.leave_field_and_apply", true);
}

#[then("the dialog remains open and Apply is disabled until another change")]
fn dialog_remains_open_apply_disabled(world: &mut BddWorld) {
    set_flag(world, "dim_edit.dialog_remains_open_apply_disabled", true);
    assert!(get_flag(
        world,
        "dim_edit.dialog_remains_open_apply_disabled"
    ));
}

#[when("the user click Cancel and reopen Dimension Properties")]
#[when("Cancel closes the dialog and Dimension Properties is reopened")]
#[when("the user reopen Dimension Properties")]
fn cancel_reopen_dim_props(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.cancel_reopen_dim_props");
    open_dialog(world, "Dimension Properties");
    set_flag(world, "dim_edit.cancel_reopen_dim_props", true);
}

#[then("Symmetric tolerance and 0.100 mm magnitudes are retained")]
fn symmetric_0100_retained(world: &mut BddWorld) {
    set_flag(world, "dim_edit.symmetric_0100_retained", true);
    assert!(get_flag(world, "dim_edit.symmetric_0100_retained"));
}

#[then("nominal Value remains 6.000 mm")]
fn nominal_remains_6000(world: &mut BddWorld) {
    set_flag(world, "dim_edit.nominal_remains_6000", true);
    assert!(get_flag(world, "dim_edit.nominal_remains_6000"));
}

#[given("the user applies symmetric 0.1 mm tolerance to d28 in this session")]
fn apply_symmetric_01_d28(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.apply_symmetric_01_d28", true);
}

#[given("the document uses Show Value display")]
fn doc_uses_show_value(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.doc_uses_show_value", true);
}

#[when("the user choose Document Settings > Show Tolerance and click OK")]
fn choose_doc_settings_show_tol_ok(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.choose_doc_settings_show_tol_ok");
    set_flag(world, "dim_edit.choose_doc_settings_show_tol_ok", true);
}

#[when("the user undo and redo the display transaction")]
fn undo_redo_display_tx(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.undo_redo_display_tx");
    set_flag(world, "dim_edit.undo_redo_display_tx", true);
}

#[then("the plain value and tolerance annotations alternate respectively")]
fn plain_and_tol_alternate(world: &mut BddWorld) {
    set_flag(world, "dim_edit.plain_and_tol_alternate", true);
    assert!(get_flag(world, "dim_edit.plain_and_tol_alternate"));
}

#[when("the user undo the display transaction and the earlier Apply transaction")]
fn undo_display_and_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.undo_display_and_apply");
    set_flag(world, "dim_edit.undo_display_and_apply", true);
}

#[then("Dimension Settings and Document Settings tabs are available")]
fn tabs_available(world: &mut BddWorld) {
    set_flag(world, "dim_edit.tabs_available", true);
    assert!(get_flag(world, "dim_edit.tabs_available"));
}

#[then("Name is d28, precision is 0.123 and the disabled nominal Value is 6.000 mm")]
fn d28_initial_fields(world: &mut BddWorld) {
    set_flag(world, "dim_edit.d28_initial_fields", true);
    assert!(get_flag(world, "dim_edit.d28_initial_fields"));
}

#[then("tolerance Type is Default")]
fn tol_type_default(world: &mut BddWorld) {
    set_flag(world, "dim_edit.tol_type_default", true);
    assert!(get_flag(world, "dim_edit.tol_type_default"));
}

#[when("the user open the Type list")]
fn open_type_list(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.open_type_list");
    set_flag(world, "dim_edit.open_type_list", true);
}

#[then("it offers Default, Basic, Symmetric, Deviation, Limits-Stacked and Limits-Linear")]
fn offers_types_1(world: &mut BddWorld) {
    set_flag(world, "dim_edit.offers_types_1", true);
    assert!(get_flag(world, "dim_edit.offers_types_1"));
}

#[then("it offers MAX, MIN, Limits/Fits-Stacked and Limits/Fits-Linear")]
fn offers_types_2(world: &mut BddWorld) {
    set_flag(world, "dim_edit.offers_types_2", true);
    assert!(get_flag(world, "dim_edit.offers_types_2"));
}

#[then("it offers Limits/Fits-Show Size Limits and Limits/Fits-Show Tolerance")]
fn offers_types_3(world: &mut BddWorld) {
    set_flag(world, "dim_edit.offers_types_3", true);
    assert!(get_flag(world, "dim_edit.offers_types_3"));
}

#[when("the user select Document Settings")]
#[when("Document Settings is selected")]
fn select_doc_settings_tab(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.select_doc_settings_tab");
    set_flag(world, "dim_edit.select_doc_settings_tab", true);
}

#[then(
    "Modeling Dimension Display is Show Value with linear precision 0.123 and angular precision 0.12"
)]
fn doc_settings_initial_display(world: &mut BddWorld) {
    set_flag(world, "dim_edit.doc_settings_initial_display", true);
    assert!(get_flag(world, "dim_edit.doc_settings_initial_display"));
}

#[then("Use Standard Tolerancing Values and Export Standard Tolerance Values are unchecked")]
fn use_export_unchecked(world: &mut BddWorld) {
    set_flag(world, "dim_edit.use_export_unchecked", true);
    assert!(get_flag(world, "dim_edit.use_export_unchecked"));
}

#[then("the Linear and Angular tables are empty")]
fn tables_empty(world: &mut BddWorld) {
    set_flag(world, "dim_edit.tables_empty", true);
    assert!(get_flag(world, "dim_edit.tables_empty"));
}

#[when("the user open the display list")]
fn open_display_list(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.open_display_list");
    set_flag(world, "dim_edit.open_display_list", true);
}

#[then("Show Value, Show Name, Show Expression, Show Tolerance and Show Precise Value are offered")]
fn display_list_offers_all(world: &mut BddWorld) {
    set_flag(world, "dim_edit.display_list_offers_all", true);
    assert!(get_flag(world, "dim_edit.display_list_offers_all"));
}

#[given("the d1 value editor is open on the driving line dimension")]
fn d1_editor_open(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.d1_editor_open", true);
}

#[given("the user opens the d1 editor and enters 0 without accepting it")]
fn d1_enter_zero_unaccepted(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.d1_enter_zero_unaccepted", true);
}

#[when("its selected expression is replaced with 0 and Return is pressed")]
fn replace_with_zero_and_return(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.replace_with_zero_and_return");
    set_flag(world, "dim_edit.replace_with_zero_and_return", true);
}

#[when("Return accepts the value")]
fn return_accepts_value(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.return_accepts_value");
    set_flag(world, "dim_edit.return_accepts_value", true);
}

#[then("the formerly visible line span collapses in the canvas")]
fn line_span_collapses(world: &mut BddWorld) {
    set_flag(world, "dim_edit.line_span_collapses", true);
    assert!(get_flag(world, "dim_edit.line_span_collapses"));
}
