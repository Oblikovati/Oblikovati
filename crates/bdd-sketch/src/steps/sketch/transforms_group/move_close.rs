// SPDX-License-Identifier: GPL-2.0-only
//! Move steps that close the coordinate window (move-17) (#4306, #4430).

use super::{
    shift_precise,
    shift_tool::{self, MOVE},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the precise toolbar is visible in Move Base Point mode")]
#[given("the precise-input mini-toolbar is visible at Move Base Point stage")]
#[given("the selected ellipse is in precise Base Point mode")]
#[given("the selected ellipse is at the precise Base Point stage")]
#[given("the ellipse is selected in Move with Copy off and Precise Input on")]
fn precise_base_stage(world: &mut BddWorld) {
    shift_tool::move_has(world, super::move_setup::PRECISE);
    expect::panel_open(world, &["Precise Input"], true);
    shift_tool::asks_for_base(world, MOVE);
}

#[when("the user opens its right menu")]
fn open_menu(world: &mut BddWorld) {
    shift_precise::open_settings(world);
}

#[then("Pin Mini-Toolbar Position, Auto Fade and closes are listed")]
fn menu_items(world: &mut BddWorld) {
    expect::text_shown(world, &[shift_precise::PIN, shift_precise::FADE, "Close"]);
}

#[then("the toolbar and triad disappear while Move remains open")]
fn toolbar_hidden(world: &mut BddWorld) {
    shift_precise::is_closed(world);
    expect::panel_open(world, &[MOVE], true);
}

#[then("Precise Input remains checked")]
fn option_remains_enabled(world: &mut BddWorld) {
    expect::widget_checked(world, &["Precise Input"], true);
}

#[then("Move closes without accepting placement")]
#[then("Move and its toolbar close without an accepted endpoint")]
fn no_placement(world: &mut BddWorld) {
    shift_tool::ended_unchanged(world, MOVE);
}
