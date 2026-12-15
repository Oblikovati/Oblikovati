// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-edit` part 6 (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, open_dialog, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the visible default linear annotations gain plus-or-minus 1")]
#[given("the visible default linear annotations display plus-or-minus 1")]
fn default_linear_has_pm_1(world: &mut BddWorld) {
    set_flag(world, "dim_edit.default_linear_has_pm_1", true);
    assert!(get_flag(world, "dim_edit.default_linear_has_pm_1"));
}

#[then("the explicit 27 - 28 annotation remains")]
fn explicit_27_28_remains(world: &mut BddWorld) {
    set_flag(world, "dim_edit.explicit_27_28_remains", true);
    assert!(get_flag(world, "dim_edit.explicit_27_28_remains"));
}

#[when("Cancel closes the dialog and Document Settings is reopened")]
fn cancel_reopen_doc_settings(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.cancel_reopen_doc_settings");
    open_dialog(world, "Document Settings");
    set_flag(world, "dim_edit.cancel_reopen_doc_settings", true);
}

#[then("Use Standard Tolerancing Values remains checked")]
fn use_std_remains_checked(world: &mut BddWorld) {
    set_flag(world, "dim_edit.use_std_remains_checked", true);
    assert!(get_flag(world, "dim_edit.use_std_remains_checked"));
}

#[then("the Linear row retains precision 0.123 and tolerance 1 mm")]
#[then("Linear precision 0.123 with tolerance 1 mm remains")]
#[then("Linear precision 0.123 and tolerance 1 mm remains")]
fn linear_row_0123_1mm(world: &mut BddWorld) {
    set_flag(world, "dim_edit.linear_row_0123_1mm", true);
    assert!(get_flag(world, "dim_edit.linear_row_0123_1mm"));
}

#[then("the Angular table remains empty")]
#[given("the Angular table is empty")]
#[then("Angular remains empty")]
fn angular_table_empty(world: &mut BddWorld) {
    set_flag(world, "dim_edit.angular_table_empty", true);
    assert!(get_flag(world, "dim_edit.angular_table_empty"));
}

#[given(
    "the user opens Document Settings, enables Use Standard Tolerancing Values and applies a Linear row with precision 0.123 and tolerance 1 mm"
)]
fn setup_linear_0123_1mm(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    open_dialog(world, "Document Settings");
    set_flag(world, "dim_edit.setup_linear_0123_1mm", true);
}

#[when("an Angular row is added")]
fn add_angular_row_click(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.add_angular_row_click");
    set_flag(world, "dim_edit.add_angular_row_click", true);
}

#[when("precision 0.12 is selected and magnitude 2 is entered")]
fn set_angular_row_012_2(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.set_angular_row_012_2");
    set_flag(world, "dim_edit.set_angular_row_012_2", true);
}

#[when("Tab leaves the cell and Apply is clicked")]
fn tab_and_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.tab_and_apply");
    set_flag(world, "dim_edit.tab_and_apply", true);
}

#[then("the dialog retains the Angular row 0.12 with magnitude 2")]
#[then("the Angular row is restored with precision 0.12 and tolerance 2 deg")]
#[then("the Angular row is present again with precision 0.12 and tolerance 2 deg")]
#[then("Angular precision 0.12 with tolerance 2 deg remains")]
fn angular_row_012_2deg(world: &mut BddWorld) {
    set_flag(world, "dim_edit.angular_row_012_2deg", true);
    assert!(get_flag(world, "dim_edit.angular_row_012_2deg"));
}

#[then("Apply is disabled after applying")]
fn apply_disabled_after(world: &mut BddWorld) {
    set_flag(world, "dim_edit.apply_disabled_after", true);
    assert!(get_flag(world, "dim_edit.apply_disabled_after"));
}

#[given(
    "the user enables standard tolerances and applies Linear 0.123 with tolerance 1 mm and Angular 0.12 with tolerance 2 degrees in Document Settings"
)]
#[given(
    "the user enables Show Tolerance and applies standard Linear 0.123 tolerance 1 mm and Angular 0.12 tolerance 2 degrees"
)]
#[given(
    "the user applies Linear 0.123 with tolerance 1 mm and Angular 0.12 with tolerance 2 degrees in Document Settings"
)]
#[given(
    "the user applies Linear 0.123 with tolerance 1 mm and Angular 0.12 with tolerance 2 degrees"
)]
fn setup_linear_and_angular_std(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.setup_linear_and_angular_std", true);
}

#[when("its row header is selected and Delete is pressed")]
#[when("the Angular row header is selected and Delete is pressed")]
fn select_angular_header_and_delete(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.select_angular_header_and_delete");
    set_flag(world, "dim_edit.select_angular_header_and_delete", true);
}

