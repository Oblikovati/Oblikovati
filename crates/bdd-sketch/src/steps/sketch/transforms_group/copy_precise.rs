// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (precise_steps) (#4306, #4430).

use super::super::format_text_group::precise_tool;
use super::{
    ops, rotate_state,
    shift_precise::{self, DISTANCE_ANGLE, FADE, PIN, X_ANGLE, XY, Y_ANGLE},
    shift_tool::{self, COPY},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

const ELLIPSE: &str = "ellipse";

/// Click the center of the ellipse as the base point, and accept the typed position with Enter.
fn accept_from_center(world: &mut BddWorld, mode: &str, values: [&str; 2], by: [f64; 2]) {
    let center = shift_tool::center_of(world, ELLIPSE);
    shift_tool::pick_base(world, COPY, center);
    shift_precise::accept_pair(world, mode, values);
    shift_tool::typed(world, by);
}

#[when("Distance and X axis angle is selected with the source center as base")]
fn select_distance_angle_and_base(world: &mut BddWorld) {
    shift_precise::choose_mode(world, DISTANCE_ANGLE);
    let center = shift_tool::center_of(world, ELLIPSE);
    shift_tool::pick_base(world, COPY, center);
}

#[when("distance 20 and angle 90 are entered and accepted with Return")]
fn enter_distance_20_angle_90(world: &mut BddWorld) {
    shift_precise::accept_pair(world, DISTANCE_ANGLE, ["20", "90"]);
    shift_tool::typed(world, [0.0, 2.0]);
}

#[then("the source and copy to its left remain visible")]
fn source_and_left_copy_visible(world: &mut BddWorld) {
    shift_tool::is_copied(world);
    let [right, up] = shift_tool::shift_on_screen(world);
    assert!(
        -right > up.abs(),
        "copy: expected it at the left, got {right} mm right and {up} mm up"
    );
}

#[when("X coordinate and X axis angle is selected")]
fn select_x_angle_mode(world: &mut BddWorld) {
    shift_precise::choose_mode(world, X_ANGLE);
}

#[when("X 5 and angle 45 are accepted from the source-center base")]
fn accept_x5_angle45(world: &mut BddWorld) {
    accept_from_center(world, X_ANGLE, ["5", "45"], [0.5, 0.5]);
}

#[then("Return leaves Copy active for another endpoint")]
#[then("Return accepts without a question or error and keeps endpoint selection active")]
fn return_keeps_copy_active(world: &mut BddWorld) {
    shift_tool::asks_for_end(world, COPY);
}

#[then("a copy remains above and left of the source")]
#[then("the source and a nearby copy above and left remain")]
fn copy_above_and_left_of_source(world: &mut BddWorld) {
    shift_tool::is_copied(world);
    let [right, up] = shift_tool::shift_on_screen(world);
    assert!(
        right < 0.0 && up > 0.0,
        "copy: expected it above and left, got {right} mm right and {up} mm up"
    );
}

#[when("Y 5 and angle 45 are entered from the source-center base")]
fn enter_y5_angle45(world: &mut BddWorld) {
    accept_from_center(world, Y_ANGLE, ["5", "45"], [0.5, 0.5]);
}

#[given("the selected ellipse at Copy base-point selection with the precise toolbar visible")]
fn copy_base_with_precise_visible(world: &mut BddWorld) {
    shift_tool::open(world, COPY);
    shift_tool::pick_round(world, ELLIPSE);
    shift_tool::request_base(world, COPY);
    shift_precise::switch_on(world, COPY);
    shift_precise::choose_mode(world, XY);
}

#[when("Pin is enabled and Settings is reopened")]
fn enable_pin_and_reopen_settings(world: &mut BddWorld) {
    shift_precise::set_row(world, PIN, true);
    shift_precise::open_settings(world);
}

#[then("Pin has a checkmark")]
fn pin_has_checkmark(world: &mut BddWorld) {
    expect::widget_checked(world, &[PIN], true);
}

#[when("Auto Fade is enabled")]
fn enable_auto_fade(world: &mut BddWorld) {
    shift_precise::fade_out(world);
}

#[then("the mode selector and lower row hide while numeric fields remain visible")]
fn mode_and_lower_row_hidden(world: &mut BddWorld) {
    shift_precise::is_faded(world, true);
}

#[when("the numeric Y field is hovered")]
fn hover_numeric_y(world: &mut BddWorld) {
    world.hover_widget("Y").expect("move the pointer to Y");
}

#[then("the full toolbar returns")]
fn full_toolbar_returns(world: &mut BddWorld) {
    shift_precise::is_faded(world, false);
}

#[then("Settings shows Pin and Auto Fade checked")]
fn settings_shows_pin_and_auto_fade(world: &mut BddWorld) {
    for row in [PIN, FADE] {
        shift_precise::row_is(world, row, true);
    }
}

#[given("the user opens Copy at base-point selection, enables precise input, Pin and Auto Fade")]
fn setup_copy_with_pin_and_auto_fade(world: &mut BddWorld) {
    copy_base_with_precise_visible(world);
    for row in [PIN, FADE] {
        shift_precise::set_row(world, row, true);
    }
}

#[when("Auto Fade and Pin are disabled with intervening menu inspections")]
fn disable_auto_fade_and_pin(world: &mut BddWorld) {
    for row in [FADE, PIN] {
        shift_precise::set_row(world, row, false);
    }
    shift_precise::open_settings(world);
}

#[when("Close is selected in Settings")]
fn select_close_in_settings(world: &mut BddWorld) {
    shift_precise::open_settings(world);
    ops::click_ui(world, "Close");
}

#[then("the toolbar and triad disappear while the Copy dialog remains open")]
fn toolbar_and_triad_disappear_copy_open(world: &mut BddWorld) {
    shift_precise::is_closed(world);
    expect::panel_open(world, &[COPY], true);
}

#[then("Precise Input is unchecked")]
fn copy_precise_input_unchecked(world: &mut BddWorld) {
    ops::click_ui(world, "More Create commands");
    expect::widget_checked(world, &[precise_tool::WINDOW], false);
}

#[then("Copy closes without adding an ellipse")]
fn copy_closes_without_ellipse(world: &mut BddWorld) {
    expect::panel_open(world, &[COPY], false);
    rotate_state::is_at(world, 0);
}
