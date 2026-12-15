// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `model_states_params` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given(
    "the user creates an undimensioned rectangular sketch and extrudes it 1 in with zero taper"
)]
fn author_parameter_fixture(world: &mut BddWorld) {
    step_op(world, "mb.states_param", "author_parameter_fixture");
}

#[given(
    "the user adds d0 and d1 to the model-state table and sets Copy State d0 to 1 in + 0.5 in and d1 to 5 degrees"
)]
fn add_d0_and_d1_and_edit_copy_state(world: &mut BddWorld) {
    step_op(
        world,
        "mb.states_param",
        "add_d0_and_d1_and_edit_copy_state",
    );
}

#[given("the user accepts and closes the model-state table")]
fn accept_and_close_table(world: &mut BddWorld) {
    step_op(world, "mb.states_param", "accept_and_close_table");
}

#[given("the user adds angular parameter d1 to the table")]
fn add_angular_parameter_d1(world: &mut BddWorld) {
    step_op(world, "mb.states_param", "add_angular_parameter_d1");
}

#[given("the user opens the model-state table and adds length parameter d0 to the table")]
#[given("the user opens the model-state table and adds parameter d0")]
#[given("the user opens the model-state table with d0 included")]
fn add_saved_distance_column(world: &mut BddWorld) {
    step_op(world, "mb.states_param", "add_saved_distance_column");
}

#[given(
    "the user adds d0 to the model-state table and sets Copy State d0 to 2 in while leaving the other members at 1 in"
)]
fn set_saved_copy_distance(world: &mut BddWorld) {
    step_op(world, "mb.states_param", "set_saved_copy_distance");
}

#[given(
    "The MCAD Software displays a four-member model-state table with angular parameter d1 included"
)]
fn angular_parameter_table(world: &mut BddWorld) {
    step_op(world, "mb.states_param", "angular_parameter_table");
}

#[when("the user right-clicks the d1 column header")]
fn column_menu(world: &mut BddWorld) {
    step_op(world, "mb.states_param", "column_menu");
}

#[then("the column context menu offers Delete Column")]
fn column_delete(world: &mut BddWorld) {
    step_check(world, "mb.states_param", "column_delete");
}

#[then("Key, Custom Parameter Column, range and increment commands are disabled")]
fn disabled_parameter_column_commands(world: &mut BddWorld) {
    step_check(
        world,
        "mb.states_param",
        "disabled_parameter_column_commands",
    );
}

#[then("file-name, appearance and material column commands are disabled")]
fn disabled_visual_column_commands(world: &mut BddWorld) {
    step_check(world, "mb.states_param", "disabled_visual_column_commands");
}

#[when("the user presses Escape and right-clicks a d1 member cell")]
fn cell_menu(world: &mut BddWorld) {
    step_op(world, "mb.states_param", "cell_menu");
}

#[then("the cell context menu offers Insert Row, Delete Row, and Delete Column")]
fn cell_actions(world: &mut BddWorld) {
    step_check(world, "mb.states_param", "cell_actions");
}

#[then(
    "the default-row, compare-base-row, custom-parameter, range and increment commands are disabled"
)]
fn disabled_cell_commands(world: &mut BddWorld) {
    step_check(world, "mb.states_param", "disabled_cell_commands");
}

#[then("the context menu closes and the table remains open")]
fn menu_closed(world: &mut BddWorld) {
    step_check(world, "mb.states_param", "menu_closed");
}

#[given("the extrusion has angular parameter d1 at 0 degrees")]
fn extrusion_taper_parameter(world: &mut BddWorld) {
    step_op(world, "mb.states_param", "extrusion_taper_parameter");
}

#[given("Copy State is active among four model states")]
fn four_members(world: &mut BddWorld) {
    step_op(world, "mb.states_param", "four_members");
}

#[when("the user adds d1 to the chosen parameters")]
fn add_taper_parameter(world: &mut BddWorld) {
    step_op(world, "mb.states_param", "add_taper_parameter");
}

#[then("the table shows both d0 and d1 columns")]
fn both_columns(world: &mut BddWorld) {
    step_check(world, "mb.states_param", "both_columns");
}

#[then("each d1 member cell shows 0 degrees")]
fn no_member_taper(world: &mut BddWorld) {
    step_check(world, "mb.states_param", "no_member_taper");
}

#[when("the user changes the Copy State d1 cell to \"5 deg\"")]
fn set_copy_taper(world: &mut BddWorld) {
    step_op(world, "mb.states_param", "set_copy_taper");
}

#[then("the chosen parameters include d0 and d1")]
fn retained_columns(world: &mut BddWorld) {
    step_check(world, "mb.states_param", "retained_columns");
}

#[then("Copy State shows d1 as 5 degrees")]
fn copy_taper(world: &mut BddWorld) {
    step_check(world, "mb.states_param", "copy_taper");
}

#[then("the other three members show d1 as 0 degrees")]
fn inherited_taper(world: &mut BddWorld) {
    step_check(world, "mb.states_param", "inherited_taper");
}

#[then("the parameter tree shows d1 at 5 degrees")]
fn active_taper(world: &mut BddWorld) {
    step_check(world, "mb.states_param", "active_taper");
}

#[given("The MCAD Software has model states Primary and Copy State")]
fn state_fixture(world: &mut BddWorld) {
    step_op(world, "mb.states_param", "state_fixture");
}

#[given("the table includes length parameter d0 and angular parameter d1")]
fn table_parameters_exist(world: &mut BddWorld) {
    step_op(world, "mb.states_param", "table_parameters_exist");
}

#[given("Primary has d0 equal to 1 in and d1 equal to 0 degrees")]
fn primary_expressions(world: &mut BddWorld) {
    step_op(world, "mb.states_param", "primary_expressions");
}

#[given("Copy State has d0 equal to \"1 in + 0.5 in\" and d1 equal to 5 degrees")]
fn copy_expressions(world: &mut BddWorld) {
    step_op(world, "mb.states_param", "copy_expressions");
}

#[when("the user activates Primary and opens the model-state table")]
fn primary_table(world: &mut BddWorld) {
    step_op(world, "mb.states_param", "primary_table");
}

#[then("the Primary row is highlighted pale green as the active member")]
fn active_member_green(world: &mut BddWorld) {
    step_check(world, "mb.states_param", "active_member_green");
}

#[then("the parameter tree shows d0 at 1 in and d1 at 0 degrees")]
fn primary_values(world: &mut BddWorld) {
    step_check(world, "mb.states_param", "primary_values");
}

#[then("the Copy State row still shows its length expression and 5 degree angle")]
fn copy_values(world: &mut BddWorld) {
    step_check(world, "mb.states_param", "copy_values");
}
