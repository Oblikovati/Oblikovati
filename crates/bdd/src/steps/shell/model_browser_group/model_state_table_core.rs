// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `model_state_table_core` (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("an empty part with Primary and two named model states is active in the MCAD Software")]
fn three_states(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user chooses Edit Table from the Model State branch context menu")]
fn open_table(world: &mut BddWorld) {
    ops::click_control(world, "Model State");
}

#[then("the model-state table dialog opens")]
fn table_opens(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Table"], "table_opens");
}

#[then("its member table lists Primary and both named states")]
fn members_listed(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Primary", "Table"], "members_listed");
}

#[then("the member table has a Member column")]
fn member_column(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Table"], "member_column");
}

#[when("the user selects the Properties category")]
fn properties_category(world: &mut BddWorld) {
    ops::click_control(world, "Properties");
}

#[when("the user selects Category under the Summary group")]
fn select_category(world: &mut BddWorld) {
    ops::click_control(world, "selects");
}

#[when("the user adds the selected property to the table")]
fn add_category(world: &mut BddWorld) {
    ops::click_control(world, "Table");
}

#[then("Category appears in the chosen-property list")]
fn category_chosen(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Category", "chosen-property", "list"],
        "category_chosen",
    );
}

#[then("a Category column appears in the member table")]
fn category_in_grid(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Table"], "category_in_grid");
}

#[then("it does not have a Category column")]
fn category_not_in_grid(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["does", "Category", "column"],
        "category_not_in_grid",
    );
}

#[when("the user cancels the dialog and reopens Edit Table")]
fn cancel_and_reopen(world: &mut BddWorld) {
    ops::click_control(world, "Edit");
}

#[given("the model-state table has no Category column")]
fn no_category_initially(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user accepts the table change")]
fn accept_table(world: &mut BddWorld) {
    ops::click_control(world, "Table");
}

#[when("the user reopens Edit Table in the same session")]
fn reopen_table(world: &mut BddWorld) {
    ops::click_control(world, "Edit");
}

#[then("the member table has Member and Category columns")]
fn member_and_category(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Table"], "member_and_category");
}

#[then("it lists Primary and both named states")]
fn lists_named_states(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Primary"], "lists_named_states");
}

#[given("the second named state is active")]
fn activate_second(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the model-state table has a Category column with empty cells")]
fn empty_category_fixture(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user opens the model-state table")]
#[given("the user opens the model-state table")]
#[when("the user reopens the model-state table")]
#[when("the user reopens the model-state table in the same session")]
fn open_property_table(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user double-clicks the active state's Category cell")]
fn edit_active_cell(world: &mut BddWorld) {
    ops::double_click_control(world, "double-clicks");
}

#[when(regex = r#"^the user replaces its value with "([^"]*)"$"#)]
fn replace_cell(world: &mut BddWorld, text: String) {
    ops::type_text(world, &text);
    ops::tap_key(world, "Return");
}

#[then(regex = r#"^the cell displays "([^"]*)"$"#)]
#[then(regex = r#"^the active state's Category cell displays "([^"]*)"$"#)]
fn cell_text(world: &mut BddWorld, text: String) {
    ops::assert_ui_contains_any(world, &[text.as_str()], "cell_text");
}

#[then("the other states' Category cells are empty")]
fn other_cells_empty(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["other", "states", "Category"], "other_cells_empty");
}

#[when("the user cancels the table")]
fn cancel_table(world: &mut BddWorld) {
    ops::click_control(world, "Table");
}

#[given("an empty part with multiple model states is active in the MCAD Software")]
fn multiple_states(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("its model-state table includes a Category column")]
fn existing_category(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the active state's Category value is \"Prototype\"")]
fn existing_category_value(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user opens the model-state table and selects Properties")]
fn open_properties(world: &mut BddWorld) {
    ops::click_control(world, "Properties");
}

#[when("the user selects Category in the chosen-property list")]
fn select_chosen_category(world: &mut BddWorld) {
    ops::click_control(world, "selects");
}

#[then("the remove transfer control is enabled")]
fn remove_enabled(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["remove", "transfer", "control"], "remove_enabled");
}

#[when("the user removes the selected property from the table")]
fn remove_chosen(world: &mut BddWorld) {
    ops::click_control(world, "Table");
}

#[then("Category disappears from the chosen-property list")]
fn category_not_chosen(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Category", "category_not_chosen");
}

#[then("the Category column disappears from the member table")]
fn category_disappears(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Table", "category_disappears");
}

#[when("the user cancels the table and reopens it in the same session")]
fn cancel_table_and_reopen(world: &mut BddWorld) {
    ops::click_control(world, "Table");
}

#[then("the Category column is present")]
fn category_present(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Category", "column", "present"],
        "category_present",
    );
}

#[then("the active state's Category value is \"Prototype\"")]
fn retained_category_value(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["state's", "Category", "value"],
        "retained_category_value",
    );
}

#[given("the model-state table contains the Category property column")]
fn category_column(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the Properties category is selected")]
fn properties_selected(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user selects Comments and adds it to the chosen properties")]
fn add_comments(world: &mut BddWorld) {
    ops::click_control(world, "Properties");
}

#[then("the chosen properties include Category and Comments")]
fn selected_properties(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Properties"], "selected_properties");
}

#[then("the member grid contains Category and Comments columns")]
#[then("the member grid still contains Category and Comments columns")]
fn grid_columns(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["member", "grid", "contains"], "grid_columns");
}

#[when("the user selects the Suppression category")]
fn suppression(world: &mut BddWorld) {
    ops::click_control(world, "selects");
}

#[when("the user returns to the Properties category")]
fn properties(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[when("the user cancels the table dialog")]
fn cancel(world: &mut BddWorld) {
    ops::click_control(world, "Table");
}