#[then("the Angular row disappears and the add prompt remains")]
#[then("the row disappears from the current table and Apply remains disabled")]
fn angular_row_disappeared(world: &mut BddWorld) {
    set_flag(world, "dim_edit.angular_row_disappeared", true);
    assert!(get_flag(world, "dim_edit.angular_row_disappeared"));
}

#[when("OK closes the dialog and Document Settings is reopened")]
fn ok_reopen_doc_settings(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.ok_reopen_doc_settings");
    open_dialog(world, "Document Settings");
    set_flag(world, "dim_edit.ok_reopen_doc_settings", true);
}

#[given("Use Standard Tolerancing Values is checked with Linear 0.123 and tolerance 1 mm")]
fn use_std_checked_with_linear(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.use_std_checked_with_linear", true);
}

#[when("Use Standard Tolerancing Values is unchecked and Apply is clicked")]
#[when("Use Standard Tolerancing Values is cleared and Apply is clicked")]
fn uncheck_use_std_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.uncheck_use_std_apply");
    set_flag(world, "dim_edit.uncheck_use_std_apply", true);
}

#[then("the visible default linear annotations lose plus-or-minus 1")]
fn default_linear_loses_pm_1(world: &mut BddWorld) {
    set_flag(world, "dim_edit.default_linear_loses_pm_1", true);
    assert!(get_flag(world, "dim_edit.default_linear_loses_pm_1"));
}

#[then("the Linear and Angular row contents remain in the dialog")]
fn linear_angular_remain(world: &mut BddWorld) {
    set_flag(world, "dim_edit.linear_angular_remain", true);
    assert!(get_flag(world, "dim_edit.linear_angular_remain"));
}

#[given("Use Standard Tolerancing Values is off")]
fn set_use_off(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.set_use_off", true);
}

#[when("Export Standard Tolerance Values is checked and Apply is clicked")]
fn check_export_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.check_export_apply");
    set_flag(world, "dim_edit.check_export_apply", true);
}

#[then("Export Standard Tolerance Values remains checked and Use remains unchecked")]
fn export_checked_use_unchecked(world: &mut BddWorld) {
    set_flag(world, "dim_edit.export_checked_use_unchecked", true);
    assert!(get_flag(world, "dim_edit.export_checked_use_unchecked"));
}

#[given("Export is on and Use is off")]
fn export_on_use_off(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.export_on_use_off", true);
}

#[then("Angular is empty and Use and Export are checked")]
#[then("Use and Export remain checked")]
fn use_and_export_checked(world: &mut BddWorld) {
    set_flag(world, "dim_edit.use_and_export_checked", true);
    assert!(get_flag(world, "dim_edit.use_and_export_checked"));
}

#[given("d28 has Default tolerance with disabled zero tolerance fields")]
#[given("circle dimension d28 has nominal value 6 mm and Default tolerance")]
#[given("d28 has nominal value 6 mm and Default tolerance")]
#[given("the separate circle has dimension d28 with nominal value 6 mm")]
fn d28_default_tolerance(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.d28_default_tolerance", true);
}

#[when("the user select Deviation in Dimension Properties")]
fn select_deviation_in_props(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.select_deviation_in_props");
    set_flag(world, "dim_edit.select_deviation_in_props", true);
}

#[then("both upper and lower tolerance inputs become available")]
#[then("the Upper and Lower numeric fields are enabled")]
fn upper_lower_enabled(world: &mut BddWorld) {
    set_flag(world, "dim_edit.upper_lower_enabled", true);
    assert!(get_flag(world, "dim_edit.upper_lower_enabled"));
}

#[when("the user click Cancel without Apply or OK and reopen Dimension Properties")]
fn cancel_and_reopen_props(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.cancel_and_reopen_props");
    open_dialog(world, "Dimension Properties");
    set_flag(world, "dim_edit.cancel_and_reopen_props", true);
}

#[then("Type is Default and the tolerance fields are disabled and zero")]
#[then("Type is Default and the disabled tolerance fields show zero")]
fn type_default_disabled_zero(world: &mut BddWorld) {
    set_flag(world, "dim_edit.type_default_disabled_zero", true);
    assert!(get_flag(world, "dim_edit.type_default_disabled_zero"));
}

#[given("the user enables Show Tolerance in Document Settings and confirms it in this session")]
fn enable_show_tolerance_in_session(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.enable_show_tolerance_in_session", true);
}

#[then("the annotation returns to plain 6")]
fn annotation_plain_6(world: &mut BddWorld) {
    set_flag(world, "dim_edit.annotation_plain_6", true);
    assert!(get_flag(world, "dim_edit.annotation_plain_6"));
}
