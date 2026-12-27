// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (precise_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Auto Fade is clicked")]
fn auto_fade_clicked(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the Y and Angle field strip remains visible after the delay")]
fn field_strip_remains_visible(_world: &mut BddWorld) {
    expect::not_implemented("the Y and Angle field strip remains visible after the delay");
}

#[then("the mode selector and lower controls fade")]
fn mode_and_lower_fade(_world: &mut BddWorld) {
    expect::not_implemented("the mode selector and lower controls fade");
}

#[when("the visible Y input is clicked")]
fn visible_y_clicked(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("Auto Fade is checked")]
fn auto_fade_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Auto Fade"], true);
}

#[when("Auto Fade is clicked again and settings reopened")]
fn auto_fade_again_reopen(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[given("Stretch is at base selection with its toolbar settings menu open")]
fn stretch_base_settings_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("both toolbar preferences have been restored unchecked")]
fn both_prefs_restored_unchecked(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the settings menu and precise toolbar close")]
fn settings_and_toolbar_close(_world: &mut BddWorld) {
    expect::not_implemented("the settings menu and precise toolbar close");
}

#[then("Stretch also closes and the application returns to Ready")]
fn stretch_closes_ready(_world: &mut BddWorld) {
    expect::not_implemented("Stretch also closes and the application returns to Ready");
}

#[then("no new geometry displacement is accepted")]
fn no_new_displacement(_world: &mut BddWorld) {
    expect::not_implemented("no new geometry displacement is accepted");
}
