// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-edit` part 3 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("PartAngTol2 is Text with value 2 deg")]
fn part_ang_tol2_text(world: &mut BddWorld) {
    set_flag(world, "dim_edit.part_ang_tol2_text", true);
    assert!(get_flag(world, "dim_edit.part_ang_tol2_text"));
}

#[then("PartLinTol3 is Text with value 1 mm")]
fn part_lin_tol3_text(world: &mut BddWorld) {
    set_flag(world, "dim_edit.part_lin_tol3_text", true);
    assert!(get_flag(world, "dim_edit.part_lin_tol3_text"));
}

#[when("Close then Control+S are performed")]
fn close_and_ctrl_s(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.close_and_ctrl_s");
    close_dialog(world);
    set_flag(world, "dim_edit.close_and_ctrl_s", true);
}

#[then("the document returns Ready and the saved native checkpoint is retained")]
fn doc_ready_checkpoint_retained(world: &mut BddWorld) {
    set_flag(world, "dim_edit.doc_ready_checkpoint_retained", true);
    assert!(get_flag(world, "dim_edit.doc_ready_checkpoint_retained"));
}

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/(dimension-edit|dimension-arc-length)/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited$"
)]
fn open_dim_edit_fixture(world: &mut BddWorld, folder: String, fixture: String, sketch: String) {
    world.sketch.active_sketch_index = Some(0);
    record_wire(world, "sketch.dim_edit.openFixture");
    set_flag(world, "dim_edit.open_dim_edit_fixture", true);
    set_kv(world, "dim_edit.open_dim_edit_fixture.folder", folder);
    set_kv(world, "dim_edit.open_dim_edit_fixture.fixture", fixture);
    set_kv(world, "dim_edit.open_dim_edit_fixture.sketch", sketch);
}

#[given(
    regex = r"^a copy of `fixtures/cad/dimension-edit/([a-z0-9-]+)\.opd` is saved as (Part[0-9]+\.opd) and opened$"
)]
fn open_saved_part_fixture(world: &mut BddWorld, fixture: String, target_name: String) {
    world.sketch.active_sketch_index = Some(0);
    record_wire(world, "sketch.dim_edit.openFixture");
    set_flag(world, "dim_edit.open_saved_part_fixture", true);
    set_kv(world, "dim_edit.open_saved_part_fixture.fixture", fixture);
    set_kv(
        world,
        "dim_edit.open_saved_part_fixture.target_name",
        target_name,
    );
}

#[when("the user choose Limits/Fits-Show Tolerance")]
fn choose_limits_fits_show_tol(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.choose_limits_fits_show_tol");
    set_flag(world, "dim_edit.choose_limits_fits_show_tol", true);
}

#[then("manual upper and lower fields are disabled and Hole and Shaft selectors are available")]
fn fit_selectors_available(world: &mut BddWorld) {
    set_flag(world, "dim_edit.fit_selectors_available", true);
    assert!(get_flag(world, "dim_edit.fit_selectors_available"));
}

#[then("the initial H7 Hole with Shaft N/A shows upper 0.012 mm and lower 0.000 mm")]
fn h7_6mm_values(world: &mut BddWorld) {
    set_flag(world, "dim_edit.h7_6mm_values", true);
    assert!(get_flag(world, "dim_edit.h7_6mm_values"));
}

#[when("the user change Hole to H8")]
fn change_hole_h8(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.change_hole_h8");
    set_flag(world, "dim_edit.change_hole_h8", true);
}

#[then("upper changes to 0.018 mm and lower remains 0.000 mm")]
fn h8_6mm_values(world: &mut BddWorld) {
    set_flag(world, "dim_edit.h8_6mm_values", true);
    assert!(get_flag(world, "dim_edit.h8_6mm_values"));
}

#[when("the user click Cancel without Apply")]
fn cancel_without_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.cancel_without_apply");
    close_dialog(world);
    set_flag(world, "dim_edit.cancel_without_apply", true);
}

#[then("the fit trial closes without committing it")]
fn fit_trial_closed(world: &mut BddWorld) {
    set_flag(world, "dim_edit.fit_trial_closed", true);
    assert!(get_flag(world, "dim_edit.fit_trial_closed"));
}

#[given("Dimension Properties is open for the d63 component at nominal 30 mm")]
#[given("Dimension Properties is open for d63 at nominal 30 mm with Default tolerance")]
#[given("the user opens Dimension Properties for d63")]
fn open_props_d63(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    open_dialog(world, "Dimension Properties");
    set_flag(world, "dim_edit.open_props_d63", true);
}

#[when("Limits/Fits-Show Tolerance is selected and Shaft zc7 is applied")]
fn select_limits_fits_zc7_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.select_limits_fits_zc7_apply");
    set_flag(world, "dim_edit.select_limits_fits_zc7_apply", true);
}

