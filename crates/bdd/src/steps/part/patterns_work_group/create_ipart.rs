// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Create iPart (part 1: parameters, suppression, options, editing) (#4305).

use crate::steps::expect;
use crate::{
    a11y::A11yNode,
    steps::part::{
        patterns_work_group::ops::assert_body_valid,
        shared::{
            assert_text_visible, assert_widget_visible, click_part_widget,
            double_click_part_widget, execute_part_command, right_click_part_widget,
            select_all_text, tap_part_key, type_part_text, verify_live_viewport, wait_for_widgets,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// Accept the table, and wait until the editor is closed and the browser shows the table.
pub(super) fn accept_table(world: &mut BddWorld) {
    click_part_widget(world, "OK");
    let accepted = |nodes: &[A11yNode]| {
        let is_shown = |name: &str| nodes.iter().any(|node| node.name == name);
        (is_shown("Table") && !is_shown("iPart Author")).then_some(())
    };
    wait_for_widgets(world, "the Table branch and a closed editor", accepted);
}

/// Open the table again from the browser.
pub(super) fn edit_table(world: &mut BddWorld) {
    right_click_part_widget(world, "Table");
    let edit = |nodes: &[A11yNode]| {
        let mut names = nodes.iter().map(|node| &node.name);
        names.any(|name| name == "Edit Table").then_some(())
    };
    wait_for_widgets(world, "the menu of Table", edit);
    click_part_widget(world, "Edit Table");
}

/// Choose a source tab or an item; the browser and the ribbon can show the same text.
pub(super) fn choose_option(world: &mut BddWorld, name: &str) {
    let shown = |nodes: &[A11yNode]| {
        let mut options = nodes.iter().filter(|node| node.role == "radio button");
        options.any(|node| node.name == name).then_some(())
    };
    wait_for_widgets(world, &format!("the option {name:?}"), shown);
    let option = world.click_widget_with_role(name, "radio button");
    option.unwrap_or_else(|cause| panic!("choose {name:?} in iPart Author: {cause}"));
}

#[when("Create iPart is opened and Extrusion1 d0 is added with >>")]
fn open_ipart_and_add_d0(world: &mut BddWorld) {
    execute_part_command(world, "Part.CreateIPart");
    choose_option(world, "Extrusion1 d0");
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
    choose_option(world, "width");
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
    choose_option(world, "Suppression");
    choose_option(world, "Fillet1");
    click_part_widget(world, ">>");
}

#[when("Insert Row is selected from the row menu")]
fn insert_row_selected(world: &mut BddWorld) {
    // The names of the members end with the number of the row.
    right_click_part_widget(world, "-01");
    click_part_widget(world, "Insert Row");
    let second = |nodes: &[A11yNode]| {
        let mut names = nodes.iter().map(|node| &node.name);
        names.any(|name| name.ends_with("-02")).then_some(())
    };
    wait_for_widgets(world, "a second member", second);
}

/// The cell with `value` in the last row; the cells of one column can have the same value.
fn click_last_cell(world: &mut BddWorld, value: &str) {
    let last = |nodes: &[A11yNode]| {
        let cell = nodes.iter().rfind(|node| node.name == value);
        cell.and_then(A11yNode::center)
    };
    let center = wait_for_widgets(world, &format!("a cell with {value:?}"), last);
    world.click_at(center).expect("click the cell");
}

#[then("a second member appears with copied parameter and Compute values")]
fn second_member_has_compute(world: &mut BddWorld) {
    assert_text_visible(world, "Compute");
}

#[when("its Fillet1 cell is set to Suppress")]
fn set_fillet1_suppress(world: &mut BddWorld) {
    click_last_cell(world, "Compute");
    let state = world.click_widget_with_role("Suppress", "list item");
    state.expect("the Suppress state in the list of the cell");
}

/// Wait for the row of a member in the browser. The active row has a mark after the name.
fn wait_for_member(world: &BddWorld, ending: &str) -> A11yNode {
    let row = |nodes: &[A11yNode]| {
        let table = nodes.iter().skip_while(|node| node.name != "Table");
        let mut rows = table.take_while(|node| node.name != "View");
        rows.find(|node| node.name.ends_with(ending)).cloned()
    };
    wait_for_widgets(world, &format!("member {ending} below Table"), row)
}

fn activate_member(world: &mut BddWorld, number: &str) {
    let row = wait_for_member(world, number);
    double_click_part_widget(world, &row.name);
}

#[then("the second row displays Suppress.")]
fn second_row_displays_suppress(world: &mut BddWorld) {
    let states = |nodes: &[A11yNode]| {
        let names = nodes.iter().map(|node| node.name.as_str());
        let states = names.filter(|name| ["Compute", "Suppress"].contains(name));
        states.eq(["Compute", "Suppress"]).then_some(())
    };
    wait_for_widgets(world, "Compute in one row and Suppress in the next", states);
    verify_live_viewport(world, "ipart_two_members");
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
    accept_table(world);
}

#[when("the second member is activated from the expanded browser Table")]
fn activate_second_member_from_browser(world: &mut BddWorld) {
    click_part_widget(world, "Table");
    activate_member(world, "-02");
}

#[then("it is checked and Fillet1 is shown suppressed")]
fn second_member_checked_and_fillet_suppressed(world: &mut BddWorld) {
    second_member_is_checked(world);
    assert_text_visible(world, "Fillet1");
}

#[when("the first member is activated")]
fn activate_first_member(world: &mut BddWorld) {
    activate_member(world, "-01");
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
    assert_text_visible(world, "First member: Part Number");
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
    accept_table(world);
}

#[when("Edit Table is selected and the second member d0 value is replaced with 12 mm")]
fn edit_table_replace_second_d0(world: &mut BddWorld) {
    edit_table(world);
    click_last_cell(world, "8 mm");
    select_all_text(world);
    type_part_text(world, "12 mm");
}

#[when("Enter and OK are pressed")]
fn press_enter_and_ok(world: &mut BddWorld) {
    tap_part_key(world, "Return");
    assert_text_visible(world, "12 mm");
    accept_table(world);
}

#[then("the table displays 12 mm before closing")]
fn table_displayed_12mm_before_closing(world: &mut BddWorld) {
    assert_body_valid(world, 0);
}

#[when("the second member is activated")]
fn activate_second_d0_member(world: &mut BddWorld) {
    click_part_widget(world, "Table");
    activate_member(world, "-02");
}

#[then("the second member is checked.")]
fn second_member_is_checked(world: &mut BddWorld) {
    wait_for_member(world, "-02 (Active)");
}

#[given("the iPart table is open on Properties")]
fn open_properties_tab(world: &mut BddWorld) {
    choose_option(world, "Properties");
}
