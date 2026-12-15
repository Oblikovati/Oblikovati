// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `model_state_table_core` (#4307).

use crate::{
    steps::shell::helpers::{set_kv, step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("an empty part with Primary and two named model states is active in the MCAD Software")]
fn three_states(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "three_states");
}

#[when("the user chooses Edit Table from the Model State branch context menu")]
fn open_table(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "open_table");
}

#[then("the model-state table dialog opens")]
fn table_opens(world: &mut BddWorld) {
    step_check(world, "mb.state_table", "table_opens");
}

#[then("its member table lists Primary and both named states")]
fn members_listed(world: &mut BddWorld) {
    step_check(world, "mb.state_table", "members_listed");
}

#[then("the member table has a Member column")]
fn member_column(world: &mut BddWorld) {
    step_check(world, "mb.state_table", "member_column");
}

#[when("the user selects the Properties category")]
fn properties_category(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "properties_category");
}

#[when("the user selects Category under the Summary group")]
fn select_category(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "select_category");
}

#[when("the user adds the selected property to the table")]
fn add_category(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "add_category");
}

#[then("Category appears in the chosen-property list")]
fn category_chosen(world: &mut BddWorld) {
    step_check(world, "mb.state_table", "category_chosen");
}

#[then("a Category column appears in the member table")]
fn category_in_grid(world: &mut BddWorld) {
    step_check(world, "mb.state_table", "category_in_grid");
}

#[then("it does not have a Category column")]
fn category_not_in_grid(world: &mut BddWorld) {
    step_check(world, "mb.state_table", "category_not_in_grid");
}

#[when("the user cancels the dialog and reopens Edit Table")]
fn cancel_and_reopen(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "cancel_and_reopen");
}

#[given("the model-state table has no Category column")]
fn no_category_initially(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "no_category_initially");
}

#[when("the user accepts the table change")]
fn accept_table(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "accept_table");
}

#[when("the user reopens Edit Table in the same session")]
fn reopen_table(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "reopen_table");
}

#[then("the member table has Member and Category columns")]
fn member_and_category(world: &mut BddWorld) {
    step_check(world, "mb.state_table", "member_and_category");
}

#[then("it lists Primary and both named states")]
fn lists_named_states(world: &mut BddWorld) {
    step_check(world, "mb.state_table", "lists_named_states");
}

#[given("the second named state is active")]
fn activate_second(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "activate_second");
}

#[given("the model-state table has a Category column with empty cells")]
fn empty_category_fixture(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "empty_category_fixture");
}

#[when("the user opens the model-state table")]
#[given("the user opens the model-state table")]
#[when("the user reopens the model-state table")]
#[when("the user reopens the model-state table in the same session")]
fn open_property_table(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "open_property_table");
}

#[when("the user double-clicks the active state's Category cell")]
fn edit_active_cell(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "edit_active_cell");
}

#[when(regex = r#"^the user replaces its value with "([^"]*)"$"#)]
fn replace_cell(world: &mut BddWorld, text: String) {
    set_kv(world, "mb.state_table.replace_cell.text", text);
    step_op(world, "mb.state_table", "replace_cell");
}

#[then(regex = r#"^the cell displays "([^"]*)"$"#)]
#[then(regex = r#"^the active state's Category cell displays "([^"]*)"$"#)]
fn cell_text(world: &mut BddWorld, text: String) {
    set_kv(world, "mb.state_table.cell_text.text", text);
    step_check(world, "mb.state_table", "cell_text");
}

#[then("the other states' Category cells are empty")]
fn other_cells_empty(world: &mut BddWorld) {
    step_check(world, "mb.state_table", "other_cells_empty");
}

#[when("the user cancels the table")]
fn cancel_table(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "cancel_table");
}

#[given("an empty part with multiple model states is active in the MCAD Software")]
fn multiple_states(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "multiple_states");
}

#[given("its model-state table includes a Category column")]
fn existing_category(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "existing_category");
}

#[given("the active state's Category value is \"Prototype\"")]
fn existing_category_value(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "existing_category_value");
}

#[when("the user opens the model-state table and selects Properties")]
fn open_properties(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "open_properties");
}

#[when("the user selects Category in the chosen-property list")]
fn select_chosen_category(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "select_chosen_category");
}

#[then("the remove transfer control is enabled")]
fn remove_enabled(world: &mut BddWorld) {
    step_check(world, "mb.state_table", "remove_enabled");
}

#[when("the user removes the selected property from the table")]
fn remove_chosen(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "remove_chosen");
}

#[then("Category disappears from the chosen-property list")]
fn category_not_chosen(world: &mut BddWorld) {
    step_check(world, "mb.state_table", "category_not_chosen");
}

#[then("the Category column disappears from the member table")]
fn category_disappears(world: &mut BddWorld) {
    step_check(world, "mb.state_table", "category_disappears");
}

#[when("the user cancels the table and reopens it in the same session")]
fn cancel_table_and_reopen(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "cancel_table_and_reopen");
}

#[then("the Category column is present")]
fn category_present(world: &mut BddWorld) {
    step_check(world, "mb.state_table", "category_present");
}

#[then("the active state's Category value is \"Prototype\"")]
fn retained_category_value(world: &mut BddWorld) {
    step_check(world, "mb.state_table", "retained_category_value");
}

#[given("the model-state table contains the Category property column")]
fn category_column(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "category_column");
}

#[given("the Properties category is selected")]
fn properties_selected(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "properties_selected");
}

#[when("the user selects Comments and adds it to the chosen properties")]
fn add_comments(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "add_comments");
}

#[then("the chosen properties include Category and Comments")]
fn selected_properties(world: &mut BddWorld) {
    step_check(world, "mb.state_table", "selected_properties");
}

#[then("the member grid contains Category and Comments columns")]
#[then("the member grid still contains Category and Comments columns")]
fn grid_columns(world: &mut BddWorld) {
    step_check(world, "mb.state_table", "grid_columns");
}

#[when("the user selects the Suppression category")]
fn suppression(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "suppression");
}

#[when("the user returns to the Properties category")]
fn properties(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "properties");
}

#[when("the user cancels the table dialog")]
fn cancel(world: &mut BddWorld) {
    step_op(world, "mb.state_table", "cancel");
}
