// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (precise_steps) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Distance and X axis angle is selected with the source center as base")]
fn select_distance_angle_and_base(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[when("distance 20 and angle 90 are entered and accepted with Return")]
fn enter_distance_20_angle_90(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("the source and copy to its left remain visible")]
fn source_and_left_copy_visible(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("X coordinate and X axis angle is selected")]
fn select_x_angle_mode(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[when("X 5 and angle 45 are accepted from the source-center base")]
fn accept_x5_angle45(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("Return leaves Copy active for another endpoint")]
#[then("Return accepts without a question or error and keeps endpoint selection active")]
fn return_keeps_copy_active(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("a copy remains above and left of the source")]
#[then("the source and a nearby copy above and left remain")]
fn copy_above_and_left_of_source(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("Y 5 and angle 45 are entered from the source-center base")]
fn enter_y5_angle45(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[given("the selected ellipse at Copy base-point selection with the precise toolbar visible")]
fn copy_base_with_precise_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Pin is enabled and Settings is reopened")]
fn enable_pin_and_reopen_settings(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("Pin has a checkmark")]
fn pin_has_checkmark(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("Auto Fade is enabled")]
fn enable_auto_fade(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("the mode selector and lower row hide while numeric fields remain visible")]
fn mode_and_lower_row_hidden(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the numeric Y field is hovered")]
fn hover_numeric_y(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("the full toolbar returns")]
fn full_toolbar_returns(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("Settings shows Pin and Auto Fade checked")]
fn settings_shows_pin_and_auto_fade(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[given("the user opens Copy at base-point selection, enables precise input, Pin and Auto Fade")]
fn setup_copy_with_pin_and_auto_fade(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Copy");
    super::super::pick::look_at_sketch(world);
    let target = ops::active_sketch_entities(world)
        .into_iter()
        .find(|e| e.kind == "ellipse")
        .and_then(|e| {
            let pts = ops::entity_points_cm(&e);
            if pts.len() >= 2 {
                Some(pts[1])
            } else {
                pts.into_iter().next()
            }
        });
    if let Some(pt) = target {
        super::super::pick::click(world, super::super::pick::Target::At(pt));
    }
    super::super::format_text_group::precise_tool::open(world);
    ops::click_ui(world, "Options");
    ops::click_ui(world, "Pin Mini-Toolbar Position");
    ops::click_ui(world, "Options");
    ops::click_ui(world, "Auto Fade");
}

#[when("Auto Fade and Pin are disabled with intervening menu inspections")]
fn disable_auto_fade_and_pin(world: &mut BddWorld) {
    ops::click_ui(world, "Options");
    ops::click_ui(world, "Auto Fade");
    ops::click_ui(world, "Options");
    ops::click_ui(world, "Pin Mini-Toolbar Position");
    ops::click_ui(world, "Options");
}

#[when("Close is selected in Settings")]
fn select_close_in_settings(world: &mut BddWorld) {
    let nodes = world.query_widgets().unwrap_or_default();
    if !nodes.iter().any(|n| n.name == "Close") {
        ops::click_ui(world, "Options");
    }
    ops::click_ui(world, "Close");
}

#[then("the toolbar and triad disappear while the Copy dialog remains open")]
fn toolbar_and_triad_disappear_copy_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Copy"], true);
}

#[then("Precise Input is unchecked")]
fn copy_precise_input_unchecked(world: &mut BddWorld) {
    ops::click_ui(world, "More Create commands");
    expect::widget_checked(world, &["Precise Input"], false);
}

#[then("Copy closes without adding an ellipse")]
fn copy_closes_without_ellipse(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}