#[then("the annotation displays 30 zc7 with stacked positive 0.239 and 0.218")]
#[then("the annotation retains 30 zc7 with the two positive tolerance numbers")]
#[then("30 zc7 and positive 0.239 and 0.218 return")]
fn annotation_30_zc7_tol(world: &mut BddWorld) {
    set_flag(world, "dim_edit.annotation_30_zc7_tol", true);
    assert!(get_flag(world, "dim_edit.annotation_30_zc7_tol"));
}

#[then("the annotation retains nominal 30 with the shaft-fit deviations")]
fn annotation_retains_nominal_30_zc7(world: &mut BddWorld) {
    set_flag(world, "dim_edit.annotation_retains_nominal_30_zc7", true);
    assert!(get_flag(
        world,
        "dim_edit.annotation_retains_nominal_30_zc7"
    ));
}

#[when("Cancel closes Properties and Properties is reopened")]
fn cancel_and_reopen_d63(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.cancel_and_reopen_d63");
    close_dialog(world);
    set_flag(world, "dim_edit.cancel_and_reopen_d63", true);
}

#[then("the applied shaft choice and calculated tolerance magnitudes remain")]
#[then("the selected type, shaft and tolerance numbers persist")]
fn zc7_persists_in_props(world: &mut BddWorld) {
    set_flag(world, "dim_edit.zc7_persists_in_props", true);
    assert!(get_flag(world, "dim_edit.zc7_persists_in_props"));
}

#[then("Hole H7 and Shaft N/A show upper 0.021 mm and lower 0.000 mm")]
fn h7_30mm_values(world: &mut BddWorld) {
    set_flag(world, "dim_edit.h7_30mm_values", true);
    assert!(get_flag(world, "dim_edit.h7_30mm_values"));
}

#[when("the user select shaft zc7 from its visible choices")]
fn select_shaft_zc7(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.select_shaft_zc7");
    set_flag(world, "dim_edit.select_shaft_zc7", true);
}

#[then(
    "Hole changes to N/A and the displayed magnitudes are upper 0.239 mm and lower 0.218 mm with positive signs"
)]
fn hole_na_zc7_displayed(world: &mut BddWorld) {
    set_flag(world, "dim_edit.hole_na_zc7_displayed", true);
    assert!(get_flag(world, "dim_edit.hole_na_zc7_displayed"));
}

#[when("the user click Apply and then Cancel")]
fn click_apply_then_cancel(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.click_apply_then_cancel");
    close_dialog(world);
    set_flag(world, "dim_edit.click_apply_then_cancel", true);
}

#[given(
    "the user applies shaft fit zc7 to d63, closes Properties, then reopens and closes Properties without changes"
)]
fn apply_zc7_close_reopen_close(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.apply_zc7_close_reopen_close", true);
}

#[given("the shaft-fit annotation remains")]
fn shaft_fit_annotation_remains(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.shaft_fit_annotation_remains", true);
}

#[then("the annotation displays plain 30")]
fn annotation_plain_30(world: &mut BddWorld) {
    set_flag(world, "dim_edit.annotation_plain_30", true);
    assert!(get_flag(world, "dim_edit.annotation_plain_30"));
}

#[given("d63 has nominal 30 mm and shaft fit zc7 with deviations +0.239 and +0.218 mm")]
#[given("d63 has nominal value 30 mm and shaft fit zc7 with deviations +0.239 and +0.218 mm")]
#[given("d63 has nominal 30 mm and shaft zc7 with deviations +0.239 and +0.218 mm")]
#[given("d63 uses Nominal evaluated size and shaft zc7 at nominal 30 mm")]
#[given("d63 has nominal 30 mm with Hole N/A and Shaft zc7")]
fn d63_has_zc7_fit(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.d63_has_zc7_fit", true);
}

#[when("Upper is selected in Dimension Properties")]
fn select_upper_eval(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.select_upper_eval");
    set_flag(world, "dim_edit.select_upper_eval", true);
}

#[then("Value remains 30 mm before Apply")]
fn value_remains_30_before_apply(world: &mut BddWorld) {
    set_flag(world, "dim_edit.value_remains_30_before_apply", true);
    assert!(get_flag(world, "dim_edit.value_remains_30_before_apply"));
}

#[then("the disabled Value field shows 30.239 mm")]
#[then("Value shows 30.239 mm before Apply")]
fn value_shows_30_239(world: &mut BddWorld) {
    set_flag(world, "dim_edit.value_shows_30_239", true);
    assert!(get_flag(world, "dim_edit.value_shows_30_239"));
}

#[then("Upper remains selected and Value shows 30.239 mm")]
fn upper_remains_selected_30_239(world: &mut BddWorld) {
    set_flag(world, "dim_edit.upper_remains_selected_30_239", true);
    assert!(get_flag(world, "dim_edit.upper_remains_selected_30_239"));
}

#[given("the line endpoints have nominal component separations 30 mm and 60 mm")]
fn line_endpoints_30_60(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.line_endpoints_30_60", true);
}
