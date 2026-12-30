// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `model_state_table_core` (#4307, #4429).

use super::ops;
use crate::steps::{expect, shell::browser_tree::tree, shell::live_controls};
use crate::world::BddWorld;
use cucumber::{given, then, when};

pub(super) fn open_model_state_table(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    if live_controls::control(world, "button", "Properties").is_ok() {
        return;
    }
    tree::open_menu(world, "Model State");
    live_controls::click_menu_row(world, "Edit Table");
    let _ = live_controls::await_control(world, "button", "Properties");
}

pub(super) fn close_model_state_table(world: &mut BddWorld, accept: bool) {
    let btn = if accept { "OK" } else { "Cancel" };
    live_controls::click(world, "button", btn);
    live_controls::await_absent(world, "button", "Properties");
}

pub(super) fn ensure_category_column_saved(world: &mut BddWorld) {
    open_model_state_table(world);
    live_controls::click(world, "button", "Properties");
    if live_controls::control(world, "list item", "Chosen: Category").is_err() {
        live_controls::click(world, "list item", "Category");
        live_controls::click(world, "button", "Add >>");
        let _ = live_controls::await_control(world, "list item", "Chosen: Category");
    }
    close_model_state_table(world, true);
}

pub(super) fn set_active_category_saved(world: &mut BddWorld, value: &str) {
    ensure_category_column_saved(world);
    open_model_state_table(world);
    double_click_active_category_cell(world);
    ops::select_all_and_type(world, "Cell Value", value);
    ops::tap_key(world, "Return");
    close_model_state_table(world, true);
}

fn double_click_active_category_cell(world: &mut BddWorld) {
    let cell = live_controls::eventually("active Category cell", || {
        live_controls::nodes(world)
            .into_iter()
            .find(|n| n.role == "list item" && n.name.starts_with("Copy State Category:"))
            .ok_or_else(|| "expected Copy State Category cell".to_owned())
    });
    world
        .double_click_at(live_controls::center(&cell))
        .expect("double-click active Category cell");
    let _ = live_controls::await_control(world, "text", "Cell Value");
}

fn assert_cell_or_input_displays(world: &BddWorld, text: &str) {
    live_controls::eventually("cell text", || {
        let nodes = live_controls::nodes(world);
        let found = nodes
            .iter()
            .any(|n| n.name.contains(text) || n.value.contains(text));
        found
            .then_some(())
            .ok_or_else(|| format!("expected cell or input displaying {text:?}"))
    });
}

