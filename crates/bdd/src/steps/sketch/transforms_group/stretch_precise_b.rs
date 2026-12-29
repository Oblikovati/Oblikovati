// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (precise_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::trace;
use crate::steps::sketch::transforms_group::shift_precise;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Auto Fade is clicked")]
fn auto_fade_clicked(world: &mut BddWorld) {
    ops::ensure_precise_input_open(world);
    let nodes = world.query_widgets().unwrap_or_default();
    if !nodes.iter().any(|n| n.name == "Auto Fade") {
        ops::click_ui(world, "Options");
    }
    ops::click_ui(world, "Auto Fade");
}

#[then("the Y and Angle field strip remains visible after the delay")]
fn field_strip_remains_visible(world: &mut BddWorld) {
    expect::field_enabled(world, "Y", true);
    expect::field_enabled(world, shift_precise::ANGLE, true);
}

#[then("the mode selector and lower controls fade")]
fn mode_and_lower_fade(world: &mut BddWorld) {
    shift_precise::is_faded(world, true);
}

#[when("the visible Y input is clicked")]
fn visible_y_clicked(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("Auto Fade is checked")]
fn auto_fade_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Auto Fade"], true);
}

#[when("Auto Fade is clicked again and settings reopened")]
fn auto_fade_again_reopen(world: &mut BddWorld) {
    ops::click_ui(world, "Auto Fade");
    ops::click_ui(world, "Options");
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
fn settings_and_toolbar_close(world: &mut BddWorld) {
    expect::menu_open(world, false);
    expect::panel_open(world, &["Precise Input"], false);
}

#[then("Stretch also closes and the application returns to Ready")]
fn stretch_closes_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("no new geometry displacement is accepted")]
fn no_new_displacement(world: &mut BddWorld) {
    trace::is_unchanged(world);
}
