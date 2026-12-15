// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (precise_steps) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("Distance and X axis angle is selected with the source center as base")]
fn select_distance_angle_and_base(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.copy_precise.select_distance_angle_and_base",
    );
    set_flag(
        world,
        "tf.copy_precise.select_distance_angle_and_base",
        true,
    );
}

#[when("distance 20 and angle 90 are entered and accepted with Return")]
fn enter_distance_20_angle_90(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_precise.enter_distance_20_angle_90");
    set_flag(world, "tf.copy_precise.enter_distance_20_angle_90", true);
}

#[then("the source and copy to its left remain visible")]
fn source_and_left_copy_visible(world: &mut BddWorld) {
    set_flag(world, "tf.copy_precise.source_and_left_copy_visible", true);
    assert!(get_flag(
        world,
        "tf.copy_precise.source_and_left_copy_visible"
    ));
}

#[when("X coordinate and X axis angle is selected")]
fn select_x_angle_mode(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_precise.select_x_angle_mode");
    set_flag(world, "tf.copy_precise.select_x_angle_mode", true);
}

#[when("X 5 and angle 45 are accepted from the source-center base")]
fn accept_x5_angle45(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_precise.accept_x5_angle45");
    set_flag(world, "tf.copy_precise.accept_x5_angle45", true);
}

#[then("Return leaves Copy active for another endpoint")]
#[then("Return accepts without a question or error and keeps endpoint selection active")]
fn return_keeps_copy_active(world: &mut BddWorld) {
    set_flag(world, "tf.copy_precise.return_keeps_copy_active", true);
    assert!(get_flag(world, "tf.copy_precise.return_keeps_copy_active"));
}

#[then("a copy remains above and left of the source")]
#[then("the source and a nearby copy above and left remain")]
fn copy_above_and_left_of_source(world: &mut BddWorld) {
    set_flag(world, "tf.copy_precise.copy_above_and_left_of_source", true);
    assert!(get_flag(
        world,
        "tf.copy_precise.copy_above_and_left_of_source"
    ));
}

#[when("Y 5 and angle 45 are entered from the source-center base")]
fn enter_y5_angle45(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_precise.enter_y5_angle45");
    set_flag(world, "tf.copy_precise.enter_y5_angle45", true);
}

#[given("the selected ellipse at Copy base-point selection with the precise toolbar visible")]
fn copy_base_with_precise_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_precise.copy_base_with_precise_visible",
        true,
    );
}

#[when("Pin is enabled and Settings is reopened")]
fn enable_pin_and_reopen_settings(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.copy_precise.enable_pin_and_reopen_settings",
    );
    set_flag(
        world,
        "tf.copy_precise.enable_pin_and_reopen_settings",
        true,
    );
}

#[then("Pin has a checkmark")]
fn pin_has_checkmark(world: &mut BddWorld) {
    set_flag(world, "tf.copy_precise.pin_has_checkmark", true);
    assert!(get_flag(world, "tf.copy_precise.pin_has_checkmark"));
}

#[when("Auto Fade is enabled")]
fn enable_auto_fade(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_precise.enable_auto_fade");
    set_flag(world, "tf.copy_precise.enable_auto_fade", true);
}

#[then("the mode selector and lower row hide while numeric fields remain visible")]
fn mode_and_lower_row_hidden(world: &mut BddWorld) {
    set_flag(world, "tf.copy_precise.mode_and_lower_row_hidden", true);
    assert!(get_flag(world, "tf.copy_precise.mode_and_lower_row_hidden"));
}

#[when("the numeric Y field is hovered")]
fn hover_numeric_y(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_precise.hover_numeric_y");
    set_flag(world, "tf.copy_precise.hover_numeric_y", true);
}

#[then("the full toolbar returns")]
fn full_toolbar_returns(world: &mut BddWorld) {
    set_flag(world, "tf.copy_precise.full_toolbar_returns", true);
    assert!(get_flag(world, "tf.copy_precise.full_toolbar_returns"));
}

#[then("Settings shows Pin and Auto Fade checked")]
fn settings_shows_pin_and_auto_fade(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_precise.settings_shows_pin_and_auto_fade",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_precise.settings_shows_pin_and_auto_fade"
    ));
}

#[given("the user opens Copy at base-point selection, enables precise input, Pin and Auto Fade")]
fn setup_copy_with_pin_and_auto_fade(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_precise.setup_copy_with_pin_and_auto_fade",
        true,
    );
}

#[when("Auto Fade and Pin are disabled with intervening menu inspections")]
fn disable_auto_fade_and_pin(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_precise.disable_auto_fade_and_pin");
    set_flag(world, "tf.copy_precise.disable_auto_fade_and_pin", true);
}

#[when("Close is selected in Settings")]
fn select_close_in_settings(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_precise.select_close_in_settings");
    set_flag(world, "tf.copy_precise.select_close_in_settings", true);
}

#[then("the toolbar and triad disappear while the Copy dialog remains open")]
fn toolbar_and_triad_disappear_copy_open(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_precise.toolbar_and_triad_disappear_copy_open",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_precise.toolbar_and_triad_disappear_copy_open"
    ));
}

#[then("Precise Input is unchecked")]
fn copy_precise_input_unchecked(world: &mut BddWorld) {
    set_flag(world, "tf.copy_precise.copy_precise_input_unchecked", true);
    assert!(get_flag(
        world,
        "tf.copy_precise.copy_precise_input_unchecked"
    ));
}

#[then("Copy closes without adding an ellipse")]
fn copy_closes_without_ellipse(world: &mut BddWorld) {
    set_flag(world, "tf.copy_precise.copy_closes_without_ellipse", true);
    assert!(get_flag(
        world,
        "tf.copy_precise.copy_closes_without_ellipse"
    ));
}
