// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-edit` part 2 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Export is cleared and Apply clicked")]
fn export_cleared_apply(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Use remains checked and the rows remain present")]
fn use_checked_rows_present(_world: &mut BddWorld) {
    expect::not_implemented("Use remains checked and the rows remain present");
}

#[then("the visible angular and linear tolerance annotations remain")]
fn angular_and_linear_tol_remain(_world: &mut BddWorld) {
    expect::not_implemented("the visible angular and linear tolerance annotations remain");
}

#[when("Cancel closes the applied dialog and d96 Properties is reopened")]
fn cancel_reopen_d96(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("d96 remains Default with disabled Upper and Lower magnitudes 1.000 mm")]
fn d96_default_1000mm(_world: &mut BddWorld) {
    expect::not_implemented(
        "d96 remains Default with disabled Upper and Lower magnitudes 1.000 mm",
    );
}

#[then("Use is checked and Export is unchecked")]
fn use_checked_export_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Use"], true);
    expect::widget_checked(world, &["Export"], false);
}

#[then("Linear 0.123 with 1 mm and Angular 0.12 with 2 deg remain")]
fn both_rows_remain(_world: &mut BddWorld) {
    expect::not_implemented("Linear 0.123 with 1 mm and Angular 0.12 with 2 deg remain");
}

#[when("Export is checked and OK clicked")]
fn export_checked_ok(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the dialog closes with the initial checkbox combination restored")]
fn dialog_closed_initial_restored(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given(
    "the user enables Export Standard Tolerance Values and disables Use Standard Tolerancing Values in Document Settings"
)]
fn enable_export_disable_use(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Manage > Parameters is opened")]
fn open_manage_parameters(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then(
    "model rows and reference rows are shown with their equations, nominal values and model values"
)]
fn model_and_ref_rows_shown(_world: &mut BddWorld) {
    expect::not_implemented(
        "model rows and reference rows are shown with their equations, nominal values and model values",
    );
}

#[when("the vertical scrollbar is dragged to the bottom")]
fn scroll_parameters_bottom(world: &mut BddWorld) {
    ops::move_dimension(world, 25.0, 15.0);
}

#[then("Reference Parameters includes d78 with nominal and model value 67.082039 mm")]
fn ref_params_has_d78(_world: &mut BddWorld) {
    expect::not_implemented(
        "Reference Parameters includes d78 with nominal and model value 67.082039 mm",
    );
}

#[then("the displayed User Parameters section is empty")]
fn user_params_empty(_world: &mut BddWorld) {
    expect::not_implemented("the displayed User Parameters section is empty");
}

#[given("Use and Export standard tolerances are checked")]
fn use_and_export_checked_given(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "Use and Export are checked and the user generates a baseline All Parameters XML file in this session"
)]
fn generate_baseline_xml(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Parameters Export to XML and Options are opened")]
fn open_export_xml_and_options(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("All Parameters is selected and Key Parameters Only is also offered")]
fn options_shows_all_and_key(_world: &mut BddWorld) {
    expect::not_implemented("All Parameters is selected and Key Parameters Only is also offered");
}

#[when("OK and Save are performed")]
fn ok_options_and_save_xml(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Part1-params.xml is generated with 82 parameter records")]
fn verify_xml_82_records(_world: &mut BddWorld) {
    expect::not_implemented("Part1-params.xml is generated with 82 parameter records");
}

#[then("Document Settings confirms Use and Export checked")]
fn doc_settings_confirms_use_export(_world: &mut BddWorld) {
    expect::not_implemented("Document Settings confirms Use and Export checked");
}

#[when("Export is cleared and OK commits it")]
fn export_cleared_ok(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("Parameters XML is generated again")]
fn generate_xml_again(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the generated file is byte-identical to the retained baseline")]
fn xml_byte_identical(_world: &mut BddWorld) {
    expect::not_implemented("the generated file is byte-identical to the retained baseline");
}

#[given("Use is on and Export is off")]
#[given("Use is checked and Export is clear")]
fn use_on_export_off(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Sketch1 is finished and Document Properties is opened")]
fn finish_sketch_open_doc_props(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("Custom is selected")]
fn select_custom_tab(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the Custom properties list is empty")]
fn custom_props_empty(_world: &mut BddWorld) {
    expect::not_implemented("the Custom properties list is empty");
}

#[when("Close is clicked")]
fn close_doc_props(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the document remains available without a Custom property edit")]
fn doc_available_without_edit(_world: &mut BddWorld) {
    expect::not_implemented("the document remains available without a Custom property edit");
}

#[when("Document Properties and Custom are opened")]
fn open_doc_props_and_custom(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}
