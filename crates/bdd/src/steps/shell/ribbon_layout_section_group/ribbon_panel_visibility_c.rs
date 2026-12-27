// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part C (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the user clicks the ribbon panel selector")]
#[when("the user clicks the ribbon panel selector again")]
#[when("the user clicks the direct panel visibility selector")]
#[when("I click the direct panel selector")]
fn panel_selector_open_selector(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the 3D Model panel visibility list opens")]
fn panel_selector_model_panel_list_open(_world: &mut BddWorld) {
    expect::not_implemented("the 3D Model panel visibility list opens");
}

#[when("I select Parameters in the panel list")]
fn panel_selector_toggle_selector_parameter(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user presses Escape again")]
fn panel_selector_escape_selector(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}
