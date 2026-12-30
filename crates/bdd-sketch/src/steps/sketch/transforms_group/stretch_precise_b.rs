// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (precise_steps part b) (#4306).

use super::{
    ops, rotate_state, shift_precise, shift_tool,
    stretch_tool::{self, STRETCH},
    stretch_window,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Auto Fade is clicked")]
fn auto_fade_clicked(world: &mut BddWorld) {
    shift_precise::open_settings(world);
    shift_precise::click_row(world, shift_precise::FADE);
    shift_precise::point_away(world);
}

#[then("the Y and Angle field strip remains visible after the delay")]
fn field_strip_remains_visible(world: &mut BddWorld) {
    expect::field_enabled(world, "Y", true);
    expect::field_enabled(world, shift_precise::ANGLE, true);
}

#[then("the mode selector and lower controls fade")]
fn mode_and_lower_fade(world: &mut BddWorld) {
    expect::text_absent(world, &["Coordinate mode", "Reposition Triad"]);
}

#[when("the visible Y input is clicked")]
fn visible_y_clicked(world: &mut BddWorld) {
    ops::click_ui(world, "Y");
}

#[then("Auto Fade is checked")]
fn auto_fade_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Auto Fade"], true);
}

#[when("Auto Fade is clicked again and settings reopened")]
fn auto_fade_again_reopen(world: &mut BddWorld) {
    shift_precise::click_row(world, shift_precise::FADE);
    shift_precise::open_settings(world);
}

#[given("Stretch is at base selection with its toolbar settings menu open")]
fn stretch_base_settings_open(world: &mut BddWorld) {
    shift_tool::asks_for_base(world, STRETCH);
    shift_precise::open_settings(world);
}

#[given("both toolbar preferences have been restored unchecked")]
fn both_prefs_restored_unchecked(world: &mut BddWorld) {
    // The preferences stay for the next scenario of one run, thus the user sets them here.
    shift_precise::close_settings(world);
    for row in [shift_precise::PIN, shift_precise::FADE] {
        shift_precise::set_row(world, row, false);
    }
    shift_precise::open_settings(world);
    stretch_window::settings_are_off(world);
}

#[then("the settings menu and precise toolbar close")]
fn settings_and_toolbar_close(world: &mut BddWorld) {
    expect::text_absent(world, &[shift_precise::PIN]);
    shift_precise::is_closed(world);
}

#[then("Stretch also closes and the application returns to Ready")]
fn stretch_closes_ready(world: &mut BddWorld) {
    stretch_tool::is_closed(world);
}

#[then("no new geometry displacement is accepted")]
fn no_new_displacement(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}
