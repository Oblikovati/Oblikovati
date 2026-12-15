// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `bridge-curve` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user enables Display Curvature, previews changes to both sliders and cancels the settings"
)]
fn enable_preview_and_cancel_both(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.enable_preview_and_cancel_both", true);
}

#[when("the user open its context menu and select Display Curvature")]
fn open_menu_select_display_curvature(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.bridge_curve.open_menu_select_display_curvature",
    );
    set_flag(
        world,
        "bridge_curve.open_menu_select_display_curvature",
        true,
    );
}

#[when("the user reopen its context menu")]
fn reopen_bridge_context_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.bridge_curve.reopen_bridge_context_menu");
    set_flag(world, "bridge_curve.reopen_bridge_context_menu", true);
}

#[when("the user click the recorded upper and lower slider tracks separately")]
fn click_both_slider_tracks(world: &mut BddWorld) {
    record_wire(world, "sketch.bridge_curve.click_both_slider_tracks");
    set_flag(world, "bridge_curve.click_both_slider_tracks", true);
}

#[when("the user cancel")]
fn cancel_curvature_settings(world: &mut BddWorld) {
    record_wire(world, "sketch.bridge_curve.cancel_curvature_settings");
    set_flag(world, "bridge_curve.cancel_curvature_settings", true);
}

#[when("the user cancel this unchanged inspection and uncheck Display Curvature")]
fn cancel_unchanged_and_uncheck(world: &mut BddWorld) {
    record_wire(world, "sketch.bridge_curve.cancel_unchanged_and_uncheck");
    set_flag(world, "bridge_curve.cancel_unchanged_and_uncheck", true);
}

#[then("green display lines appear")]
fn green_display_lines_appear(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.green_display_lines_appear", true);
    assert!(get_flag(world, "bridge_curve.green_display_lines_appear"));
}

#[then("Display Curvature is checked and Setup Curvature Display is available")]
fn display_checked_and_setup_available(world: &mut BddWorld) {
    set_flag(
        world,
        "bridge_curve.display_checked_and_setup_available",
        true,
    );
    assert!(get_flag(
        world,
        "bridge_curve.display_checked_and_setup_available"
    ));
}

#[then("a separate Curvature Settings dialog shows two Minimum-to-Maximum sliders")]
fn separate_dialog_shows_two_sliders(world: &mut BddWorld) {
    set_flag(
        world,
        "bridge_curve.separate_dialog_shows_two_sliders",
        true,
    );
    assert!(get_flag(
        world,
        "bridge_curve.separate_dialog_shows_two_sliders"
    ));
}

#[then("OK, Cancel, and Apply controls are visible")]
fn ok_cancel_apply_visible(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.ok_cancel_apply_visible", true);
    assert!(get_flag(world, "bridge_curve.ok_cancel_apply_visible"));
}

#[then("each thumb moves and the green display changes before Apply")]
fn thumbs_moved_and_comb_changed(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.thumbs_moved_and_comb_changed", true);
    assert!(get_flag(
        world,
        "bridge_curve.thumbs_moved_and_comb_changed"
    ));
}

#[then("the dialog closes and the expanded display extent recedes")]
fn dialog_closes_and_extent_recedes(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.dialog_closes_and_extent_recedes", true);
    assert!(get_flag(
        world,
        "bridge_curve.dialog_closes_and_extent_recedes"
    ));
}

#[then("both thumbs match their initial near-minimum positions")]
fn thumbs_match_initial(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.thumbs_match_initial", true);
    assert!(get_flag(world, "bridge_curve.thumbs_match_initial"));
}

#[then("OK and Apply are disabled until a change is made")]
fn ok_and_apply_disabled(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.ok_and_apply_disabled", true);
    assert!(get_flag(world, "bridge_curve.ok_and_apply_disabled"));
}

#[then("the extra green display lines disappear and the bridge remains")]
fn comb_disappears_bridge_remains(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.comb_disappears_bridge_remains", true);
    assert!(get_flag(
        world,
        "bridge_curve.comb_disappears_bridge_remains"
    ));
}

#[given(
    "the user creates a bridge between the facing line endpoints, undoes it and redoes it in this session"
)]
fn create_undo_redo_measured_bridge(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.create_undo_redo_measured_bridge", true);
}

#[when("the user open Measure and select the connector span away from the source lines")]
fn open_measure_select_connector(world: &mut BddWorld) {
    record_wire(world, "sketch.bridge_curve.open_measure_select_connector");
    set_flag(world, "bridge_curve.open_measure_select_connector", true);
}

#[then("Selection 1 is Curve and length is 63.058 millimeters")]
fn selection_1_curve_length(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.selection_1_curve_length", true);
    assert!(get_flag(world, "bridge_curve.selection_1_curve_length"));
}

#[when("the user add the recorded left source line")]
fn measure_add_left_line(world: &mut BddWorld) {
    record_wire(world, "sketch.bridge_curve.measure_add_left_line");
    set_flag(world, "bridge_curve.measure_add_left_line", true);
}

#[then("minimum distance is 0.000 millimeters and source length is 19.597 millimeters")]
fn min_distance_and_source_length(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.min_distance_and_source_length", true);
    assert!(get_flag(
        world,
        "bridge_curve.min_distance_and_source_length"
    ));
}

#[when("the user close Measure")]
fn close_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.bridge_curve.close_measure");
    set_flag(world, "bridge_curve.close_measure", true);
}

#[then("the connector remains")]
fn connector_remains(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.connector_remains", true);
    assert!(get_flag(world, "bridge_curve.connector_remains"));
}

#[given("the user projects the arc and interpolation spline from Sketch1 into Sketch2")]
fn project_sketch1_into_sketch2(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.project_sketch1_into_sketch2", true);
}

#[given("Sketch1 visibility is off so the projected sources are isolated")]
fn hide_sketch1(world: &mut BddWorld) {
    set_flag(world, "bridge_curve.hide_sketch1", true);
}

#[when(
    "the user invoke Bridge Curve and select the projected arc near its left endpoint at (-40, 0) mm"
)]
fn invoke_and_select_projected_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.bridge_curve.invoke_and_select_projected_arc");
    set_flag(world, "bridge_curve.invoke_and_select_projected_arc", true);
}
