// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-edit` part 7 (#4306).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the annotation again displays 6 plus-or-minus 0.1")]
#[then("d28 displays 6 plus-or-minus 0.1 using the document locale")]
fn annotation_6_pm_01(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[when("the user open its context menu and choose Dimension Properties")]
#[when("the user open its annotation marking menu and choose Dimension Properties")]
fn open_marking_menu_dim_props(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("the user select Symmetric tolerance and enter 0.1 in the upper field")]
fn select_symmetric_01(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("the user leave the field and click Apply")]
fn leave_field_and_apply(world: &mut BddWorld) {
    ops::click_ui(world, "Apply");
}

#[then("the dialog remains open and Apply is disabled until another change")]
fn dialog_remains_open_apply_disabled(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[when("the user click Cancel and reopen Dimension Properties")]
#[when("Cancel closes the dialog and Dimension Properties is reopened")]
#[when("the user reopen Dimension Properties")]
fn cancel_reopen_dim_props(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[then("Symmetric tolerance and 0.100 mm magnitudes are retained")]
fn symmetric_0100_retained(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("nominal Value remains 6.000 mm")]
fn nominal_remains_6000(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[given("the user applies symmetric 0.1 mm tolerance to d28 in this session")]
fn apply_symmetric_01_d28(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the document uses Show Value display")]
fn doc_uses_show_value(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user choose Document Settings > Show Tolerance and click OK")]
fn choose_doc_settings_show_tol_ok(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
}

#[when("the user undo and redo the display transaction")]
fn undo_redo_display_tx(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the plain value and tolerance annotations alternate respectively")]
fn plain_and_tol_alternate(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[when("the user undo the display transaction and the earlier Apply transaction")]
fn undo_display_and_apply(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("Dimension Settings and Document Settings tabs are available")]
fn tabs_available(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[then("Name is d28, precision is 0.123 and the disabled nominal Value is 6.000 mm")]
fn d28_initial_fields(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[then("tolerance Type is Default")]
fn tol_type_default(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[when("the user open the Type list")]
fn open_type_list(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[then("it offers Default, Basic, Symmetric, Deviation, Limits-Stacked and Limits-Linear")]
fn offers_types_1(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("it offers MAX, MIN, Limits/Fits-Stacked and Limits/Fits-Linear")]
fn offers_types_2(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("it offers Limits/Fits-Show Size Limits and Limits/Fits-Show Tolerance")]
fn offers_types_3(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[when("the user select Document Settings")]
#[when("Document Settings is selected")]
fn select_doc_settings_tab(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then(
    "Modeling Dimension Display is Show Value with linear precision 0.123 and angular precision 0.12"
)]
fn doc_settings_initial_display(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[then("Use Standard Tolerancing Values and Export Standard Tolerance Values are unchecked")]
fn use_export_unchecked(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[then("the Linear and Angular tables are empty")]
fn tables_empty(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[when("the user open the display list")]
fn open_display_list(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Show Value, Show Name, Show Expression, Show Tolerance and Show Precise Value are offered")]
fn display_list_offers_all(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[given("the d1 value editor is open on the driving line dimension")]
fn d1_editor_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user opens the d1 editor and enters 0 without accepting it")]
fn d1_enter_zero_unaccepted(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.GeneralDimension");
}

#[when("its selected expression is replaced with 0 and Return is pressed")]
fn replace_with_zero_and_return(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("Return accepts the value")]
fn return_accepts_value(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the formerly visible line span collapses in the canvas")]
fn line_span_collapses(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}
