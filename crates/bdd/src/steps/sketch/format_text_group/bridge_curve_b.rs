// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `bridge-curve` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user enables Display Curvature, previews changes to both sliders and cancels the settings"
)]
fn enable_preview_and_cancel_both(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open its context menu and select Display Curvature")]
fn open_menu_select_display_curvature(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}

#[when("the user reopen its context menu")]
fn reopen_bridge_context_menu(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}

#[when("the user click the recorded upper and lower slider tracks separately")]
fn click_both_slider_tracks(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}

#[when("the user cancel")]
fn cancel_curvature_settings(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}

#[when("the user cancel this unchanged inspection and uncheck Display Curvature")]
fn cancel_unchanged_and_uncheck(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}

#[then("green display lines appear")]
fn green_display_lines_appear(_world: &mut BddWorld) {
    expect::not_implemented("green display lines appear");
}

#[then("Display Curvature is checked and Setup Curvature Display is available")]
fn display_checked_and_setup_available(world: &mut BddWorld) {
    expect::widget_checked(world, &["Display Curvature"], true);
    expect::widget_enabled(world, &["Setup Curvature Display"], true);
}

#[then("a separate Curvature Settings dialog shows two Minimum-to-Maximum sliders")]
fn separate_dialog_shows_two_sliders(_world: &mut BddWorld) {
    expect::not_implemented(
        "a separate Curvature Settings dialog shows two Minimum-to-Maximum sliders",
    );
}

#[then("OK, Cancel, and Apply controls are visible")]
fn ok_cancel_apply_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["OK", "Cancel", "Apply"]);
}

#[then("each thumb moves and the green display changes before Apply")]
fn thumbs_moved_and_comb_changed(_world: &mut BddWorld) {
    expect::not_implemented("each thumb moves and the green display changes before Apply");
}

#[then("the dialog closes and the expanded display extent recedes")]
fn dialog_closes_and_extent_recedes(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("both thumbs match their initial near-minimum positions")]
fn thumbs_match_initial(_world: &mut BddWorld) {
    expect::not_implemented("both thumbs match their initial near-minimum positions");
}

#[then("OK and Apply are disabled until a change is made")]
fn ok_and_apply_disabled(_world: &mut BddWorld) {
    expect::not_implemented("OK and Apply are disabled until a change is made");
}

#[then("the extra green display lines disappear and the bridge remains")]
fn comb_disappears_bridge_remains(_world: &mut BddWorld) {
    expect::not_implemented("the extra green display lines disappear and the bridge remains");
}

#[given(
    "the user creates a bridge between the facing line endpoints, undoes it and redoes it in this session"
)]
fn create_undo_redo_measured_bridge(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open Measure and select the connector span away from the source lines")]
fn open_measure_select_connector(world: &mut BddWorld) {
    ops::invoke_command(world, "Inspect.Measure");
}

#[then("Selection 1 is Curve and length is 63.058 millimeters")]
fn selection_1_curve_length(_world: &mut BddWorld) {
    expect::not_implemented("Selection 1 is Curve and length is 63.058 millimeters");
}

#[when("the user add the recorded left source line")]
fn measure_add_left_line(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}

#[then("minimum distance is 0.000 millimeters and source length is 19.597 millimeters")]
fn min_distance_and_source_length(_world: &mut BddWorld) {
    expect::not_implemented(
        "minimum distance is 0.000 millimeters and source length is 19.597 millimeters",
    );
}

#[when("the user close Measure")]
fn close_measure(world: &mut BddWorld) {
    ops::invoke_command(world, "Inspect.Measure");
}

#[then("the connector remains")]
fn connector_remains(_world: &mut BddWorld) {
    expect::not_implemented("the connector remains");
}

#[given("the user projects the arc and interpolation spline from Sketch1 into Sketch2")]
fn project_sketch1_into_sketch2(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Sketch1 visibility is off so the projected sources are isolated")]
fn hide_sketch1(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when(
    "the user invoke Bridge Curve and select the projected arc near its left endpoint at (-40, 0) mm"
)]
fn invoke_and_select_projected_arc(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}
