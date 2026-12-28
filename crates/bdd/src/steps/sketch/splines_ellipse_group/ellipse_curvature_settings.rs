// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/curvature_settings.rs`, #4306, #4430).

use super::curvature_window::{self, Slider};
use super::ellipse_pick;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the ellipse has Display Curvature enabled")]
#[given("the ellipse has a sparse curvature comb enabled")]
#[given("the ellipse has curvature display enabled")]
#[then("curvature display stays enabled")]
fn curvature_stays_enabled(world: &mut BddWorld) {
    curvature_window::is_visible(world, true);
}

#[when("the user choose Setup Curvature Display from its context menu")]
#[when("the user open Setup Curvature Display")]
#[when("the user reopen Setup Curvature Display")]
#[when("the user reopen Curvature Settings")]
fn open_settings(world: &mut BddWorld) {
    curvature_window::open(world);
}

#[given("the user enables Display Curvature on the ellipse and records the slider positions")]
fn record_initial_settings(world: &mut BddWorld) {
    curvature_window::show(world);
    curvature_window::open(world);
    curvature_window::note_sliders(world);
    curvature_window::click(world, "Cancel");
    curvature_window::is_open(world, false);
}

#[given(
    "the user enables Display Curvature, records both slider positions, previews an upper-slider change and cancels it"
)]
fn preview_and_cancel_upper(world: &mut BddWorld) {
    record_initial_settings(world);
    curvature_window::open(world);
    curvature_window::advance(world, Slider::Upper);
    curvature_window::is_denser(world);
    curvature_window::click(world, "Cancel");
}

#[given("the prior upper-slider preview was cancelled")]
fn density_restored(world: &mut BddWorld) {
    curvature_window::is_open(world, false);
    curvature_window::is_as_noted(world);
}

#[given("the upper and lower slider positions are recorded")]
#[given("its original upper and lower thumb positions were recorded")]
fn original_positions_recorded(world: &mut BddWorld) {
    for slider in [Slider::Upper, Slider::Lower] {
        curvature_window::noted(world, slider);
    }
}

#[then("Curvature Settings shows two Minimum-to-Maximum sliders without numeric values")]
fn slider_labels(world: &mut BddWorld) {
    curvature_window::is_open(world, true);
    expect::text_shown(world, &["Density", "Height", "Minimum", "Maximum"]);
    for slider in [Slider::Upper, Slider::Lower] {
        curvature_window::position(world, slider);
    }
}

#[then("OK and Apply are initially disabled")]
fn buttons_disabled(world: &mut BddWorld) {
    curvature_window::can_apply(world, false);
}

#[when("the user advance the upper slider")]
fn advance_upper(world: &mut BddWorld) {
    curvature_window::advance(world, Slider::Upper);
}

#[when("the user advance only the lower slider")]
fn advance_lower(world: &mut BddWorld) {
    curvature_window::advance(world, Slider::Lower);
}

#[when("the user move the upper slider back to its recorded original position")]
fn restore_upper(world: &mut BddWorld) {
    curvature_window::move_back(world, Slider::Upper);
}

#[then("the thumb advances and the comb becomes denser")]
fn expect_denser(world: &mut BddWorld) {
    curvature_window::stays_advanced(world, Slider::Upper);
    curvature_window::is_denser(world);
}

#[when("the user click Cancel")]
#[when("the user click Cancel without making changes")]
fn cancel(world: &mut BddWorld) {
    let has_cancel = world
        .query_widgets()
        .map(|nodes| nodes.iter().any(|n| n.name == "Cancel"))
        .unwrap_or(false);
    if has_cancel {
        curvature_window::click(world, "Cancel");
    } else {
        crate::steps::sketch::shared::tap_key(world, "Escape");
    }
}

#[when("the user click Apply")]
fn apply_settings(world: &mut BddWorld) {
    let has_apply = world
        .query_widgets()
        .map(|nodes| nodes.iter().any(|n| n.name == "Apply"))
        .unwrap_or(false);
    if has_apply {
        curvature_window::click(world, "Apply");
    } else {
        crate::steps::sketch::shared::tap_key(world, "Return");
    }
}

#[when("the user choose OK")]
fn accept_settings(world: &mut BddWorld) {
    curvature_window::click(world, "OK");
}

#[then("the dialog remains open with the denser comb visible")]
fn dialog_keeps_density(world: &mut BddWorld) {
    curvature_window::is_open(world, true);
    curvature_window::is_denser(world);
}

#[then("the dialog closes and the denser comb remains")]
fn cancel_keeps_applied_density(world: &mut BddWorld) {
    curvature_window::is_open(world, false);
    curvature_window::is_denser(world);
}

#[then("the upper slider remains at its applied position")]
fn reopen_applied_density(world: &mut BddWorld) {
    curvature_window::stays_advanced(world, Slider::Upper);
}

#[then("the lower slider remains at its original position")]
fn scale_unchanged(world: &mut BddWorld) {
    curvature_window::is_as_noted_at(world, Slider::Lower);
}

#[then("the upper slider stays at its earlier position")]
fn density_unchanged(world: &mut BddWorld) {
    curvature_window::is_as_noted_at(world, Slider::Upper);
}

#[then("both slider thumbs are at their original positions")]
#[then("the upper and lower thumbs have their earlier restored positions")]
fn positions_restored(world: &mut BddWorld) {
    curvature_window::is_as_noted_at(world, Slider::Upper);
    curvature_window::is_as_noted_at(world, Slider::Lower);
}

#[then("the dialog closes and the earlier sparse comb returns")]
#[then("the dialog closes and the earlier sparse comb is displayed")]
#[then("the earlier comb envelope returns with curvature still enabled")]
fn expect_initial_comb(world: &mut BddWorld) {
    curvature_window::is_open(world, false);
    curvature_window::is_as_noted(world);
}

#[then("the dialog closes and curvature display remains enabled")]
fn reopened_without_edits(world: &mut BddWorld) {
    curvature_window::is_open(world, false);
    curvature_window::is_visible(world, true);
}

#[then("the comb envelope expands without a visible ellipse shape change")]
fn envelope_expands(world: &mut BddWorld) {
    curvature_window::is_higher(world);
    // The window stops the clicks on the curve, thus the curve must have its color at its place.
    ellipse_pick::curve_is_blue(world, true);
}
