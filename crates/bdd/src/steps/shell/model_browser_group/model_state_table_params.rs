// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `model_state_table_params` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("The MCAD Software has a part with three model-state members")]
#[given("The MCAD Software has a part with Primary, Capture State, and Copy State model states")]
fn given_three_member_prism(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "given_three_member_prism");
}

#[given("an extrusion has a length parameter d0 of 1 in")]
#[given("an extrusion has a length parameter d0 of 1 in in each state")]
fn given_length_parameter(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "given_length_parameter");
}

#[given("the model-state table does not include d0")]
#[given("the model-state table does not include d0 among its chosen parameters")]
fn given_no_parameter_column(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "given_no_parameter_column");
}

#[given("Copy State is active")]
fn given_copy_active(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "given_copy_active");
}

#[when("selects d0 under the extrusion on the Parameters tab")]
fn choose_parameter(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "choose_parameter");
}

#[when("transfers d0 to the chosen parameters")]
fn transfer_parameter(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "transfer_parameter");
}

#[then("the chosen parameters include d0")]
#[then("d0 is listed among the chosen parameters")]
fn chosen_parameter(world: &mut BddWorld) {
    step_check(world, "mb.state_table_params", "chosen_parameter");
}

#[then("the grid has a d0 column showing 1 in for each member")]
fn initial_parameter_values(world: &mut BddWorld) {
    step_check(world, "mb.state_table_params", "initial_parameter_values");
}

#[when("the user changes the Copy State d0 cell to 2 in")]
#[when("changes the Copy State d0 cell to 2 in")]
fn change_copy_parameter(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "change_copy_parameter");
}

#[then("that cell displays 2 in")]
#[then("the Copy State d0 cell displays 2 in")]
#[then("the Copy State d0 cell still displays 2 in")]
fn copy_parameter_display(world: &mut BddWorld) {
    step_check(world, "mb.state_table_params", "copy_parameter_display");
}

#[then("the other two d0 cells display 1 in")]
#[then("the Primary and Capture State d0 cells display 1 in")]
#[then("the Primary and Capture State d0 cells still display 1 in")]
fn other_parameter_display(world: &mut BddWorld) {
    step_check(world, "mb.state_table_params", "other_parameter_display");
}

#[when("the user cancels and reopens the model-state table")]
#[when("the user cancels and reopens the table")]
fn cancel_and_reopen(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "cancel_and_reopen");
}

#[then("d0 is absent from the chosen parameters")]
fn parameter_not_chosen(world: &mut BddWorld) {
    step_check(world, "mb.state_table_params", "parameter_not_chosen");
}

#[then("the grid has no d0 column")]
fn no_parameter_grid(world: &mut BddWorld) {
    step_check(world, "mb.state_table_params", "no_parameter_grid");
}

#[when("adds d0 from the extrusion to the chosen parameters")]
fn add_parameter_from_feature(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "add_parameter_from_feature");
}

#[when("accepts the table")]
fn accept_parameter_table(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "accept_parameter_table");
}

#[when("reopens the model-state table")]
fn reopen_parameter_table(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "reopen_parameter_table");
}

#[then("the parameter tree displays d0 as 2 in")]
fn tree_displays_two_inches(world: &mut BddWorld) {
    step_check(world, "mb.state_table_params", "tree_displays_two_inches");
}

#[then("the parameter tree displays d0 as 1 in")]
fn tree_displays_one_inch(world: &mut BddWorld) {
    step_check(world, "mb.state_table_params", "tree_displays_one_inch");
}

#[when("the user closes the table and activates Primary")]
fn close_table_and_activate_primary(world: &mut BddWorld) {
    step_op(
        world,
        "mb.state_table_params",
        "close_table_and_activate_primary",
    );
}

#[given("The MCAD Software has a model-state table containing parameter d0")]
fn given_existing_parameter_table(world: &mut BddWorld) {
    step_op(
        world,
        "mb.state_table_params",
        "given_existing_parameter_table",
    );
}

#[given(
    "the d0 values for Primary, Capture State, and Copy State are 1 in, 1 in, and 2 in respectively"
)]
#[then(
    "the d0 values for Primary, Capture State, and Copy State are 1 in, 1 in, and 2 in respectively"
)]
fn expected_member_parameter_values(world: &mut BddWorld) {
    step_op(
        world,
        "mb.state_table_params",
        "expected_member_parameter_values",
    );
}

#[when("the user selects d0 in the chosen parameters")]
fn select_chosen_parameter(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "select_chosen_parameter");
}

#[when("transfers it out of the chosen parameters")]
fn remove_chosen_parameter(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "remove_chosen_parameter");
}

#[then("d0 is absent from the chosen parameters and the grid")]
fn removed_parameter_is_hidden(world: &mut BddWorld) {
    step_check(
        world,
        "mb.state_table_params",
        "removed_parameter_is_hidden",
    );
}

