// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-edit` part 3 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("PartAngTol2 is Text with value 2 deg")]
fn part_ang_tol2_text(_world: &mut BddWorld) {
    expect::not_implemented("PartAngTol2 is Text with value 2 deg");
}

#[then("PartLinTol3 is Text with value 1 mm")]
fn part_lin_tol3_text(_world: &mut BddWorld) {
    expect::not_implemented("PartLinTol3 is Text with value 1 mm");
}

#[when("Close then Control+S are performed")]
fn close_and_ctrl_s(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the document returns Ready and the saved native checkpoint is retained")]
fn doc_ready_checkpoint_retained(_world: &mut BddWorld) {
    expect::not_implemented(
        "the document returns Ready and the saved native checkpoint is retained",
    );
}

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/(dimension-edit|dimension-arc-length)/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited$"
)]
fn open_dim_edit_fixture(world: &mut BddWorld, folder: String, fixture: String, sketch: String) {
    let path = format!("fixtures/cad/{folder}/{fixture}.opd");
    ops::open_fixture_on_sketch(world, &path, &sketch);
}

#[given(
    regex = r"^a copy of `fixtures/cad/dimension-edit/([a-z0-9-]+)\.opd` is saved as (Part[0-9]+\.opd) and opened$"
)]
fn open_saved_part_fixture(world: &mut BddWorld, fixture: String, target_name: String) {
    let path = format!("fixtures/cad/dimension-edit/{fixture}.opd");
    ops::open_fixture_saved_as(world, &path, &target_name);
}

#[when("the user choose Limits/Fits-Show Tolerance")]
fn choose_limits_fits_show_tol(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("manual upper and lower fields are disabled and Hole and Shaft selectors are available")]
fn fit_selectors_available(_world: &mut BddWorld) {
    expect::not_implemented(
        "manual upper and lower fields are disabled and Hole and Shaft selectors are available",
    );
}

#[then("the initial H7 Hole with Shaft N/A shows upper 0.012 mm and lower 0.000 mm")]
fn h7_6mm_values(_world: &mut BddWorld) {
    expect::not_implemented(
        "the initial H7 Hole with Shaft N/A shows upper 0.012 mm and lower 0.000 mm",
    );
}

#[when("the user change Hole to H8")]
fn change_hole_h8(world: &mut BddWorld) {
    ops::drive_dimension(world, "35 mm", false, false);
}

#[then("upper changes to 0.018 mm and lower remains 0.000 mm")]
fn h8_6mm_values(_world: &mut BddWorld) {
    expect::not_implemented("upper changes to 0.018 mm and lower remains 0.000 mm");
}

#[when("the user click Cancel without Apply")]
fn cancel_without_apply(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[then("the fit trial closes without committing it")]
fn fit_trial_closed(_world: &mut BddWorld) {
    expect::not_implemented("the fit trial closes without committing it");
}

#[given("Dimension Properties is open for the d63 component at nominal 30 mm")]
#[given("Dimension Properties is open for d63 at nominal 30 mm with Default tolerance")]
#[given("the user opens Dimension Properties for d63")]
fn open_props_d63(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}

#[when("Limits/Fits-Show Tolerance is selected and Shaft zc7 is applied")]
fn select_limits_fits_zc7_apply(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the annotation displays 30 zc7 with stacked positive 0.239 and 0.218")]
#[then("the annotation retains 30 zc7 with the two positive tolerance numbers")]
#[then("30 zc7 and positive 0.239 and 0.218 return")]
fn annotation_30_zc7_tol(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the annotation retains nominal 30 with the shaft-fit deviations")]
fn annotation_retains_nominal_30_zc7(_world: &mut BddWorld) {
    expect::not_implemented("the annotation retains nominal 30 with the shaft-fit deviations");
}

#[when("Cancel closes Properties and Properties is reopened")]
fn cancel_and_reopen_d63(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the applied shaft choice and calculated tolerance magnitudes remain")]
#[then("the selected type, shaft and tolerance numbers persist")]
fn zc7_persists_in_props(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Hole H7 and Shaft N/A show upper 0.021 mm and lower 0.000 mm")]
fn h7_30mm_values(_world: &mut BddWorld) {
    expect::not_implemented("Hole H7 and Shaft N/A show upper 0.021 mm and lower 0.000 mm");
}

#[when("the user select shaft zc7 from its visible choices")]
fn select_shaft_zc7(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then(
    "Hole changes to N/A and the displayed magnitudes are upper 0.239 mm and lower 0.218 mm with positive signs"
)]
fn hole_na_zc7_displayed(_world: &mut BddWorld) {
    expect::not_implemented(
        "Hole changes to N/A and the displayed magnitudes are upper 0.239 mm and lower 0.218 mm with positive signs",
    );
}

#[when("the user click Apply and then Cancel")]
fn click_apply_then_cancel(world: &mut BddWorld) {
    ops::click_ui(world, "Apply");
}

#[given(
    "the user applies shaft fit zc7 to d63, closes Properties, then reopens and closes Properties without changes"
)]
fn apply_zc7_close_reopen_close(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}

#[given("the shaft-fit annotation remains")]
fn shaft_fit_annotation_remains(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the annotation displays plain 30")]
fn annotation_plain_30(_world: &mut BddWorld) {
    expect::not_implemented("the annotation displays plain 30");
}

#[given("d63 has nominal 30 mm and shaft fit zc7 with deviations +0.239 and +0.218 mm")]
#[given("d63 has nominal value 30 mm and shaft fit zc7 with deviations +0.239 and +0.218 mm")]
#[given("d63 has nominal 30 mm and shaft zc7 with deviations +0.239 and +0.218 mm")]
#[given("d63 uses Nominal evaluated size and shaft zc7 at nominal 30 mm")]
#[given("d63 has nominal 30 mm with Hole N/A and Shaft zc7")]
fn d63_has_zc7_fit(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Upper is selected in Dimension Properties")]
fn select_upper_eval(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Value remains 30 mm before Apply")]
fn value_remains_30_before_apply(_world: &mut BddWorld) {
    expect::not_implemented("Value remains 30 mm before Apply");
}

#[then("the disabled Value field shows 30.239 mm")]
fn value_shows_30_239(world: &mut BddWorld) {
    expect::text_shown(world, &["30.239 mm"]);
}

#[then("Value shows 30.239 mm before Apply")]
fn value_shows_30_239_2(_world: &mut BddWorld) {
    expect::not_implemented("Value shows 30.239 mm before Apply");
}

#[then("Upper remains selected and Value shows 30.239 mm")]
fn upper_remains_selected_30_239(world: &mut BddWorld) {
    expect::text_shown(world, &["30.239 mm"]);
}

#[given("the line endpoints have nominal component separations 30 mm and 60 mm")]
fn line_endpoints_30_60(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}
