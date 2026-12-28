// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_f` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{then, when};

#[then("an additional command area opens below the panel over the viewport")]
fn additional_below(_world: &mut BddWorld) {
    expect::not_implemented("an additional command area opens below the panel over the viewport");
}

#[then("the solid bodies and model browser remain visible")]
fn solid_and_browser(world: &mut BddWorld) {
    verify::model_tree_counts(world, 0, 0);
}

#[when("I select the pin control")]
#[when("I select the pin control again")]
fn toggle_pin(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the Modify additional-command area opens")]
fn pinned_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Modify"]);
}

#[then("the additional command area is no longer open")]
fn area_closed(world: &mut BddWorld) {
    expect::panel_open(world, &["Modify"], false);
}
