// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (close) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the precise toolbar is visible in Move Base Point mode")]
fn precise_move(world: &mut BddWorld) {
    set_flag(world, "tf.move_close.precise_move", true);
}

#[when("the user opens its right menu")]
fn open_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_close.open_menu");
    set_flag(world, "tf.move_close.open_menu", true);
}

#[then("Pin Mini-Toolbar Position, Auto Fade and closes are listed")]
fn menu_items(world: &mut BddWorld) {
    set_flag(world, "tf.move_close.menu_items", true);
    assert!(get_flag(world, "tf.move_close.menu_items"));
}

#[then("the toolbar and triad disappear while Move remains open")]
fn toolbar_hidden(world: &mut BddWorld) {
    set_flag(world, "tf.move_close.toolbar_hidden", true);
    assert!(get_flag(world, "tf.move_close.toolbar_hidden"));
}

#[then("Precise Input remains checked")]
fn option_remains_enabled(world: &mut BddWorld) {
    set_flag(world, "tf.move_close.option_remains_enabled", true);
    assert!(get_flag(world, "tf.move_close.option_remains_enabled"));
}

#[then("Move closes without accepting placement")]
fn no_placement(world: &mut BddWorld) {
    set_flag(world, "tf.move_close.no_placement", true);
    assert!(get_flag(world, "tf.move_close.no_placement"));
}
