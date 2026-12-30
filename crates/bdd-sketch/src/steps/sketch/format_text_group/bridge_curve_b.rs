// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `bridge-curve` (#4306).

use super::bridge_tool::{self, End, LEFT_LINE, LINES, LOWER_ARC};
use super::ops;
use crate::steps::sketch::{
    measure_tool, model_checks,
    pick::{self, Target},
    splines_ellipse_group::curvature_window::{self, Slider},
};
use crate::steps::{expect, shell::browser_tree::tree};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user enables Display Curvature, previews changes to both sliders and cancels the settings"
)]
fn enable_preview_and_cancel_both(world: &mut BddWorld) {
    curvature_window::show(world);
    curvature_window::open(world);
    curvature_window::note_sliders(world);
    click_both_slider_tracks(world);
    thumbs_moved_and_comb_changed(world);
    curvature_window::click(world, "Cancel");
    dialog_closes_and_extent_recedes(world);
}

#[when("the user open its context menu and select Display Curvature")]
fn open_menu_select_display_curvature(world: &mut BddWorld) {
    curvature_window::show(world);
}

#[when("the user reopen its context menu")]
fn reopen_bridge_context_menu(world: &mut BddWorld) {
    curvature_window::open_menu(world);
}

#[when("the user click the recorded upper and lower slider tracks separately")]
fn click_both_slider_tracks(world: &mut BddWorld) {
    for slider in [Slider::Upper, Slider::Lower] {
        curvature_window::advance(world, slider);
    }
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
    curvature_window::click(world, "Cancel");
    curvature_window::is_open(world, false);
    curvature_window::open_menu(world);
    expect::widget_checked(world, &["Display Curvature"], true);
    curvature_window::click_show(world);
}

#[then("green display lines appear")]
fn green_display_lines_appear(world: &mut BddWorld) {
    curvature_window::is_visible(world, true);
}

#[then("Display Curvature is checked and Setup Curvature Display is available")]
fn display_checked_and_setup_available(world: &mut BddWorld) {
    expect::widget_checked(world, &["Display Curvature"], true);
    expect::widget_enabled(world, &["Setup Curvature Display"], true);
}

#[then("a separate Curvature Settings dialog shows two Minimum-to-Maximum sliders")]
fn separate_dialog_shows_two_sliders(world: &mut BddWorld) {
    curvature_window::is_open(world, true);
    expect::text_shown(world, &["Minimum", "Maximum"]);
    curvature_window::note_sliders(world);
}

#[then("OK, Cancel, and Apply controls are visible")]
fn ok_cancel_apply_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["OK", "Cancel", "Apply"]);
}

#[then("each thumb moves and the green display changes before Apply")]
fn thumbs_moved_and_comb_changed(world: &mut BddWorld) {
    for slider in [Slider::Upper, Slider::Lower] {
        curvature_window::stays_advanced(world, slider);
    }
    curvature_window::is_denser(world);
    curvature_window::is_higher(world);
}

#[then("the dialog closes and the expanded display extent recedes")]
fn dialog_closes_and_extent_recedes(world: &mut BddWorld) {
    curvature_window::is_open(world, false);
    curvature_window::is_as_noted(world);
}

#[then("both thumbs match their initial near-minimum positions")]
fn thumbs_match_initial(world: &mut BddWorld) {
    for slider in [Slider::Upper, Slider::Lower] {
        curvature_window::is_as_noted_at(world, slider);
    }
}

#[then("OK and Apply are disabled until a change is made")]
fn ok_and_apply_disabled(world: &mut BddWorld) {
    curvature_window::can_apply(world, false);
}

#[then("the extra green display lines disappear and the bridge remains")]
fn comb_disappears_bridge_remains(world: &mut BddWorld) {
    curvature_window::is_visible(world, false);
    bridge_tool::is_there(world, true);
}

#[given(
    "the user creates a bridge between the facing line endpoints, undoes it and redoes it in this session"
)]
fn create_undo_redo_measured_bridge(world: &mut BddWorld) {
    bridge_tool::draw(world, LINES);
    ops::undo(world);
    bridge_tool::is_there(world, false);
    ops::redo(world);
    bridge_tool::is_there(world, true);
}

#[when("the user open Measure and select the connector span away from the source lines")]
fn open_measure_select_connector(world: &mut BddWorld) {
    let places = bridge_tool::connector_places(world);
    let middle = places[places.len() / 2];
    measure_tool::select(world, &[Target::At(middle)]);
}

#[then("Selection 1 is Curve and length is 63.058 millimeters")]
fn selection_1_curve_length(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Selection 1: Curve", "63.058 mm"]);
}

#[when("the user add the recorded left source line")]
fn measure_add_left_line(world: &mut BddWorld) {
    let at = bridge_tool::place_near(world, LEFT_LINE, End::Left);
    pick::click(world, Target::At(at));
}

#[then("minimum distance is 0.000 millimeters and source length is 19.597 millimeters")]
fn min_distance_and_source_length(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Minimum Distance 0.000 mm", "19.597 mm"]);
}

#[when("the user close Measure")]
fn close_measure(world: &mut BddWorld) {
    measure_tool::close(world);
}

#[then("the connector remains")]
fn connector_remains(world: &mut BddWorld) {
    bridge_tool::is_there(world, true);
}

#[given("the user projects the arc and interpolation spline from Sketch1 into Sketch2")]
fn project_sketch1_into_sketch2(world: &mut BddWorld) {
    bridge_tool::project_sources(world);
}

#[given("Sketch1 visibility is off so the projected sources are isolated")]
fn hide_sketch1(world: &mut BddWorld) {
    tree::choose_in_menu(world, "Sketch1", "Visibility");
    model_checks::sketch_is_shown(world, "Sketch1", false);
}

#[when(
    "the user invoke Bridge Curve and select the projected arc near its left endpoint at (-40, 0) mm"
)]
fn invoke_and_select_projected_arc(world: &mut BddWorld) {
    bridge_tool::start(world);
    bridge_tool::click(world, LOWER_ARC, End::Left);
}
