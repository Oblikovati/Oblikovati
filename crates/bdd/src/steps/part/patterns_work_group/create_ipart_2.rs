// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Create iPart (part 2: Properties, Other, cancel rollback) (#4305).

use super::{
    create_ipart::{accept_table, choose_option, edit_table},
    ipart_table::{wait_for_column, wait_for_no_column},
};
use crate::{
    steps::part::shared::{click_part_widget, replace_part_field_text, tap_part_key},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("Category is selected and added with >>")]
fn add_category_property(world: &mut BddWorld) {
    choose_option(world, "Category");
    click_part_widget(world, ">>");
}

#[then("the table shows a Category column with blank cells for the two members.")]
fn table_shows_category_blank(world: &mut BddWorld) {
    wait_for_column(world, "Category", &["", ""]);
}

#[given("the iPart table is open on Other")]
fn open_other_tab(world: &mut BddWorld) {
    choose_option(world, "Other");
}

#[when("the add-value entry is clicked")]
fn click_add_value_entry(world: &mut BddWorld) {
    click_part_widget(world, "Click here to add value");
}

#[then("a New Item0 column and matching default row values appear")]
fn new_item0_column_and_rows_appear(world: &mut BddWorld) {
    wait_for_column(world, "New Item0", &["New Item0", "New Item0"]);
}

#[when("the item name is changed to CaptureCode and committed")]
fn rename_other_item_to_capture_code(world: &mut BddWorld) {
    replace_part_field_text(world, "Item Name", "CaptureCode");
    tap_part_key(world, "Return");
}

#[then("the column header displays CaptureCode and the rows still display New Item0.")]
fn header_capture_code_rows_new_item0(world: &mut BddWorld) {
    wait_for_column(world, "CaptureCode", &["New Item0", "New Item0"]);
}

#[given("the user adds the width parameter, accepts the table and reopens it for editing")]
fn add_width_accept_and_reopen(world: &mut BddWorld) {
    choose_option(world, "Parameters");
    choose_option(world, "width");
    click_part_widget(world, ">>");
    accept_table(world);
    edit_table(world);
}

#[given("the user adds Category and CaptureCode during the table edit")]
fn add_category_and_capture_code_during_edit(world: &mut BddWorld) {
    choose_option(world, "Properties");
    add_category_property(world);
    choose_option(world, "Other");
    click_add_value_entry(world);
    rename_other_item_to_capture_code(world);
}

#[when("Cancel is clicked and Edit Table is opened again")]
fn cancel_and_reopen_edit_table(world: &mut BddWorld) {
    click_part_widget(world, "Cancel");
    edit_table(world);
}

#[then("those two columns are absent")]
fn category_and_capture_code_absent(world: &mut BddWorld) {
    wait_for_no_column(world, "Category");
    wait_for_no_column(world, "CaptureCode");
}

#[then("the previously accepted width and Fillet1 values remain.")]
fn accepted_width_and_fillet1_remain(world: &mut BddWorld) {
    wait_for_column(world, "width", &["40 mm", "40 mm"]);
    wait_for_column(world, "Fillet1", &["Compute", "Suppress"]);
}
