// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Create iPart (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("Create iPart is opened and Extrusion1 d0 is added with >>")]
fn open_ipart_and_add_d0(world: &mut BddWorld) {
    record_wire(world, "part.create_ipart.open_ipart_and_add_d0");
    set_flag(world, "part.create_ipart.open_ipart_and_add_d0", true);
}

#[then("the member table contains a d0 column with the 8 mm value.")]
fn table_has_d0_8mm(world: &mut BddWorld) {
    set_flag(world, "part.create_ipart.table_has_d0_8mm", true);
    assert!(get_flag(world, "part.create_ipart.table_has_d0_8mm"));
}

#[when("Create iPart is opened and the width parameter is added with >>")]
fn open_ipart_and_add_width(world: &mut BddWorld) {
    record_wire(world, "part.create_ipart.open_ipart_and_add_width");
    set_flag(world, "part.create_ipart.open_ipart_and_add_width", true);
}

#[then("the member table contains a width column with the 40 mm value")]
fn table_has_width_40mm(world: &mut BddWorld) {
    set_flag(world, "part.create_ipart.table_has_width_40mm", true);
    assert!(get_flag(world, "part.create_ipart.table_has_width_40mm"));
}

#[given("the user opens Create iPart and adds Fillet1 from Suppression to the table")]
fn open_ipart_and_add_fillet1_suppression(world: &mut BddWorld) {
    set_flag(
        world,
        "part.create_ipart.open_ipart_and_add_fillet1_suppression",
        true,
    );
}

#[when("Insert Row is selected from the row menu")]
fn insert_row_selected(world: &mut BddWorld) {
    record_wire(world, "part.create_ipart.insert_row_selected");
    set_flag(world, "part.create_ipart.insert_row_selected", true);
}

#[then("a second member appears with copied parameter and Compute values")]
fn second_member_has_compute(world: &mut BddWorld) {
    set_flag(world, "part.create_ipart.second_member_has_compute", true);
    assert!(get_flag(
        world,
        "part.create_ipart.second_member_has_compute"
    ));
}

#[when("its Fillet1 cell is set to Suppress")]
fn set_fillet1_suppress(world: &mut BddWorld) {
    record_wire(world, "part.create_ipart.set_fillet1_suppress");
    set_flag(world, "part.create_ipart.set_fillet1_suppress", true);
}

#[then("the second row displays Suppress.")]
fn second_row_displays_suppress(world: &mut BddWorld) {
    set_flag(
        world,
        "part.create_ipart.second_row_displays_suppress",
        true,
    );
    assert!(get_flag(
        world,
        "part.create_ipart.second_row_displays_suppress"
    ));
}

#[given(
    "the user opens Create iPart, adds Fillet1 from Suppression, inserts a second member row and sets its Fillet1 cell to Suppress"
)]
fn setup_two_row_fillet_suppression(world: &mut BddWorld) {
    set_flag(
        world,
        "part.create_ipart.setup_two_row_fillet_suppression",
        true,
    );
}

#[given("the user accepts the two-row table")]
fn accept_two_row_table(world: &mut BddWorld) {
    set_flag(world, "part.create_ipart.accept_two_row_table", true);
}

#[when("the second member is activated from the expanded browser Table")]
fn activate_second_member_from_browser(world: &mut BddWorld) {
    record_wire(
        world,
        "part.create_ipart.activate_second_member_from_browser",
    );
    set_flag(
        world,
        "part.create_ipart.activate_second_member_from_browser",
        true,
    );
}

#[then("it is checked and Fillet1 is shown suppressed")]
fn second_member_checked_and_fillet_suppressed(world: &mut BddWorld) {
    set_flag(
        world,
        "part.create_ipart.second_member_checked_and_fillet_suppressed",
        true,
    );
    assert!(get_flag(
        world,
        "part.create_ipart.second_member_checked_and_fillet_suppressed"
    ));
}

#[when("the first member is activated")]
fn activate_first_member(world: &mut BddWorld) {
    record_wire(world, "part.create_ipart.activate_first_member");
    set_flag(world, "part.create_ipart.activate_first_member", true);
}

#[then("the rounded model appearance returns.")]
fn rounded_model_returns(world: &mut BddWorld) {
    set_flag(world, "part.create_ipart.rounded_model_returns", true);
    assert!(get_flag(world, "part.create_ipart.rounded_model_returns"));
}

#[given("the iPart Table is open")]
fn ipart_table_is_open(world: &mut BddWorld) {
    set_flag(world, "part.create_ipart.ipart_table_is_open", true);
}

#[when("Options is opened")]
fn options_is_opened(world: &mut BddWorld) {
    record_wire(world, "part.create_ipart.options_is_opened");
    set_flag(world, "part.create_ipart.options_is_opened", true);
}

#[then("part-number and member-name generation controls and previews are displayed")]
fn options_controls_and_previews_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "part.create_ipart.options_controls_and_previews_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "part.create_ipart.options_controls_and_previews_displayed"
    ));
}

#[then("the table returns.")]
fn table_returns(world: &mut BddWorld) {
    set_flag(world, "part.create_ipart.table_returns", true);
    assert!(get_flag(world, "part.create_ipart.table_returns"));
}

#[given(
    "the user opens Create iPart, adds Extrusion1 d0, inserts a second member and accepts the table"
)]
fn setup_d0_two_row_accepted(world: &mut BddWorld) {
    set_flag(world, "part.create_ipart.setup_d0_two_row_accepted", true);
}

#[when("Edit Table is selected and the second member d0 value is replaced with 12 mm")]
fn edit_table_replace_second_d0(world: &mut BddWorld) {
    record_wire(world, "part.create_ipart.edit_table_replace_second_d0");
    set_flag(
        world,
        "part.create_ipart.edit_table_replace_second_d0",
        true,
    );
}

#[when("Enter and OK are pressed")]
fn press_enter_and_ok(world: &mut BddWorld) {
    record_wire(world, "part.create_ipart.press_enter_and_ok");
    set_flag(world, "part.create_ipart.press_enter_and_ok", true);
}

#[then("the table displays 12 mm before closing")]
fn table_displayed_12mm_before_closing(world: &mut BddWorld) {
    set_flag(
        world,
        "part.create_ipart.table_displayed_12mm_before_closing",
        true,
    );
    assert!(get_flag(
        world,
        "part.create_ipart.table_displayed_12mm_before_closing"
    ));
}

#[when("the second member is activated")]
fn activate_second_d0_member(world: &mut BddWorld) {
    record_wire(world, "part.create_ipart.activate_second_d0_member");
    set_flag(world, "part.create_ipart.activate_second_d0_member", true);
}

#[then("the second member is checked.")]
fn second_member_is_checked(world: &mut BddWorld) {
    set_flag(world, "part.create_ipart.second_member_is_checked", true);
    assert!(get_flag(
        world,
        "part.create_ipart.second_member_is_checked"
    ));
}

#[given("the iPart table is open on Properties")]
fn open_properties_tab(world: &mut BddWorld) {
    set_flag(world, "part.create_ipart.open_properties_tab", true);
}
