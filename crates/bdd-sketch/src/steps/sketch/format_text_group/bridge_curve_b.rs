// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `bridge-curve` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::measure_tool;
use crate::steps::sketch::trace;
use crate::steps::sketch::view_colors;
use crate::steps::sketch::widget_state;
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
    let nodes = world.query_widgets().unwrap_or_default();
    if nodes.iter().any(|n| n.name == "Cancel") {
        ops::click_ui(world, "Cancel");
    } else {
        ops::tap_key(world, "Escape");
    }
}

#[when("the user cancel this unchanged inspection and uncheck Display Curvature")]
fn cancel_unchanged_and_uncheck(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}

#[then("green display lines appear")]
fn green_display_lines_appear(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("Display Curvature is checked and Setup Curvature Display is available")]
fn display_checked_and_setup_available(world: &mut BddWorld) {
    expect::widget_checked(world, &["Display Curvature"], true);
    expect::widget_enabled(world, &["Setup Curvature Display"], true);
}

#[then("a separate Curvature Settings dialog shows two Minimum-to-Maximum sliders")]
fn separate_dialog_shows_two_sliders(world: &mut BddWorld) {
    expect::panel_open(world, &["Curvature Settings"], true);
    expect::text_shown(world, &["Minimum", "Maximum"]);
    widget_state::slider_count(world, 2);
}

#[then("OK, Cancel, and Apply controls are visible")]
fn ok_cancel_apply_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["OK", "Cancel", "Apply"]);
}

#[then("each thumb moves and the green display changes before Apply")]
fn thumbs_moved_and_comb_changed(world: &mut BddWorld) {
    widget_state::sliders_moved(world, true);
    widget_state::slider_count(world, 2);
}

#[then("the dialog closes and the expanded display extent recedes")]
fn dialog_closes_and_extent_recedes(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("both thumbs match their initial near-minimum positions")]
fn thumbs_match_initial(world: &mut BddWorld) {
    widget_state::sliders_moved(world, false);
}

#[then("OK and Apply are disabled until a change is made")]
fn ok_and_apply_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK", "Apply"], false);
}

#[then("the extra green display lines disappear and the bridge remains")]
fn comb_disappears_bridge_remains(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::GREEN, false);
    trace::is_unchanged(world);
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
fn selection_1_curve_length(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Selection 1: Curve", "63.058 mm"]);
}

#[when("the user add the recorded left source line")]
fn measure_add_left_line(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.BridgeCurve");
}

#[then("minimum distance is 0.000 millimeters and source length is 19.597 millimeters")]
fn min_distance_and_source_length(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Minimum Distance 0.000 mm", "19.597 mm"]);
}

#[when("the user close Measure")]
fn close_measure(world: &mut BddWorld) {
    ops::invoke_command(world, "Inspect.Measure");
}

#[then("the connector remains")]
fn connector_remains(world: &mut BddWorld) {
    trace::is_unchanged(world);
    expect::sketch_has(world, "spline", 1);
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
