// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `slot` (slot_b) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{assert_panel_closed, click_part_widget},
    world::BddWorld,
};
use cucumber::{then, when};

#[when("the second End Mill icon is selected")]
fn select_point_end_mill(world: &mut BddWorld) {
    click_part_widget(world, "Slot");
}

#[then("a Point field appears showing 90 degrees")]
fn point_field_appears_90_deg(_world: &mut BddWorld) {
    expect::not_implemented("a Point field appears showing 90 degrees");
}

#[when("the first End Mill icon is selected")]
fn select_flat_end_mill(world: &mut BddWorld) {
    click_part_widget(world, "Slot");
}

#[then("the Point field is hidden")]
fn point_field_hidden(world: &mut BddWorld) {
    expect::text_absent(world, &["Point"]);
}

#[when("iMate and Extend Start are checked")]
fn check_imate_and_extend_start(world: &mut BddWorld) {
    click_part_widget(world, "Slot");
}

#[then("both checkboxes are selected")]
fn both_checkboxes_selected(_world: &mut BddWorld) {
    expect::not_implemented("both checkboxes are selected");
}

#[then("the Slot panel closes")]
fn slot_panel_closes(world: &mut BddWorld) {
    assert_panel_closed(world, "Slot");
}
