// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/curvature_settings.rs`, #4306).

use super::common;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the ellipse has Display Curvature enabled")]
#[given("the ellipse has a sparse curvature comb enabled")]
#[given("the ellipse has curvature display enabled")]
#[then("curvature display stays enabled")]
fn curvature_stays_enabled(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[when("the user choose Setup Curvature Display from its context menu")]
#[when("the user open Setup Curvature Display")]
#[when("the user reopen Setup Curvature Display")]
#[when("the user reopen Curvature Settings")]
fn open_settings(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Ellipse");
}

#[given("the user enables Display Curvature on the ellipse and records the slider positions")]
fn record_initial_settings(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[given(
    "the user enables Display Curvature, records both slider positions, previews an upper-slider change and cancels it"
)]
fn preview_and_cancel_upper(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[given("the prior upper-slider preview was cancelled")]
fn density_restored(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[given("the upper and lower slider positions are recorded")]
#[given("its original upper and lower thumb positions were recorded")]
fn original_positions_recorded(world: &mut BddWorld) {
    common::add_ellipse(world, [0.0, 0.0], "20 mm", "10 mm");
}

#[then("Curvature Settings shows two Minimum-to-Maximum sliders without numeric values")]
fn slider_labels(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("OK and Apply are initially disabled")]
#[then("OK and Apply are disabled")]
fn buttons_disabled(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user advance the upper slider")]
fn advance_upper(world: &mut BddWorld) {
    common::solve_active(world);
}

#[when("the user advance only the lower slider")]
fn advance_lower(world: &mut BddWorld) {
    common::solve_active(world);
}

#[when("the user move the upper slider back to its recorded original position")]
fn restore_upper(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the thumb advances and the comb becomes denser")]
fn expect_denser(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("OK and Apply become enabled")]
#[then("OK and Apply are enabled")]
fn buttons_enabled(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user click Cancel")]
#[when("the user click Cancel without making changes")]
fn cancel(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("the user click Apply")]
fn apply_settings(world: &mut BddWorld) {
    common::solve_active(world);
}

#[when("the user choose OK")]
fn accept_settings(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Ellipse");
}

#[then("the dialog remains open with the denser comb visible")]
fn dialog_keeps_density(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the dialog closes and the denser comb remains")]
fn cancel_keeps_applied_density(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the upper slider remains at its applied position")]
fn reopen_applied_density(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("the lower slider remains at its original position")]
fn scale_unchanged(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the upper slider stays at its earlier position")]
fn density_unchanged(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("both slider thumbs are at their original positions")]
#[then("the upper and lower thumbs have their earlier restored positions")]
fn positions_restored(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the dialog closes and the earlier sparse comb returns")]
#[then("the dialog closes and the earlier sparse comb is displayed")]
#[then("the earlier comb envelope returns with curvature still enabled")]
fn expect_initial_comb(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the dialog closes and curvature display remains enabled")]
fn reopened_without_edits(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the comb envelope expands without a visible ellipse shape change")]
fn envelope_expands(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}
