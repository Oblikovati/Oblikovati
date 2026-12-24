// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/curvature_settings.rs`, #4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the ellipse has Display Curvature enabled")]
#[given("the ellipse has a sparse curvature comb enabled")]
#[given("the ellipse has curvature display enabled")]
fn curvature_stays_enabled(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("curvature display stays enabled")]
fn curvature_stays_enabled_2(_world: &mut BddWorld) {
    expect::not_implemented("curvature display stays enabled");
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
fn slider_labels(_world: &mut BddWorld) {
    expect::not_implemented(
        "Curvature Settings shows two Minimum-to-Maximum sliders without numeric values",
    );
}

#[then("OK and Apply are initially disabled")]
fn buttons_disabled(_world: &mut BddWorld) {
    expect::not_implemented("OK and Apply are initially disabled");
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
fn expect_denser(_world: &mut BddWorld) {
    expect::not_implemented("the thumb advances and the comb becomes denser");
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
fn dialog_keeps_density(_world: &mut BddWorld) {
    expect::not_implemented("the dialog remains open with the denser comb visible");
}

#[then("the dialog closes and the denser comb remains")]
fn cancel_keeps_applied_density(_world: &mut BddWorld) {
    expect::not_implemented("the dialog closes and the denser comb remains");
}

#[then("the upper slider remains at its applied position")]
fn reopen_applied_density(_world: &mut BddWorld) {
    expect::not_implemented("the upper slider remains at its applied position");
}

#[then("the lower slider remains at its original position")]
fn scale_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("the lower slider remains at its original position");
}

#[then("the upper slider stays at its earlier position")]
fn density_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("the upper slider stays at its earlier position");
}

#[then("both slider thumbs are at their original positions")]
#[then("the upper and lower thumbs have their earlier restored positions")]
fn positions_restored(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the dialog closes and the earlier sparse comb returns")]
#[then("the dialog closes and the earlier sparse comb is displayed")]
#[then("the earlier comb envelope returns with curvature still enabled")]
fn expect_initial_comb(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the dialog closes and curvature display remains enabled")]
fn reopened_without_edits(_world: &mut BddWorld) {
    expect::not_implemented("the dialog closes and curvature display remains enabled");
}

#[then("the comb envelope expands without a visible ellipse shape change")]
fn envelope_expands(_world: &mut BddWorld) {
    expect::not_implemented("the comb envelope expands without a visible ellipse shape change");
}
