// SPDX-License-Identifier: GPL-2.0-only
//! Auto Fade and the pin of the coordinate window of Move (move-21, move-22) (#4306, #4430).

use super::shift_precise::{self, FADE, PIN};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the mini-toolbar is visible with Pin checked and Auto Fade unchecked")]
fn pinned_toolbar(world: &mut BddWorld) {
    shift_precise::row_is(world, PIN, true);
    shift_precise::row_is(world, FADE, false);
    shift_precise::close_settings(world);
}

#[when("Auto Fade is enabled and the pointer remains away")]
fn fade_away(world: &mut BddWorld) {
    shift_precise::fade_out(world);
}

#[then("the mode selector and lower toolbar row disappear while numeric fields remain")]
fn reduced_toolbar(world: &mut BddWorld) {
    shift_precise::is_faded(world, true);
}

#[when("the pointer hovers over the Y input")]
fn hover_y(world: &mut BddWorld) {
    world.hover_widget("Y").expect("move the pointer to Y");
}

#[then("the full toolbar reappears")]
fn expanded_toolbar(world: &mut BddWorld) {
    shift_precise::is_faded(world, false);
}

#[then("reopened Settings shows Auto Fade checked")]
fn checked_fade(world: &mut BddWorld) {
    shift_precise::row_is(world, FADE, true);
}

#[when("Auto Fade is disabled and Settings is reopened")]
fn disable_fade(world: &mut BddWorld) {
    shift_precise::set_row(world, FADE, false);
    shift_precise::open_settings(world);
}

#[then("Auto Fade is unchecked")]
fn unchecked_fade(world: &mut BddWorld) {
    expect::widget_checked(world, &[FADE], false);
}

#[given("Pin Mini-Toolbar Position is unchecked")]
#[then("Pin Mini-Toolbar Position is unchecked")]
fn pin_unchecked(world: &mut BddWorld) {
    shift_precise::row_is(world, PIN, false);
}

#[when("Pin Mini-Toolbar Position is clicked and Settings is reopened")]
#[when("Pin is later clicked again and Settings is reopened")]
fn toggle_pin(world: &mut BddWorld) {
    shift_precise::open_settings(world);
    shift_precise::click_row(world, PIN);
    shift_precise::open_settings(world);
}

#[then("Pin Mini-Toolbar Position is checked")]
fn pin_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &[PIN], true);
}
