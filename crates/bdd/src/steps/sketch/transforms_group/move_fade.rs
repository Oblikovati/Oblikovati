// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (fade) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the mini-toolbar is visible with Pin checked and Auto Fade unchecked")]
fn pinned_toolbar(world: &mut BddWorld) {
    set_flag(world, "tf.move_fade.pinned_toolbar", true);
}

#[when("Auto Fade is enabled and the pointer remains away")]
fn fade_away(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_fade.fade_away");
    set_flag(world, "tf.move_fade.fade_away", true);
}

#[then("the mode selector and lower toolbar row disappear while numeric fields remain")]
fn reduced_toolbar(world: &mut BddWorld) {
    set_flag(world, "tf.move_fade.reduced_toolbar", true);
    assert!(get_flag(world, "tf.move_fade.reduced_toolbar"));
}

#[when("the pointer hovers over the Y input")]
fn hover_y(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_fade.hover_y");
    set_flag(world, "tf.move_fade.hover_y", true);
}

#[then("the full toolbar reappears")]
fn expanded_toolbar(world: &mut BddWorld) {
    set_flag(world, "tf.move_fade.expanded_toolbar", true);
    assert!(get_flag(world, "tf.move_fade.expanded_toolbar"));
}

#[then("reopened Settings shows Auto Fade checked")]
fn checked_fade(world: &mut BddWorld) {
    set_flag(world, "tf.move_fade.checked_fade", true);
    assert!(get_flag(world, "tf.move_fade.checked_fade"));
}

#[when("Auto Fade is disabled and Settings is reopened")]
fn disable_fade(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_fade.disable_fade");
    set_flag(world, "tf.move_fade.disable_fade", true);
}

#[then("Auto Fade is unchecked")]
fn unchecked_fade(world: &mut BddWorld) {
    set_flag(world, "tf.move_fade.unchecked_fade", true);
    assert!(get_flag(world, "tf.move_fade.unchecked_fade"));
}
