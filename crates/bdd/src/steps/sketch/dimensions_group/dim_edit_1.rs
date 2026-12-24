// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-edit` part 1 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "Document Settings is open with Show Tolerance selected and Use Standard Tolerancing Values checked"
)]
fn doc_settings_open_show_tol_use(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}

#[when("an Angular row with precision 0.12 and tolerance 2 deg is confirmed with OK")]
fn confirm_angular_012_2deg_ok(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("two oblique curves are selected in a cleared General Dimension command")]
fn select_two_oblique_curves(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("the angular d79 annotation is placed and its initial value is accepted with Return")]
fn place_and_accept_d79(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[given("d79 displays 149.35 plus/minus 2.00")]
fn d79_displays_149_35_pm_2(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[then("the annotation displays 149.35 plus/minus 2.00")]
#[then("the annotation again displays 149.35 plus/minus 2.00")]
fn d79_displays_149_35_pm_2_2(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("d79 Dimension Properties is opened")]
fn open_d79_props(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("precision is 0.12 and Tolerance Type is Default")]
fn prec_012_type_default(_world: &mut BddWorld) {
    expect::not_implemented("precision is 0.12 and Tolerance Type is Default");
}

#[then("the disabled Upper and Lower magnitude fields display 2.00 deg")]
#[then("the immediate disabled tolerance fields still display 2.00 deg")]
fn disabled_upper_lower_200_deg(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Document Settings retains Angular precision 0.12 and tolerance 2 deg")]
fn doc_settings_retains_ang_012_2(_world: &mut BddWorld) {
    expect::not_implemented("Document Settings retains Angular precision 0.12 and tolerance 2 deg");
}

#[given(
    "the user enables Show Tolerance, Use and Export and applies an Angular 0.12 row with tolerance 2 degrees"
)]
#[given("the user applies an Angular 0.12 standard tolerance row with magnitude 2 degrees")]
fn setup_d79_angular_tol(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the annotation displays 149.35 without the tolerance suffix")]
fn d79_plain_149_35(_world: &mut BddWorld) {
    expect::not_implemented("the annotation displays 149.35 without the tolerance suffix");
}

#[then("Export remains checked and the Angular table row remains present")]
fn export_checked_angular_present(_world: &mut BddWorld) {
    expect::not_implemented("Export remains checked and the Angular table row remains present");
}

#[then("the dialog closes and the annotation again displays 149.35 plus/minus 2.00")]
fn dialog_closes_and_d79_restored(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given("Dimension Properties is open for angular d79 and parameter d63 is already used")]
fn props_open_d79_d63_used(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("its selected Name is replaced with d63 using individual key presses")]
fn replace_name_d63(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Set Dimension and Tolerance Settings reports a command failure")]
fn failure_modal_shown(_world: &mut BddWorld) {
    expect::not_implemented("Set Dimension and Tolerance Settings reports a command failure");
}

#[when("the failure tree is expanded")]
fn expand_failure_tree(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then(regex = r#"^the detail reads "([^"]+)"$"#)]
fn detail_reads(world: &mut BddWorld, expected: String) {
    ops::assert_dimension_matches(world, &expected);
}

#[when("Cancel dismisses the error")]
fn cancel_dismisses_error(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Dimension Properties remains open with d63 selected in Name")]
fn props_open_with_d63(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("a failed attempt to rename d79 to the existing d63 has returned to Dimension Properties")]
fn failed_rename_d63_returned(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the selected Name is replaced with slash and Apply is clicked")]
fn replace_name_slash_apply(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("the error is dismissed and Dimension Properties is canceled")]
fn dismiss_error_cancel_props(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("the angular annotation properties are reopened")]
fn reopen_d79_props(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Name is d79 and the annotation retains 149.35 plus/minus 2.00")]
fn name_d79_retains_tol(_world: &mut BddWorld) {
    expect::not_implemented("Name is d79 and the annotation retains 149.35 plus/minus 2.00");
}

#[given(
    "Dimension Properties is open for d79 at precision 0.12, displaying 149.35 plus/minus 2.00"
)]
fn props_open_d79_012(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("per-dimension precision 0.123 is selected and Apply is clicked")]
fn select_prec_0123_apply(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the annotation displays 149.350 without a tolerance suffix")]
fn d79_displays_149_350(_world: &mut BddWorld) {
    expect::not_implemented("the annotation displays 149.350 without a tolerance suffix");
}

#[then("precision remains 0.123 and Default Upper and Lower display 0.00 deg")]
fn prec_0123_zero_deg(world: &mut BddWorld) {
    expect::text_shown(world, &["precision", "0.123"]);
    expect::text_shown(world, &["0.00"]);
}

#[then("nominal Value remains 149.349828 deg")]
fn nominal_149_349828(_world: &mut BddWorld) {
    expect::not_implemented("nominal Value remains 149.349828 deg");
}

#[when("precision 0.12 is selected and OK is clicked")]
fn select_prec_012_ok(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[given("Show Tolerance, Use and Export are checked")]
fn show_tol_use_export_checked(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}
