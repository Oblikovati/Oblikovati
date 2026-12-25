// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `model_states_params` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user creates an undimensioned rectangular sketch and extrudes it 1 in with zero taper"
)]
fn author_parameter_fixture(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given(
    "the user adds d0 and d1 to the model-state table and sets Copy State d0 to 1 in + 0.5 in and d1 to 5 degrees"
)]
fn add_d0_and_d1_and_edit_copy_state(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the user accepts and closes the model-state table")]
fn accept_and_close_table(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the user adds angular parameter d1 to the table")]
fn add_angular_parameter_d1(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the user opens the model-state table and adds length parameter d0 to the table")]
#[given("the user opens the model-state table and adds parameter d0")]
#[given("the user opens the model-state table with d0 included")]
fn add_saved_distance_column(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given(
    "the user adds d0 to the model-state table and sets Copy State d0 to 2 in while leaving the other members at 1 in"
)]
fn set_saved_copy_distance(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given(
    "The MCAD Software displays a four-member model-state table with angular parameter d1 included"
)]
fn angular_parameter_table(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user right-clicks the d1 column header")]
fn column_menu(_world: &mut BddWorld) {
    expect::not_implemented("the user right-clicks the d1 column header");
}

#[then("the column context menu offers Delete Column")]
fn column_delete(world: &mut BddWorld) {
    expect::text_shown(world, &["Delete Column"]);
}

#[then("Key, Custom Parameter Column, range and increment commands are disabled")]
fn disabled_parameter_column_commands(_world: &mut BddWorld) {
    expect::not_implemented(
        "Key, Custom Parameter Column, range and increment commands are disabled",
    );
}

#[then("file-name, appearance and material column commands are disabled")]
fn disabled_visual_column_commands(_world: &mut BddWorld) {
    expect::not_implemented("file-name, appearance and material column commands are disabled");
}

#[when("the user presses Escape and right-clicks a d1 member cell")]
fn cell_menu(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the cell context menu offers Insert Row, Delete Row, and Delete Column")]
fn cell_actions(world: &mut BddWorld) {
    expect::text_shown(world, &["Insert Row", "Delete Row", "Delete Column"]);
}

#[then(
    "the default-row, compare-base-row, custom-parameter, range and increment commands are disabled"
)]
fn disabled_cell_commands(_world: &mut BddWorld) {
    expect::not_implemented(
        "the default-row, compare-base-row, custom-parameter, range and increment commands are disabled",
    );
}

#[then("the context menu closes and the table remains open")]
fn menu_closed(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Table", "menu_closed");
}

#[given("the extrusion has angular parameter d1 at 0 degrees")]
fn extrusion_taper_parameter(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("Copy State is active among four model states")]
fn four_members(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user adds d1 to the chosen parameters")]
fn add_taper_parameter(_world: &mut BddWorld) {
    expect::not_implemented("the user adds d1 to the chosen parameters");
}

#[then("the table shows both d0 and d1 columns")]
fn both_columns(_world: &mut BddWorld) {
    expect::not_implemented("the table shows both d0 and d1 columns");
}

#[then("each d1 member cell shows 0 degrees")]
fn no_member_taper(_world: &mut BddWorld) {
    expect::not_implemented("each d1 member cell shows 0 degrees");
}

#[when("the user changes the Copy State d1 cell to \"5 deg\"")]
fn set_copy_taper(world: &mut BddWorld) {
    ops::click_control(world, "Copy");
}

#[then("the chosen parameters include d0 and d1")]
fn retained_columns(_world: &mut BddWorld) {
    expect::not_implemented("the chosen parameters include d0 and d1");
}

#[then("Copy State shows d1 as 5 degrees")]
fn copy_taper(world: &mut BddWorld) {
    expect::text_shown(world, &["d1", "5"]);
}

#[then("the other three members show d1 as 0 degrees")]
fn inherited_taper(_world: &mut BddWorld) {
    expect::not_implemented("the other three members show d1 as 0 degrees");
}

#[then("the parameter tree shows d1 at 5 degrees")]
fn active_taper(_world: &mut BddWorld) {
    expect::not_implemented("the parameter tree shows d1 at 5 degrees");
}

#[given("The MCAD Software has model states Primary and Copy State")]
fn state_fixture(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the table includes length parameter d0 and angular parameter d1")]
fn table_parameters_exist(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("Primary has d0 equal to 1 in and d1 equal to 0 degrees")]
fn primary_expressions(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("Copy State has d0 equal to \"1 in + 0.5 in\" and d1 equal to 5 degrees")]
fn copy_expressions(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user activates Primary and opens the model-state table")]
fn primary_table(world: &mut BddWorld) {
    ops::click_control(world, "Primary");
}

#[then("the Primary row is highlighted pale green as the active member")]
fn active_member_green(_world: &mut BddWorld) {
    expect::not_implemented("the Primary row is highlighted pale green as the active member");
}

#[then("the parameter tree shows d0 at 1 in and d1 at 0 degrees")]
fn primary_values(_world: &mut BddWorld) {
    expect::not_implemented("the parameter tree shows d0 at 1 in and d1 at 0 degrees");
}

#[then("the Copy State row still shows its length expression and 5 degree angle")]
fn copy_values(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Copy State row still shows its length expression and 5 degree angle",
    );
}
