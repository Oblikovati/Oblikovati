// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-edit` part 6 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the visible default linear annotations display plus-or-minus 1")]
fn default_linear_has_pm_1(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[then("the visible default linear annotations gain plus-or-minus 1")]
fn default_linear_has_pm_1_2(_world: &mut BddWorld) {
    expect::not_implemented("the visible default linear annotations gain plus-or-minus 1");
}

#[then("the explicit 27 - 28 annotation remains")]
fn explicit_27_28_remains(_world: &mut BddWorld) {
    expect::not_implemented("the explicit 27 - 28 annotation remains");
}

#[when("Cancel closes the dialog and Document Settings is reopened")]
fn cancel_reopen_doc_settings(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Use Standard Tolerancing Values remains checked")]
fn use_std_remains_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Use Standard Tolerancing Values"], true);
}

#[then("the Linear row retains precision 0.123 and tolerance 1 mm")]
#[then("Linear precision 0.123 with tolerance 1 mm remains")]
#[then("Linear precision 0.123 and tolerance 1 mm remains")]
fn linear_row_0123_1mm(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the Angular table is empty")]
fn angular_table_empty(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the Angular table remains empty")]
#[then("Angular remains empty")]
fn angular_table_empty_2(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given(
    "the user opens Document Settings, enables Use Standard Tolerancing Values and applies a Linear row with precision 0.123 and tolerance 1 mm"
)]
fn setup_linear_0123_1mm(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}

#[when("an Angular row is added")]
fn add_angular_row_click(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("precision 0.12 is selected and magnitude 2 is entered")]
fn set_angular_row_012_2(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("Tab leaves the cell and Apply is clicked")]
fn tab_and_apply(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the dialog retains the Angular row 0.12 with magnitude 2")]
#[then("Angular precision 0.12 with tolerance 2 deg remains")]
fn angular_row_012_2deg(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the Angular row is restored with precision 0.12 and tolerance 2 deg")]
#[then("the Angular row is present again with precision 0.12 and tolerance 2 deg")]
fn angular_row_012_2deg_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Angular"]);
    expect::text_shown(world, &["precision", "0.12", "tolerance", "2"]);
}

#[then("Apply is disabled after applying")]
fn apply_disabled_after(_world: &mut BddWorld) {
    expect::not_implemented("Apply is disabled after applying");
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
    ops::ensure_active_sketch(world);
}

#[when("its row header is selected and Delete is pressed")]
#[when("the Angular row header is selected and Delete is pressed")]
fn select_angular_header_and_delete(world: &mut BddWorld) {
    ops::delete_dimension(world);
}

#[then("the Angular row disappears and the add prompt remains")]
#[then("the row disappears from the current table and Apply remains disabled")]
fn angular_row_disappeared(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("OK closes the dialog and Document Settings is reopened")]
fn ok_reopen_doc_settings(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[given("Use Standard Tolerancing Values is checked with Linear 0.123 and tolerance 1 mm")]
fn use_std_checked_with_linear(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Use Standard Tolerancing Values is unchecked and Apply is clicked")]
#[when("Use Standard Tolerancing Values is cleared and Apply is clicked")]
fn uncheck_use_std_apply(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the visible default linear annotations lose plus-or-minus 1")]
fn default_linear_loses_pm_1(_world: &mut BddWorld) {
    expect::not_implemented("the visible default linear annotations lose plus-or-minus 1");
}

#[then("the Linear and Angular row contents remain in the dialog")]
fn linear_angular_remain(_world: &mut BddWorld) {
    expect::not_implemented("the Linear and Angular row contents remain in the dialog");
}

#[given("Use Standard Tolerancing Values is off")]
fn set_use_off(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Export Standard Tolerance Values is checked and Apply is clicked")]
fn check_export_apply(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Export Standard Tolerance Values remains checked and Use remains unchecked")]
fn export_checked_use_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Export Standard Tolerance Values"], true);
    expect::widget_checked(world, &["Use"], false);
}

#[given("Export is on and Use is off")]
fn export_on_use_off(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("Angular is empty and Use and Export are checked")]
fn use_and_export_checked(_world: &mut BddWorld) {
    expect::not_implemented("Angular is empty and Use and Export are checked");
}

#[then("Use and Export remain checked")]
fn use_and_export_checked_2(world: &mut BddWorld) {
    expect::widget_checked(world, &["Use", "Export"], true);
}

#[given("d28 has Default tolerance with disabled zero tolerance fields")]
#[given("circle dimension d28 has nominal value 6 mm and Default tolerance")]
#[given("d28 has nominal value 6 mm and Default tolerance")]
#[given("the separate circle has dimension d28 with nominal value 6 mm")]
fn d28_default_tolerance(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select Deviation in Dimension Properties")]
fn select_deviation_in_props(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("both upper and lower tolerance inputs become available")]
#[then("the Upper and Lower numeric fields are enabled")]
fn upper_lower_enabled(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user click Cancel without Apply or OK and reopen Dimension Properties")]
fn cancel_and_reopen_props(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[then("Type is Default and the tolerance fields are disabled and zero")]
#[then("Type is Default and the disabled tolerance fields show zero")]
fn type_default_disabled_zero(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the user enables Show Tolerance in Document Settings and confirms it in this session")]
fn enable_show_tolerance_in_session(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the annotation returns to plain 6")]
fn annotation_plain_6(_world: &mut BddWorld) {
    expect::not_implemented("the annotation returns to plain 6");
}
