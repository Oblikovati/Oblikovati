// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `slot` (slot_b) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{panel, shared::assert_panel_closed},
    world::BddWorld,
};
use cucumber::{then, when};

#[when("the second End Mill icon is selected")]
fn select_point_end_mill(world: &mut BddWorld) {
    panel::reveal(world, "Angle");
    panel::press(world, "Angle", "radio button");
}

#[then("a Point field appears showing 90 degrees")]
fn point_field_appears_90_deg(world: &mut BddWorld) {
    expect::text_shown(world, &["Point", "90"]);
}

#[when("the first End Mill icon is selected")]
fn select_flat_end_mill(world: &mut BddWorld) {
    panel::press(world, "Flat", "radio button");
}

#[then("the Point field is hidden")]
fn point_field_hidden(world: &mut BddWorld) {
    expect::text_absent(world, &["Point Angle"]);
}

#[when("iMate and Extend Start are checked")]
fn check_imate_and_extend_start(world: &mut BddWorld) {
    panel::reveal(world, "iMate");
    panel::press(world, "iMate", "check box");
    panel::press(world, "Extend Start", "check box");
}

#[then("both checkboxes are selected")]
fn both_checkboxes_selected(world: &mut BddWorld) {
    expect::widget_checked(world, &["iMate", "Extend Start"], true);
}

#[then("the Slot panel closes")]
fn slot_panel_closes(world: &mut BddWorld) {
    assert_panel_closed(world, "Slot");
}
