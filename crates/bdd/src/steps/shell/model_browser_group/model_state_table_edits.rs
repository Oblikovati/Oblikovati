// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `model_state_table_edits` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("The MCAD Software has a model-state table containing length parameter d0")]
fn table_with_inch_parameter(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "table_with_inch_parameter");
}

#[given("the Primary and Capture State d0 values are 1 in")]
fn inherited_values(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "inherited_values");
}

#[when("the user enters \"1 in + 0.5 in\" in the Copy State d0 cell")]
fn set_expression(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "set_expression");
}

#[when("accepts and reopens the model-state table")]
#[when("accepts and reopens the table")]
fn accept_and_reopen(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "accept_and_reopen");
}

#[then("the Copy State d0 cell displays the entered arithmetic expression")]
fn cell_expression(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "cell_expression");
}

#[then("the parameter tree displays the active member expression")]
fn tree_expression_matches(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "tree_expression_matches");
}

#[when("the user closes the table and opens Parameters")]
fn open_parameters(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "open_parameters");
}

#[then("d0 has nominal and model values of 1.5 in")]
fn nominal_and_model_values(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "nominal_and_model_values");
}

#[given("The MCAD Software has a Primary model state with d0 set to 1 in")]
fn primary_parameter_fixture(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "primary_parameter_fixture");
}

#[given("Copy State has d0 set to \"1 in + 0.5 in\"")]
fn copy_expression_fixture(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "copy_expression_fixture");
}

#[when("the user opens Parameters")]
#[when("opens Parameters again")]
fn open_parameter_editor(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "open_parameter_editor");
}

#[then("d0 shows the arithmetic equation and nominal and model values of 1.5 in")]
fn copy_parameter_values(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "copy_parameter_values");
}

#[when("the user closes Parameters and activates Primary")]
fn activate_primary(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "activate_primary");
}

#[then("d0 shows equation 1 in and nominal and model values of 1 in")]
fn primary_parameter_values(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "primary_parameter_values");
}

#[given("the user creates a fourth model state named Model State1 and reactivates Copy State")]
fn create_and_leave_fourth_member(world: &mut BddWorld) {
    step_op(
        world,
        "mb.state_table_edits",
        "create_and_leave_fourth_member",
    );
}

#[given("the user renames Model State1 to Table Variant")]
fn rename_fourth_member_fixture(world: &mut BddWorld) {
    step_op(
        world,
        "mb.state_table_edits",
        "rename_fourth_member_fixture",
    );
}

#[given("The MCAD Software has a model-state table with members Capture State and Model State1")]
fn duplicate_fixture(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "duplicate_fixture");
}

#[given("The MCAD Software has an active Copy State and an inactive Model State1")]
fn rename_fixture(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "rename_fixture");
}

#[given("The MCAD Software has an active Copy State and an inactive Table Variant")]
fn empty_fixture(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "empty_fixture");
}

#[given("no model state is named Table Variant")]
fn no_variant(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "no_variant");
}

#[when("the user changes the Model State1 member cell to \"Capture State\" and presses Enter")]
fn duplicate_name(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "duplicate_name");
}

#[when("changes the Model State1 member cell to \"Table Variant\"")]
fn rename(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "rename");
}

#[when("clears the Table Variant member name and presses Enter")]
fn clear_name(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "clear_name");
}

#[then("both matching member-name cells are highlighted yellow")]
#[then("the table remains open with both duplicate names highlighted")]
fn duplicate_highlights(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "duplicate_highlights");
}

#[then("the empty member cell is highlighted yellow")]
fn empty_highlight(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "empty_highlight");
}

#[then(
    "a warning identifies the duplicate name and says duplicates will be removed if the user continues"
)]
fn duplicate_warning(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "duplicate_warning");
}

#[then("the warning offers Yes and No")]
fn warning_options(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "warning_options");
}

#[then("a message says \"Could not create\"")]
fn empty_warning(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "empty_warning");
}

#[when("the user cancels the message")]
fn cancel_warning(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "cancel_warning");
}

#[when("the user accepts the table")]
fn accept(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "accept");
}

#[then("the table closes without accepting the rename")]
fn rename_cancelled(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "rename_cancelled");
}

#[then("the model browser shows Table Variant in place of Model State1")]
#[then("the browser still shows Table Variant")]
fn variant_visible(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "variant_visible");
}

#[then("the model-state table closes")]
fn table_closed(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "table_closed");
}

#[given(
    "The MCAD Software has a model-state table with Primary, Capture State, and Copy State in that order"
)]
#[given(
    "The MCAD Software has a model-state table with Capture State followed by active Copy State"
)]
fn given_suppressed_rows(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "given_suppressed_rows");
}

#[given("Capture State has extrusion status Suppress and d0 value 1 in")]
fn capture_values(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "capture_values");
}

#[given("the extrusion is suppressed in Capture State and computed in Copy State")]
fn capture_and_copy_values(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "capture_and_copy_values");
}

#[when("the user opens the context menu on the Capture State row number")]
fn open_capture_row_menu(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "open_capture_row_menu");
}

#[then("Insert Row and Delete Row are available")]
fn row_actions_available(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "row_actions_available");
}

#[then("the default-row, parameter-range and column commands appear disabled")]
fn row_other_actions_disabled(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "row_other_actions_disabled");
}

#[when("the user chooses Insert Row")]
fn choose_insert_row(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "choose_insert_row");
}

#[when("the user inserts a row after Capture State")]
fn insert_capture_row(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "insert_capture_row");
}

#[then("a generated member row appears immediately after Capture State")]
fn generated_row_position(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "generated_row_position");
}

#[then("the new row shows extrusion status Suppress and d0 value 1 in")]
fn generated_row_values(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "generated_row_values");
}

#[then("only the original three member rows are shown in their original order")]
fn original_rows_restored(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "original_rows_restored");
}

#[when("accepts the model-state table")]
fn accept_inserted_row(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "accept_inserted_row");
}

#[then("the generated member appears between Capture State and Copy State in the model browser")]
fn generated_browser_position(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "generated_browser_position");
}

#[then("Copy State remains active")]
fn copy_stays_active(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "copy_stays_active");
}

#[when("the user activates the generated member")]
fn activate_generated(world: &mut BddWorld) {
    step_op(world, "mb.state_table_edits", "activate_generated");
}

#[then("the generated member is marked active")]
fn generated_is_active(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "generated_is_active");
}

#[then("the extrusion row is struck through")]
fn generated_extrusion_suppressed(world: &mut BddWorld) {
    step_check(
        world,
        "mb.state_table_edits",
        "generated_extrusion_suppressed",
    );
}

#[then("the solid is absent from the viewport")]
fn generated_solid_absent(world: &mut BddWorld) {
    step_check(world, "mb.state_table_edits", "generated_solid_absent");
}