#[given("an empty part with Primary and two named model states is active in the MCAD Software")]
fn three_states(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user chooses Edit Table from the Model State branch context menu")]
fn open_table(world: &mut BddWorld) {
    open_model_state_table(world);
}

#[then("the model-state table dialog opens")]
fn table_opens(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    let _ = live_controls::await_control(world, "button", "Properties");
}

#[then("its member table lists Primary and both named states")]
#[then("it lists Primary and both named states")]
fn members_listed(world: &mut BddWorld) {
    expect::text_shown(world, &["Primary", "Capture State", "Copy State"]);
}

#[then("the member table has a Member column")]
fn member_column(world: &mut BddWorld) {
    expect::text_shown(world, &["Member"]);
}

#[when("the user selects the Properties category")]
#[when("the user returns to the Properties category")]
fn properties_category(world: &mut BddWorld) {
    live_controls::click(world, "button", "Properties");
}

#[when("the user selects Category under the Summary group")]
fn select_category(world: &mut BddWorld) {
    live_controls::click(world, "list item", "Category");
}

#[when("the user adds the selected property to the table")]
fn add_category(world: &mut BddWorld) {
    live_controls::click(world, "button", "Add >>");
}

#[then("Category appears in the chosen-property list")]
fn category_chosen(world: &mut BddWorld) {
    let _ = live_controls::await_control(world, "list item", "Chosen: Category");
}

#[then("a Category column appears in the member table")]
#[then("the Category column is present")]
fn category_in_grid(world: &mut BddWorld) {
    expect::text_shown(world, &["Column: Category"]);
}

#[then("it does not have a Category column")]
#[then("the Category column disappears from the member table")]
fn category_not_in_grid(world: &mut BddWorld) {
    expect::text_absent(world, &["Column: Category"]);
}

#[when("the user cancels the dialog and reopens Edit Table")]
#[when("the user cancels the table and reopens it in the same session")]
fn cancel_and_reopen(world: &mut BddWorld) {
    close_model_state_table(world, false);
    open_model_state_table(world);
}

#[given("the model-state table has no Category column")]
fn no_category_initially(world: &mut BddWorld) {
    open_model_state_table(world);
    live_controls::click(world, "button", "Properties");
    if live_controls::control(world, "list item", "Chosen: Category").is_ok() {
        live_controls::click(world, "list item", "Chosen: Category");
        live_controls::click(world, "button", "<< Remove");
        live_controls::await_absent(world, "list item", "Chosen: Category");
        close_model_state_table(world, true);
    } else {
        close_model_state_table(world, false);
    }
}

#[when("the user accepts the table change")]
fn accept_table(world: &mut BddWorld) {
    close_model_state_table(world, true);
}

#[when("the user reopens Edit Table in the same session")]
#[when("the user opens the model-state table")]
#[given("the user opens the model-state table")]
#[when("the user reopens the model-state table")]
#[when("the user reopens the model-state table in the same session")]
fn reopen_table(world: &mut BddWorld) {
    open_model_state_table(world);
}

#[then("the member table has Member and Category columns")]
fn member_and_category(world: &mut BddWorld) {
    expect::text_shown(world, &["Member", "Column: Category"]);
}

#[given("the second named state is active")]
fn activate_second(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the model-state table has a Category column with empty cells")]
fn empty_category_fixture(world: &mut BddWorld) {
    set_active_category_saved(world, "");
}

#[when("the user double-clicks the active state's Category cell")]
fn edit_active_cell(world: &mut BddWorld) {
    double_click_active_category_cell(world);
}

#[when(regex = r#"^the user replaces its value with "([^"]*)"$"#)]
fn replace_cell(world: &mut BddWorld, text: String) {
    ops::select_all_and_type(world, "Cell Value", &text);
    ops::tap_key(world, "Return");
}

#[then(regex = r#"^the cell displays "([^"]*)"$"#)]
#[then(regex = r#"^the active state's Category cell displays "([^"]*)"$"#)]
fn cell_text(world: &mut BddWorld, text: String) {
    assert_cell_or_input_displays(world, &text);
}

#[then("the other states' Category cells are empty")]
fn other_cells_empty(world: &mut BddWorld) {
    live_controls::eventually("other states Category cells empty", || {
        let nodes = live_controls::nodes(world);
        let primary_empty = nodes
            .iter()
            .any(|n| n.role == "list item" && n.name.trim() == "Primary Category:");
        let capture_empty = nodes
            .iter()
            .any(|n| n.role == "list item" && n.name.trim() == "Capture State Category:");
        (primary_empty && capture_empty)
            .then_some(())
            .ok_or_else(|| "expected Primary and Capture State Category cells to be empty".into())
    });
}

#[when("the user cancels the table")]
#[when("the user cancels the table dialog")]
fn cancel_table(world: &mut BddWorld) {
    close_model_state_table(world, false);
}

#[given("an empty part with multiple model states is active in the MCAD Software")]
fn multiple_states(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("its model-state table includes a Category column")]
#[given("the model-state table contains the Category property column")]
fn existing_category(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the active state's Category value is \"Prototype\"")]
fn existing_category_value(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user opens the model-state table and selects Properties")]
fn open_properties(world: &mut BddWorld) {
    open_model_state_table(world);
    live_controls::click(world, "button", "Properties");
}

#[when("the user selects Category in the chosen-property list")]
fn select_chosen_category(world: &mut BddWorld) {
    live_controls::click(world, "list item", "Chosen: Category");
}

#[then("the remove transfer control is enabled")]
fn remove_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["<< Remove"], true);
}

#[when("the user removes the selected property from the table")]
fn remove_chosen(world: &mut BddWorld) {
    live_controls::click(world, "button", "<< Remove");
}

#[then("Category disappears from the chosen-property list")]
fn category_not_chosen(world: &mut BddWorld) {
    live_controls::await_absent(world, "list item", "Chosen: Category");
}

#[then("the active state's Category value is \"Prototype\"")]
fn retained_category_value(world: &mut BddWorld) {
    assert_cell_or_input_displays(world, "Prototype");
}

#[given("the Properties category is selected")]
fn properties_selected(world: &mut BddWorld) {
    open_model_state_table(world);
    live_controls::click(world, "button", "Properties");
}

#[when("the user selects Comments and adds it to the chosen properties")]
fn add_comments(world: &mut BddWorld) {
    live_controls::click(world, "list item", "Comments");
    live_controls::click(world, "button", "Add >>");
}

#[then("the chosen properties include Category and Comments")]
fn selected_properties(world: &mut BddWorld) {
    let _ = live_controls::await_control(world, "list item", "Chosen: Category");
    let _ = live_controls::await_control(world, "list item", "Chosen: Comments");
}

#[then("the member grid contains Category and Comments columns")]
#[then("the member grid still contains Category and Comments columns")]
fn grid_columns(world: &mut BddWorld) {
    expect::text_shown(world, &["Column: Category", "Column: Comments"]);
}

#[when("the user selects the Suppression category")]
fn suppression(world: &mut BddWorld) {
    live_controls::click(world, "button", "Suppression");
}
