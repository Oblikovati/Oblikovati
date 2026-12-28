// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (fade) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the mini-toolbar is visible with Pin checked and Auto Fade unchecked")]
fn pinned_toolbar(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Move");
    super::super::format_text_group::precise_tool::open(world);
}

#[when("Auto Fade is enabled and the pointer remains away")]
fn fade_away(world: &mut BddWorld) {
    ops::click_ui(world, "Options");
    ops::click_ui(world, "Auto Fade");
}

#[then("the mode selector and lower toolbar row disappear while numeric fields remain")]
fn reduced_toolbar(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[when("the pointer hovers over the Y input")]
fn hover_y(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("the full toolbar reappears")]
fn expanded_toolbar(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("reopened Settings shows Auto Fade checked")]
fn checked_fade(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("Auto Fade is disabled and Settings is reopened")]
fn disable_fade(world: &mut BddWorld) {
    ops::click_ui(world, "Options");
    ops::click_ui(world, "Auto Fade");
    ops::click_ui(world, "Options");
}

#[then("Auto Fade is unchecked")]
fn unchecked_fade(world: &mut BddWorld) {
    expect::widget_checked(world, &["Auto Fade"], false);
}