#[then("d0 is present in the chosen parameters and the grid")]
fn restored_parameter_is_visible(world: &mut BddWorld) {
    step_check(
        world,
        "mb.state_table_params",
        "restored_parameter_is_visible",
    );
}

#[given("The MCAD Software has a part with an extrusion suppressed in Primary and Capture State")]
fn suppressed_fixture(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "suppressed_fixture");
}

#[given("the extrusion is computed in Copy State")]
fn copy_computed(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "copy_computed");
}

#[then("the extrusion column shows Suppress for Primary and Capture State")]
fn primary_and_capture_suppressed(world: &mut BddWorld) {
    step_check(
        world,
        "mb.state_table_params",
        "primary_and_capture_suppressed",
    );
}

#[then("the extrusion column shows Compute for Copy State")]
fn copy_cell_computed(world: &mut BddWorld) {
    step_check(world, "mb.state_table_params", "copy_cell_computed");
}

#[when("the user edits the Primary extrusion cell")]
fn open_primary_cell(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "open_primary_cell");
}

#[then("the cell offers Compute and Suppress")]
fn choices_visible(world: &mut BddWorld) {
    step_check(world, "mb.state_table_params", "choices_visible");
}

#[when("the user selects Compute")]
fn select_compute(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "select_compute");
}

#[then("the Primary cell displays Compute")]
fn primary_computed(world: &mut BddWorld) {
    step_check(world, "mb.state_table_params", "primary_computed");
}

#[then("the Primary extrusion cell displays Suppress")]
fn primary_restored(world: &mut BddWorld) {
    step_check(world, "mb.state_table_params", "primary_restored");
}

#[then("the other two extrusion values are unchanged")]
fn other_values(world: &mut BddWorld) {
    step_check(world, "mb.state_table_params", "other_values");
}

#[given("The MCAD Software has an extrusion suppressed in Primary and computed in Copy State")]
fn apply_fixture(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "apply_fixture");
}

#[given("the active view representation permits the extrusion's solid body to be visible")]
fn active_view_shows_solid(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "active_view_shows_solid");
}

#[when("changes the Primary extrusion cell to Compute")]
fn change_primary_to_compute(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "change_primary_to_compute");
}

#[when("activates the Primary model state")]
fn activate_primary(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "activate_primary");
}

#[then("the solid produced by the extrusion is visible")]
#[then("the solid is visible again")]
fn solid_is_visible(world: &mut BddWorld) {
    step_check(world, "mb.state_table_params", "solid_is_visible");
}

#[then("the Primary extrusion cell displays Compute")]
fn primary_value_is_compute(world: &mut BddWorld) {
    step_check(world, "mb.state_table_params", "primary_value_is_compute");
}

#[when("the user changes the Primary extrusion cell to Suppress and accepts the table")]
fn suppress_primary_and_accept(world: &mut BddWorld) {
    step_op(
        world,
        "mb.state_table_params",
        "suppress_primary_and_accept",
    );
}

#[given("The MCAD Software has a model-state table containing the length parameter d0")]
fn parameter_table(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "parameter_table");
}

#[given("no parameter named abc exists in the part")]
fn no_abc_parameter(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "no_abc_parameter");
}

#[when("the user replaces the active member d0 value with \"abc\" and presses Enter")]
fn enter_invalid_equation(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "enter_invalid_equation");
}

#[then("the d0 cell displays \"abc\" with a yellow background")]
#[then("the yellow d0 cell remains visible")]
fn equation_is_yellow(world: &mut BddWorld) {
    step_check(world, "mb.state_table_params", "equation_is_yellow");
}

#[then("OK remains enabled")]
fn ok_is_enabled(world: &mut BddWorld) {
    step_check(world, "mb.state_table_params", "ok_is_enabled");
}

#[when("the user selects Verify")]
fn verify(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "verify");
}

#[then("no separate message is displayed")]
fn no_message(world: &mut BddWorld) {
    step_check(world, "mb.state_table_params", "no_message");
}

#[when("the user selects OK")]
fn accept(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "accept");
}

#[then(
    "a message reports an error in the table and identifies the unevaluable d0 equation \"abc\""
)]
fn error_message(world: &mut BddWorld) {
    step_check(world, "mb.state_table_params", "error_message");
}

#[when("the user dismisses the message")]
fn dismiss_message(world: &mut BddWorld) {
    step_op(world, "mb.state_table_params", "dismiss_message");
}

#[then("the model-state table remains open with \"abc\" in the d0 cell")]
fn table_still_open(world: &mut BddWorld) {
    step_check(world, "mb.state_table_params", "table_still_open");
}

#[then("the table closes without accepting the entry")]
fn entry_was_discarded(world: &mut BddWorld) {
    step_check(world, "mb.state_table_params", "entry_was_discarded");
}
