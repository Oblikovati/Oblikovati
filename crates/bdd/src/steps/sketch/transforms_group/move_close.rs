// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (close) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the precise toolbar is visible in Move Base Point mode")]
fn precise_move(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user opens its right menu")]
fn open_menu(world: &mut BddWorld) {
    ops::click_ui(world, "Options");
}

#[then("Pin Mini-Toolbar Position, Auto Fade and closes are listed")]
fn menu_items(world: &mut BddWorld) {
    expect::text_shown(world, &["Pin Mini-Toolbar Position", "Auto Fade", "Close"]);
}

#[then("the toolbar and triad disappear while Move remains open")]
fn toolbar_hidden(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[then("Precise Input remains checked")]
fn option_remains_enabled(world: &mut BddWorld) {
    expect::widget_checked(world, &["Precise Input"], true);
}

#[then("Move closes without accepting placement")]
fn no_placement(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}
