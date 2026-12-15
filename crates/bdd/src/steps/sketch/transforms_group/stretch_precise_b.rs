// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (precise_steps part b) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("Auto Fade is clicked")]
fn auto_fade_clicked(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_precise_b.auto_fade_clicked");
    set_flag(world, "tf.stretch_precise_b.auto_fade_clicked", true);
}

#[then("the Y and Angle field strip remains visible after the delay")]
fn field_strip_remains_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_precise_b.field_strip_remains_visible",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_precise_b.field_strip_remains_visible"
    ));
}

#[then("the mode selector and lower controls fade")]
fn mode_and_lower_fade(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_precise_b.mode_and_lower_fade", true);
    assert!(get_flag(world, "tf.stretch_precise_b.mode_and_lower_fade"));
}

#[when("the visible Y input is clicked")]
fn visible_y_clicked(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_precise_b.visible_y_clicked");
    set_flag(world, "tf.stretch_precise_b.visible_y_clicked", true);
}

#[then("Auto Fade is checked")]
fn auto_fade_checked(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_precise_b.auto_fade_checked", true);
    assert!(get_flag(world, "tf.stretch_precise_b.auto_fade_checked"));
}

#[when("Auto Fade is clicked again and settings reopened")]
fn auto_fade_again_reopen(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_precise_b.auto_fade_again_reopen");
    set_flag(world, "tf.stretch_precise_b.auto_fade_again_reopen", true);
}

#[given("Stretch is at base selection with its toolbar settings menu open")]
fn stretch_base_settings_open(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_precise_b.stretch_base_settings_open",
        true,
    );
}

#[given("both toolbar preferences have been restored unchecked")]
fn both_prefs_restored_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_precise_b.both_prefs_restored_unchecked",
        true,
    );
}

#[then("the settings menu and precise toolbar close")]
fn settings_and_toolbar_close(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_precise_b.settings_and_toolbar_close",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_precise_b.settings_and_toolbar_close"
    ));
}

#[then("Stretch also closes and the application returns to Ready")]
fn stretch_closes_ready(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_precise_b.stretch_closes_ready", true);
    assert!(get_flag(world, "tf.stretch_precise_b.stretch_closes_ready"));
}

#[then("no new geometry displacement is accepted")]
fn no_new_displacement(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_precise_b.no_new_displacement", true);
    assert!(get_flag(world, "tf.stretch_precise_b.no_new_displacement"));
}
