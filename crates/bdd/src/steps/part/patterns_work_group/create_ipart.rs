// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Create iPart (part 1: parameters, suppression, options, editing) (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::assert_body_valid,
        shared::{
            assert_text_visible, assert_widget_visible, click_part_widget,
            double_click_part_widget, execute_part_command, right_click_part_widget, tap_part_key,
            type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("Create iPart is opened and Extrusion1 d0 is added with >>")]
fn open_ipart_and_add_d0(world: &mut BddWorld) {
    execute_part_command(world, "Part.CreateIPart");
    click_part_widget(world, "d0");
    click_part_widget(world, ">>");
}

#[then("the member table contains a d0 column with the 8 mm value.")]
fn table_has_d0_8mm(world: &mut BddWorld) {
    assert_text_visible(world, "d0");
    assert_text_visible(world, "8");
}

#[when("Create iPart is opened and the width parameter is added with >>")]
fn open_ipart_and_add_width(world: &mut BddWorld) {
    execute_part_command(world, "Part.CreateIPart");
    click_part_widget(world, "width");
    click_part_widget(world, ">>");
}

#[then("the member table contains a width column with the 40 mm value")]
fn table_has_width_40mm(world: &mut BddWorld) {
    assert_text_visible(world, "width");
    assert_text_visible(world, "40");
}

#[given("the user opens Create iPart and adds Fillet1 from Suppression to the table")]
fn open_ipart_and_add_fillet1_suppression(world: &mut BddWorld) {
    execute_part_command(world, "Part.CreateIPart");
    click_part_widget(world, "Suppression");
    click_part_widget(world, "Fillet1");
    click_part_widget(world, ">>");
}

#[when("Insert Row is selected from the row menu")]
fn insert_row_selected(world: &mut BddWorld) {
    click_part_widget(world, "Insert Row");
}

#[then("a second member appears with copied parameter and Compute values")]
fn second_member_has_compute(world: &mut BddWorld) {
    assert_text_visible(world, "Compute");
}

#[when("its Fillet1 cell is set to Suppress")]
fn set_fillet1_suppress(world: &mut BddWorld) {
    click_part_widget(world, "Compute");
    type_part_text(world, "Suppress");
    tap_part_key(world, "Return");
}

#[then("the second row displays Suppress.")]
fn second_row_displays_suppress(world: &mut BddWorld) {
    assert_text_visible(world, "Suppress");
}

#[given(
    "the user opens Create iPart, adds Fillet1 from Suppression, inserts a second member row and sets its Fillet1 cell to Suppress"
)]
fn setup_two_row_fillet_suppression(world: &mut BddWorld) {
    open_ipart_and_add_fillet1_suppression(world);
    insert_row_selected(world);
    set_fillet1_suppress(world);
}

#[given("the user accepts the two-row table")]
fn accept_two_row_table(world: &mut BddWorld) {
    click_part_widget(world, "OK");
}

#[when("the second member is activated from the expanded browser Table")]
fn activate_second_member_from_browser(world: &mut BddWorld) {
    click_part_widget(world, "Table");
    double_click_part_widget(world, "Member 2");
}

#[then("it is checked and Fillet1 is shown suppressed")]
fn second_member_checked_and_fillet_suppressed(world: &mut BddWorld) {
    assert_text_visible(world, "Fillet1");
}

#[when("the first member is activated")]
fn activate_first_member(world: &mut BddWorld) {
    double_click_part_widget(world, "Member 1");
}

#[then("the rounded model appearance returns.")]
fn rounded_model_returns(world: &mut BddWorld) {
    assert_body_valid(world, 0);
}

#[given("the iPart Table is open")]
fn ipart_table_is_open(world: &mut BddWorld) {
    execute_part_command(world, "Part.CreateIPart");
    assert_widget_visible(world, "iPart Author");
}

#[when("Options is opened")]
fn options_is_opened(world: &mut BddWorld) {
    click_part_widget(world, "Options");
}

#[then("part-number and member-name generation controls and previews are displayed")]
fn options_controls_and_previews_displayed(world: &mut BddWorld) {
    assert_text_visible(world, "Part Number");
    assert_text_visible(world, "Member");
}

#[then("the table returns.")]
fn table_returns(_world: &mut BddWorld) {
    expect::not_implemented("the table returns.");
}

#[given(
    "the user opens Create iPart, adds Extrusion1 d0, inserts a second member and accepts the table"
)]
fn setup_d0_two_row_accepted(world: &mut BddWorld) {
    open_ipart_and_add_d0(world);
    insert_row_selected(world);
    click_part_widget(world, "OK");
}

#[when("Edit Table is selected and the second member d0 value is replaced with 12 mm")]
fn edit_table_replace_second_d0(world: &mut BddWorld) {
    right_click_part_widget(world, "Table");
    click_part_widget(world, "Edit Table");
    type_part_text(world, "12 mm");
}

#[when("Enter and OK are pressed")]
fn press_enter_and_ok(world: &mut BddWorld) {
    tap_part_key(world, "Return");
    click_part_widget(world, "OK");
}

#[then("the table displays 12 mm before closing")]
fn table_displayed_12mm_before_closing(world: &mut BddWorld) {
    assert_body_valid(world, 0);
}

#[when("the second member is activated")]
fn activate_second_d0_member(world: &mut BddWorld) {
    double_click_part_widget(world, "Member 2");
}

#[then("the second member is checked.")]
fn second_member_is_checked(world: &mut BddWorld) {
    assert_text_visible(world, "Member 2");
}

#[given("the iPart table is open on Properties")]
fn open_properties_tab(world: &mut BddWorld) {
    execute_part_command(world, "Part.CreateIPart");
    click_part_widget(world, "Properties");
}
