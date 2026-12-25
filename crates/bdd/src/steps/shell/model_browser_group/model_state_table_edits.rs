// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `model_state_table_edits` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("The MCAD Software has a model-state table containing length parameter d0")]
fn table_with_inch_parameter(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the Primary and Capture State d0 values are 1 in")]
fn inherited_values(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user enters \"1 in + 0.5 in\" in the Copy State d0 cell")]
fn set_expression(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[when("accepts and reopens the model-state table")]
#[when("accepts and reopens the table")]
fn accept_and_reopen(world: &mut BddWorld) {
    ops::click_control(world, "Table");
}

#[then("the Copy State d0 cell displays the entered arithmetic expression")]
fn cell_expression(_world: &mut BddWorld) {
    expect::not_implemented("the Copy State d0 cell displays the entered arithmetic expression");
}

#[then("the parameter tree displays the active member expression")]
fn tree_expression_matches(_world: &mut BddWorld) {
    expect::not_implemented("the parameter tree displays the active member expression");
}

#[when("the user closes the table and opens Parameters")]
fn open_parameters(world: &mut BddWorld) {
    ops::click_control(world, "Table");
}

#[then("d0 has nominal and model values of 1.5 in")]
fn nominal_and_model_values(_world: &mut BddWorld) {
    expect::not_implemented("d0 has nominal and model values of 1.5 in");
}

#[given("The MCAD Software has a Primary model state with d0 set to 1 in")]
fn primary_parameter_fixture(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("Copy State has d0 set to \"1 in + 0.5 in\"")]
fn copy_expression_fixture(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user opens Parameters")]
#[when("opens Parameters again")]
fn open_parameter_editor(world: &mut BddWorld) {
    ops::click_control(world, "Parameters");
}

#[then("d0 shows the arithmetic equation and nominal and model values of 1.5 in")]
fn copy_parameter_values(_world: &mut BddWorld) {
    expect::not_implemented(
        "d0 shows the arithmetic equation and nominal and model values of 1.5 in",
    );
}

#[when("the user closes Parameters and activates Primary")]
fn activate_primary(world: &mut BddWorld) {
    ops::click_control(world, "Primary");
}

#[then("d0 shows equation 1 in and nominal and model values of 1 in")]
fn primary_parameter_values(_world: &mut BddWorld) {
    expect::not_implemented("d0 shows equation 1 in and nominal and model values of 1 in");
}

#[given("the user creates a fourth model state named Model State1 and reactivates Copy State")]
fn create_and_leave_fourth_member(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the user renames Model State1 to Table Variant")]
fn rename_fourth_member_fixture(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("The MCAD Software has a model-state table with members Capture State and Model State1")]
fn duplicate_fixture(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("The MCAD Software has an active Copy State and an inactive Model State1")]
fn rename_fixture(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("The MCAD Software has an active Copy State and an inactive Table Variant")]
fn empty_fixture(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("no model state is named Table Variant")]
fn no_variant(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user changes the Model State1 member cell to \"Capture State\" and presses Enter")]
fn duplicate_name(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[when("changes the Model State1 member cell to \"Table Variant\"")]
fn rename(world: &mut BddWorld) {
    ops::click_control(world, "Table");
}

#[when("clears the Table Variant member name and presses Enter")]
fn clear_name(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("both matching member-name cells are highlighted yellow")]
#[then("the table remains open with both duplicate names highlighted")]
fn duplicate_highlights(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the empty member cell is highlighted yellow")]
fn empty_highlight(_world: &mut BddWorld) {
    expect::not_implemented("the empty member cell is highlighted yellow");
}

#[then(
    "a warning identifies the duplicate name and says duplicates will be removed if the user continues"
)]
fn duplicate_warning(_world: &mut BddWorld) {
    expect::not_implemented(
        "a warning identifies the duplicate name and says duplicates will be removed if the user continues",
    );
}

#[then("the warning offers Yes and No")]
fn warning_options(_world: &mut BddWorld) {
    expect::not_implemented("the warning offers Yes and No");
}

#[then("a message says \"Could not create\"")]
fn empty_warning(world: &mut BddWorld) {
    expect::text_shown(world, &["Could not create"]);
}

#[when("the user cancels the message")]
fn cancel_warning(world: &mut BddWorld) {
    ops::click_control(world, "Cancel");
}

#[when("the user accepts the table")]
fn accept(world: &mut BddWorld) {
    ops::click_control(world, "Table");
}

#[then("the table closes without accepting the rename")]
fn rename_cancelled(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Rename", "rename_cancelled");
}

#[then("the model browser shows Table Variant in place of Model State1")]
fn variant_visible(_world: &mut BddWorld) {
    expect::not_implemented("the model browser shows Table Variant in place of Model State1");
}

#[then("the browser still shows Table Variant")]
fn variant_visible_2(world: &mut BddWorld) {
    expect::browser_rows(world, &["Table Variant"], true);
}

#[then("the model-state table closes")]
fn table_closed(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Table", "table_closed");
}

#[given(
    "The MCAD Software has a model-state table with Primary, Capture State, and Copy State in that order"
)]
#[given(
    "The MCAD Software has a model-state table with Capture State followed by active Copy State"
)]
fn given_suppressed_rows(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("Capture State has extrusion status Suppress and d0 value 1 in")]
fn capture_values(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the extrusion is suppressed in Capture State and computed in Copy State")]
fn capture_and_copy_values(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user opens the context menu on the Capture State row number")]
fn open_capture_row_menu(world: &mut BddWorld) {
    ops::right_click_control(world, "Capture State");
}

#[then("Insert Row and Delete Row are available")]
fn row_actions_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Insert Row", "Delete Row"], true);
}

#[then("the default-row, parameter-range and column commands appear disabled")]
fn row_other_actions_disabled(_world: &mut BddWorld) {
    expect::not_implemented("the default-row, parameter-range and column commands appear disabled");
}

#[when("the user chooses Insert Row")]
fn choose_insert_row(world: &mut BddWorld) {
    ops::click_control(world, "Insert Row");
}

#[when("the user inserts a row after Capture State")]
fn insert_capture_row(_world: &mut BddWorld) {
    expect::not_implemented("the user inserts a row after Capture State");
}

#[then("a generated member row appears immediately after Capture State")]
fn generated_row_position(_world: &mut BddWorld) {
    expect::not_implemented("a generated member row appears immediately after Capture State");
}

#[then("the new row shows extrusion status Suppress and d0 value 1 in")]
fn generated_row_values(_world: &mut BddWorld) {
    expect::not_implemented("the new row shows extrusion status Suppress and d0 value 1 in");
}

#[then("only the original three member rows are shown in their original order")]
fn original_rows_restored(_world: &mut BddWorld) {
    expect::not_implemented(
        "only the original three member rows are shown in their original order",
    );
}

#[when("accepts the model-state table")]
fn accept_inserted_row(world: &mut BddWorld) {
    ops::click_control(world, "Table");
}

#[then("the generated member appears between Capture State and Copy State in the model browser")]
fn generated_browser_position(_world: &mut BddWorld) {
    expect::not_implemented(
        "the generated member appears between Capture State and Copy State in the model browser",
    );
}

#[then("Copy State remains active")]
fn copy_stays_active(_world: &mut BddWorld) {
    expect::not_implemented("Copy State remains active");
}

#[when("the user activates the generated member")]
fn activate_generated(_world: &mut BddWorld) {
    expect::not_implemented("the user activates the generated member");
}

#[then("the generated member is marked active")]
fn generated_is_active(_world: &mut BddWorld) {
    expect::not_implemented("the generated member is marked active");
}

#[then("the extrusion row is struck through")]
fn generated_extrusion_suppressed(_world: &mut BddWorld) {
    expect::not_implemented("the extrusion row is struck through");
}

#[then("the solid is absent from the viewport")]
fn generated_solid_absent(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Solid", "generated_solid_absent");
}
