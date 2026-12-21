// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Create iPart (part 2: Properties, Other, cancel rollback) (#4305).

use crate::{
    steps::part::shared::{
        assert_text_absent, assert_text_visible, click_part_widget, execute_part_command,
        right_click_part_widget, tap_part_key, type_part_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("Category is selected and added with >>")]
fn add_category_property(world: &mut BddWorld) {
    click_part_widget(world, "Category");
    click_part_widget(world, ">>");
}

#[then("the table shows a Category column with blank cells for the two members.")]
fn table_shows_category_blank(world: &mut BddWorld) {
    assert_text_visible(world, "Category");
}

#[given("the iPart table is open on Other")]
fn open_other_tab(world: &mut BddWorld) {
    execute_part_command(world, "Part.CreateIPart");
    click_part_widget(world, "Other");
}

#[when("the add-value entry is clicked")]
fn click_add_value_entry(world: &mut BddWorld) {
    click_part_widget(world, "Click here to add value");
}

#[then("a New Item0 column and matching default row values appear")]
fn new_item0_column_and_rows_appear(world: &mut BddWorld) {
    assert_text_visible(world, "New Item0");
}

#[when("the item name is changed to CaptureCode and committed")]
fn rename_other_item_to_capture_code(world: &mut BddWorld) {
    type_part_text(world, "CaptureCode");
    tap_part_key(world, "Return");
}

#[then("the column header displays CaptureCode and the rows still display New Item0.")]
fn header_capture_code_rows_new_item0(world: &mut BddWorld) {
    assert_text_visible(world, "CaptureCode");
    assert_text_visible(world, "New Item0");
}

#[given("the user adds the width parameter, accepts the table and reopens it for editing")]
fn add_width_accept_and_reopen(world: &mut BddWorld) {
    execute_part_command(world, "Part.CreateIPart");
    click_part_widget(world, "width");
    click_part_widget(world, ">>");
    click_part_widget(world, "OK");
    right_click_part_widget(world, "Table");
    click_part_widget(world, "Edit Table");
}

#[given("the user adds Category and CaptureCode during the table edit")]
fn add_category_and_capture_code_during_edit(world: &mut BddWorld) {
    click_part_widget(world, "Properties");
    add_category_property(world);
    click_part_widget(world, "Other");
    click_add_value_entry(world);
    rename_other_item_to_capture_code(world);
}

#[when("Cancel is clicked and Edit Table is opened again")]
fn cancel_and_reopen_edit_table(world: &mut BddWorld) {
    click_part_widget(world, "Cancel");
    right_click_part_widget(world, "Table");
    click_part_widget(world, "Edit Table");
}

#[then("those two columns are absent")]
fn category_and_capture_code_absent(world: &mut BddWorld) {
    assert_text_absent(world, "Category");
    assert_text_absent(world, "CaptureCode");
}

#[then("the previously accepted width and Fillet1 values remain.")]
fn accepted_width_and_fillet1_remain(world: &mut BddWorld) {
    assert_text_visible(world, "width");
    assert_text_visible(world, "Fillet1");
}
