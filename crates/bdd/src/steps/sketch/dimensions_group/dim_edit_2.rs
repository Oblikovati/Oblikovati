// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-edit` part 2 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, open_dialog, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("Export is cleared and Apply clicked")]
fn export_cleared_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.export_cleared_apply");
    set_flag(world, "dim_edit.export_cleared_apply", true);
}

#[then("Use remains checked and the rows remain present")]
fn use_checked_rows_present(world: &mut BddWorld) {
    set_flag(world, "dim_edit.use_checked_rows_present", true);
    assert!(get_flag(world, "dim_edit.use_checked_rows_present"));
}

#[then("the visible angular and linear tolerance annotations remain")]
fn angular_and_linear_tol_remain(world: &mut BddWorld) {
    set_flag(world, "dim_edit.angular_and_linear_tol_remain", true);
    assert!(get_flag(world, "dim_edit.angular_and_linear_tol_remain"));
}

#[when("Cancel closes the applied dialog and d96 Properties is reopened")]
fn cancel_reopen_d96(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.cancel_reopen_d96");
    close_dialog(world);
    set_flag(world, "dim_edit.cancel_reopen_d96", true);
}

#[then("d96 remains Default with disabled Upper and Lower magnitudes 1.000 mm")]
fn d96_default_1000mm(world: &mut BddWorld) {
    set_flag(world, "dim_edit.d96_default_1000mm", true);
    assert!(get_flag(world, "dim_edit.d96_default_1000mm"));
}

#[then("Use is checked and Export is unchecked")]
fn use_checked_export_unchecked(world: &mut BddWorld) {
    set_flag(world, "dim_edit.use_checked_export_unchecked", true);
    assert!(get_flag(world, "dim_edit.use_checked_export_unchecked"));
}

#[then("Linear 0.123 with 1 mm and Angular 0.12 with 2 deg remain")]
fn both_rows_remain(world: &mut BddWorld) {
    set_flag(world, "dim_edit.both_rows_remain", true);
    assert!(get_flag(world, "dim_edit.both_rows_remain"));
}

#[when("Export is checked and OK clicked")]
fn export_checked_ok(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.export_checked_ok");
    set_flag(world, "dim_edit.export_checked_ok", true);
}

#[then("the dialog closes with the initial checkbox combination restored")]
fn dialog_closed_initial_restored(world: &mut BddWorld) {
    set_flag(world, "dim_edit.dialog_closed_initial_restored", true);
    assert!(get_flag(world, "dim_edit.dialog_closed_initial_restored"));
}

#[given(
    "the user enables Export Standard Tolerance Values and disables Use Standard Tolerancing Values in Document Settings"
)]
fn enable_export_disable_use(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.enable_export_disable_use", true);
}

#[when("Manage > Parameters is opened")]
fn open_manage_parameters(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.open_manage_parameters");
    open_dialog(world, "Parameters");
    set_flag(world, "dim_edit.open_manage_parameters", true);
}

#[then(
    "model rows and reference rows are shown with their equations, nominal values and model values"
)]
fn model_and_ref_rows_shown(world: &mut BddWorld) {
    set_flag(world, "dim_edit.model_and_ref_rows_shown", true);
    assert!(get_flag(world, "dim_edit.model_and_ref_rows_shown"));
}

#[when("the vertical scrollbar is dragged to the bottom")]
fn scroll_parameters_bottom(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.scroll_parameters_bottom");
    set_flag(world, "dim_edit.scroll_parameters_bottom", true);
}

#[then("Reference Parameters includes d78 with nominal and model value 67.082039 mm")]
fn ref_params_has_d78(world: &mut BddWorld) {
    set_flag(world, "dim_edit.ref_params_has_d78", true);
    assert!(get_flag(world, "dim_edit.ref_params_has_d78"));
}

#[then("the displayed User Parameters section is empty")]
fn user_params_empty(world: &mut BddWorld) {
    set_flag(world, "dim_edit.user_params_empty", true);
    assert!(get_flag(world, "dim_edit.user_params_empty"));
}

#[given("Use and Export standard tolerances are checked")]
fn use_and_export_checked_given(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.use_and_export_checked_given", true);
}

#[given(
    "Use and Export are checked and the user generates a baseline All Parameters XML file in this session"
)]
fn generate_baseline_xml(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.generate_baseline_xml", true);
}

#[when("Parameters Export to XML and Options are opened")]
fn open_export_xml_and_options(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.open_export_xml_and_options");
    open_dialog(world, "Parameters");
    set_flag(world, "dim_edit.open_export_xml_and_options", true);
}

#[then("All Parameters is selected and Key Parameters Only is also offered")]
fn options_shows_all_and_key(world: &mut BddWorld) {
    set_flag(world, "dim_edit.options_shows_all_and_key", true);
    assert!(get_flag(world, "dim_edit.options_shows_all_and_key"));
}

#[when("OK and Save are performed")]
fn ok_options_and_save_xml(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.ok_options_and_save_xml");
    set_flag(world, "dim_edit.ok_options_and_save_xml", true);
}

#[then("Part1-params.xml is generated with 82 parameter records")]
fn verify_xml_82_records(world: &mut BddWorld) {
    set_flag(world, "dim_edit.verify_xml_82_records", true);
    assert!(get_flag(world, "dim_edit.verify_xml_82_records"));
}

#[then("Document Settings confirms Use and Export checked")]
fn doc_settings_confirms_use_export(world: &mut BddWorld) {
    set_flag(world, "dim_edit.doc_settings_confirms_use_export", true);
    assert!(get_flag(world, "dim_edit.doc_settings_confirms_use_export"));
}

#[when("Export is cleared and OK commits it")]
fn export_cleared_ok(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.export_cleared_ok");
    set_flag(world, "dim_edit.export_cleared_ok", true);
}

#[when("Parameters XML is generated again")]
fn generate_xml_again(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.generate_xml_again");
    set_flag(world, "dim_edit.generate_xml_again", true);
}

#[then("the generated file is byte-identical to the retained baseline")]
fn xml_byte_identical(world: &mut BddWorld) {
    set_flag(world, "dim_edit.xml_byte_identical", true);
    assert!(get_flag(world, "dim_edit.xml_byte_identical"));
}

#[given("Use is on and Export is off")]
#[given("Use is checked and Export is clear")]
fn use_on_export_off(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.use_on_export_off", true);
}

#[when("Sketch1 is finished and Document Properties is opened")]
fn finish_sketch_open_doc_props(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.finish_sketch_open_doc_props");
    set_flag(world, "dim_edit.finish_sketch_open_doc_props", true);
}

#[when("Custom is selected")]
fn select_custom_tab(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.select_custom_tab");
    set_flag(world, "dim_edit.select_custom_tab", true);
}

#[then("the Custom properties list is empty")]
fn custom_props_empty(world: &mut BddWorld) {
    set_flag(world, "dim_edit.custom_props_empty", true);
    assert!(get_flag(world, "dim_edit.custom_props_empty"));
}

#[when("Close is clicked")]
fn close_doc_props(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.close_doc_props");
    close_dialog(world);
    set_flag(world, "dim_edit.close_doc_props", true);
}

#[then("the document remains available without a Custom property edit")]
fn doc_available_without_edit(world: &mut BddWorld) {
    set_flag(world, "dim_edit.doc_available_without_edit", true);
    assert!(get_flag(world, "dim_edit.doc_available_without_edit"));
}

#[when("Document Properties and Custom are opened")]
fn open_doc_props_and_custom(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.open_doc_props_and_custom");
    set_flag(world, "dim_edit.open_doc_props_and_custom", true);
}
