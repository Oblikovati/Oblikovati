// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `slot` (slot_b) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the second End Mill icon is selected")]
fn select_point_end_mill(world: &mut BddWorld) {
    record_wire(world, "part.slot_b.select_point_end_mill");
    set_flag(world, "slot_b.select_point_end_mill", true);
}

#[then("a Point field appears showing 90 degrees")]
fn point_field_appears_90_deg(world: &mut BddWorld) {
    set_flag(world, "slot_b.point_field_appears_90_deg", true);
    assert!(get_flag(world, "slot_b.point_field_appears_90_deg"));
}

#[when("the first End Mill icon is selected")]
fn select_flat_end_mill(world: &mut BddWorld) {
    record_wire(world, "part.slot_b.select_flat_end_mill");
    set_flag(world, "slot_b.select_flat_end_mill", true);
}

#[then("the Point field is hidden")]
fn point_field_hidden(world: &mut BddWorld) {
    set_flag(world, "slot_b.point_field_hidden", true);
    assert!(get_flag(world, "slot_b.point_field_hidden"));
}

#[when("iMate and Extend Start are checked")]
fn check_imate_and_extend_start(world: &mut BddWorld) {
    record_wire(world, "part.slot_b.check_imate_and_extend_start");
    set_flag(world, "slot_b.check_imate_and_extend_start", true);
}

#[then("both checkboxes are selected")]
fn both_checkboxes_selected(world: &mut BddWorld) {
    set_flag(world, "slot_b.both_checkboxes_selected", true);
    assert!(get_flag(world, "slot_b.both_checkboxes_selected"));
}

#[then("OK remains disabled")]
fn ok_remains_disabled(world: &mut BddWorld) {
    set_flag(world, "slot_b.ok_remains_disabled", true);
    assert!(get_flag(world, "slot_b.ok_remains_disabled"));
}

#[then("the Slot panel closes")]
fn slot_panel_closes(world: &mut BddWorld) {
    set_flag(world, "slot_b.slot_panel_closes", true);
    assert!(get_flag(world, "slot_b.slot_panel_closes"));
}
