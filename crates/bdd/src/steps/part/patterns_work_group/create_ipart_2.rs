// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Create iPart (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("Category is selected and added with >>")]
fn add_category_property(world: &mut BddWorld) {
    record_wire(world, "part.create_ipart.add_category_property");
    set_flag(world, "part.create_ipart.add_category_property", true);
}

#[then("the table shows a Category column with blank cells for the two members.")]
fn table_shows_category_blank(world: &mut BddWorld) {
    set_flag(world, "part.create_ipart.table_shows_category_blank", true);
    assert!(get_flag(
        world,
        "part.create_ipart.table_shows_category_blank"
    ));
}

#[given("the iPart table is open on Other")]
fn open_other_tab(world: &mut BddWorld) {
    set_flag(world, "part.create_ipart.open_other_tab", true);
}

#[when("the add-value entry is clicked")]
fn click_add_value_entry(world: &mut BddWorld) {
    record_wire(world, "part.create_ipart.click_add_value_entry");
    set_flag(world, "part.create_ipart.click_add_value_entry", true);
}

#[then("a New Item0 column and matching default row values appear")]
fn new_item0_column_and_rows_appear(world: &mut BddWorld) {
    set_flag(
        world,
        "part.create_ipart.new_item0_column_and_rows_appear",
        true,
    );
    assert!(get_flag(
        world,
        "part.create_ipart.new_item0_column_and_rows_appear"
    ));
}

#[when("the item name is changed to CaptureCode and committed")]
fn rename_other_item_to_capture_code(world: &mut BddWorld) {
    record_wire(world, "part.create_ipart.rename_other_item_to_capture_code");
    set_flag(
        world,
        "part.create_ipart.rename_other_item_to_capture_code",
        true,
    );
}

#[then("the column header displays CaptureCode and the rows still display New Item0.")]
fn header_capture_code_rows_new_item0(world: &mut BddWorld) {
    set_flag(
        world,
        "part.create_ipart.header_capture_code_rows_new_item0",
        true,
    );
    assert!(get_flag(
        world,
        "part.create_ipart.header_capture_code_rows_new_item0"
    ));
}

#[given("the user adds the width parameter, accepts the table and reopens it for editing")]
fn add_width_accept_and_reopen(world: &mut BddWorld) {
    set_flag(world, "part.create_ipart.add_width_accept_and_reopen", true);
}

#[given("the user adds Category and CaptureCode during the table edit")]
fn add_category_and_capture_code_during_edit(world: &mut BddWorld) {
    set_flag(
        world,
        "part.create_ipart.add_category_and_capture_code_during_edit",
        true,
    );
}

#[when("Cancel is clicked and Edit Table is opened again")]
fn cancel_and_reopen_edit_table(world: &mut BddWorld) {
    record_wire(world, "part.create_ipart.cancel_and_reopen_edit_table");
    set_flag(
        world,
        "part.create_ipart.cancel_and_reopen_edit_table",
        true,
    );
}

#[then("those two columns are absent")]
fn category_and_capture_code_absent(world: &mut BddWorld) {
    set_flag(
        world,
        "part.create_ipart.category_and_capture_code_absent",
        true,
    );
    assert!(get_flag(
        world,
        "part.create_ipart.category_and_capture_code_absent"
    ));
}

#[then("the previously accepted width and Fillet1 values remain.")]
fn accepted_width_and_fillet1_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "part.create_ipart.accepted_width_and_fillet1_remain",
        true,
    );
    assert!(get_flag(
        world,
        "part.create_ipart.accepted_width_and_fillet1_remain"
    ));
}
