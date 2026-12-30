// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `model_states_params` (#4307).

use super::model_state_table_core::{close_model_state_table, open_model_state_table};
use super::model_state_table_params::{activate_member, expect_members, expect_parameter};
use super::{ops, table_window};
use crate::steps::{shell::live_controls, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

const FOUR: [&str; 4] = ["Primary", "Capture State", "Copy State", "Model State1"];

#[given(
    "the user creates an undimensioned rectangular sketch and extrudes it 1 in with zero taper"
)]
fn author_parameter_fixture(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    super::block_fixture::extrude_rectangle(world);
}

#[given(
    "the user adds d0 and d1 to the model-state table and sets Copy State d0 to 1 in + 0.5 in and d1 to 5 degrees"
)]
fn add_d0_and_d1_and_edit_copy_state(world: &mut BddWorld) {
    table_window::add_parameter(world, "d0");
    table_window::add_parameter(world, "d1");
    table_window::write_cell(world, "Copy State", "d0", "1 in + 0.5 in");
    table_window::write_cell(world, "Copy State", "d1", "5 deg");
}

#[given("the user accepts and closes the model-state table")]
fn accept_and_close_table(world: &mut BddWorld) {
    close_model_state_table(world, true);
}

#[given("the user adds angular parameter d1 to the table")]
fn add_angular_parameter_d1(world: &mut BddWorld) {
    table_window::add_parameter(world, "d1");
}

#[given("the user opens the model-state table and adds length parameter d0 to the table")]
#[given("the user opens the model-state table and adds parameter d0")]
#[given("the user opens the model-state table with d0 included")]
fn add_saved_distance_column(world: &mut BddWorld) {
    table_window::add_parameter(world, "d0");
}

#[given(
    "the user adds d0 to the model-state table and sets Copy State d0 to 2 in while leaving the other members at 1 in"
)]
fn set_saved_copy_distance(world: &mut BddWorld) {
    table_window::add_parameter(world, "d0");
    table_window::write_cell(world, "Copy State", "d0", "2 in");
    close_model_state_table(world, true);
}

#[given(
    "The MCAD Software displays a four-member model-state table with angular parameter d1 included"
)]
fn angular_parameter_table(world: &mut BddWorld) {
    table_window::expect_column(world, "d1", true);
    table_window::expect_member_rows(world, &FOUR);
}

#[when("the user right-clicks the d1 column header")]
fn column_menu(world: &mut BddWorld) {
    table_window::open_column_menu(world, "d1");
}

#[then("the column context menu offers Delete Column")]
fn column_delete(world: &mut BddWorld) {
    table_window::expect_menu_rows(world, &["Delete Column"], true);
}

#[then("Key, Custom Parameter Column, range and increment commands are disabled")]
fn disabled_parameter_column_commands(world: &mut BddWorld) {
    let names = [
        "Key",
        "Custom Parameter Column",
        "Specify Range for Column",
        "Specify Increment for Column",
    ];
    table_window::expect_menu_rows(world, &names, false);
}

#[then("file-name, appearance and material column commands are disabled")]
fn disabled_visual_column_commands(world: &mut BddWorld) {
    let names = ["File Name Column", "Appearance Column", "Material Column"];
    table_window::expect_menu_rows(world, &names, false);
}

#[when("the user presses Escape and right-clicks a d1 member cell")]
fn cell_menu(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    live_controls::await_absent(world, "list item", "Delete Column");
    table_window::open_cell_menu(world, "Capture State", "d1");
}

#[then("the cell context menu offers Insert Row, Delete Row, and Delete Column")]
fn cell_actions(world: &mut BddWorld) {
    let names = ["Insert Row", "Delete Row", "Delete Column"];
    table_window::expect_menu_rows(world, &names, true);
}

#[then(
    "the default-row, compare-base-row, custom-parameter, range and increment commands are disabled"
)]
fn disabled_cell_commands(world: &mut BddWorld) {
    let names = [
        "Set As Default Row",
        "Compare Cell to Base Row",
        "Custom Parameter Cell",
        "Specify Range for Cell",
        "Specify Increment for Cell",
    ];
    table_window::expect_menu_rows(world, &names, false);
}

#[then("the context menu closes and the table remains open")]
fn menu_closed(world: &mut BddWorld) {
    live_controls::await_absent(world, "list item", "Delete Column");
    let _ = live_controls::await_control(world, "button", "Verify");
}

#[given("the extrusion has angular parameter d1 at 0 degrees")]
fn extrusion_taper_parameter(world: &mut BddWorld) {
    expect_parameter(world, "d1", "0 deg");
}

#[given("Copy State is active among four model states")]
fn four_members(world: &mut BddWorld) {
    expect_members(world, &FOUR);
    verify::active_model_state_contains(world, "Copy State");
}

#[when("the user adds d1 to the chosen parameters")]
fn add_taper_parameter(world: &mut BddWorld) {
    table_window::add_parameter(world, "d1");
}

#[then("the table shows both d0 and d1 columns")]
fn both_columns(world: &mut BddWorld) {
    table_window::expect_column(world, "d0", true);
    table_window::expect_column(world, "d1", true);
}

#[then("each d1 member cell shows 0 degrees")]
fn no_member_taper(world: &mut BddWorld) {
    let cells = FOUR.map(|member| (member, "0 deg"));
    table_window::expect_cells(world, "d1", &cells);
}

#[when("the user changes the Copy State d1 cell to \"5 deg\"")]
fn set_copy_taper(world: &mut BddWorld) {
    table_window::write_cell(world, "Copy State", "d1", "5 deg");
}

#[then("the chosen parameters include d0 and d1")]
fn retained_columns(world: &mut BddWorld) {
    live_controls::click(world, "button", "Parameters");
    both_columns(world);
}

#[then("Copy State shows d1 as 5 degrees")]
fn copy_taper(world: &mut BddWorld) {
    table_window::expect_cells(world, "d1", &[("Copy State", "5 deg")]);
}

#[then("the other three members show d1 as 0 degrees")]
fn inherited_taper(world: &mut BddWorld) {
    let others = ["Primary", "Capture State", "Model State1"];
    table_window::expect_cells(world, "d1", &others.map(|member| (member, "0 deg")));
}

#[then("the parameter tree shows d1 at 5 degrees")]
fn active_taper(world: &mut BddWorld) {
    table_window::expect_active_value(world, "d1", "5 deg");
}

#[given("The MCAD Software has model states Primary and Copy State")]
fn state_fixture(world: &mut BddWorld) {
    let rows = table_window::saved_table(world).rows.unwrap_or_default();
    let has = |name: &str| rows.iter().any(|row| row.name == name);
    assert!(has("Primary") && has("Copy State"), "members: {rows:?}");
}

#[given("the table includes length parameter d0 and angular parameter d1")]
fn table_parameters_exist(world: &mut BddWorld) {
    open_model_state_table(world);
    both_columns(world);
}

#[given("Primary has d0 equal to 1 in and d1 equal to 0 degrees")]
fn primary_expressions(world: &mut BddWorld) {
    table_window::expect_cells(world, "d0", &[("Primary", "1 in")]);
    table_window::expect_cells(world, "d1", &[("Primary", "0 deg")]);
}

#[given("Copy State has d0 equal to \"1 in + 0.5 in\" and d1 equal to 5 degrees")]
fn copy_expressions(world: &mut BddWorld) {
    copy_values(world);
    close_model_state_table(world, true);
}

#[when("the user activates Primary and opens the model-state table")]
fn primary_table(world: &mut BddWorld) {
    activate_member(world, "Primary");
    open_model_state_table(world);
}

#[then("the Primary row is highlighted pale green as the active member")]
fn active_member_green(world: &mut BddWorld) {
    table_window::expect_active_row(world, "Primary");
}

#[then("the parameter tree shows d0 at 1 in and d1 at 0 degrees")]
fn primary_values(world: &mut BddWorld) {
    table_window::expect_active_value(world, "d0", "1 in");
    table_window::expect_active_value(world, "d1", "0 deg");
}

#[then("the Copy State row still shows its length expression and 5 degree angle")]
fn copy_values(world: &mut BddWorld) {
    table_window::expect_cells(world, "d0", &[("Copy State", "1 in + 0.5 in")]);
    table_window::expect_cells(world, "d1", &[("Copy State", "5 deg")]);
}
