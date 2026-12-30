// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `model_state_table_params` (#4307).

use super::model_state_table_core::{close_model_state_table, open_model_state_table};
use super::{ops, table_window};
use crate::a11y::A11yNode;
use crate::steps::{
    expect,
    shell::{browser_tree::tree, live_controls, verify},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::ParameterInfo;

const MESSAGE: &str = "Model State Table Message";

/// The names of the members in the document, the Primary one first.
pub(super) fn expect_members(world: &BddWorld, wanted: &[&str]) {
    let rows = table_window::saved_table(world).rows.unwrap_or_default();
    let names: Vec<_> = rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, wanted, "members of the document");
}

fn parameters(world: &BddWorld) -> Vec<ParameterInfo> {
    let client = world.client().expect("wire client");
    let listed = client.parameters().list().expect("parameters.list");
    listed.parameters.unwrap_or_default()
}

/// The active member has this equation for the parameter.
pub(super) fn expect_parameter(world: &BddWorld, name: &str, equation: &str) {
    let parameters = parameters(world);
    let mut found = parameters.iter().filter(|it| it.name == name);
    let shown = found.next().map(|it| it.expression.as_str());
    assert_eq!(shown, Some(equation), "{name} in {parameters:?}");
}

/// The row of a member. A view of the branch below can have the same name.
fn member_row(world: &BddWorld, name: &str) -> Result<A11yNode, String> {
    let nodes = live_controls::nodes(world).into_iter();
    let mut rows = nodes.filter(|node| node.role == "tree item");
    let found = rows.find(|node| node.name == name || node.name.starts_with("View"));
    let found = found.filter(|node| node.name == name);
    found.ok_or_else(|| format!("member {name:?}: expected its row before the views"))
}

/// Double-click the row of a member in the Model Browser.
pub(super) fn activate_member(world: &mut BddWorld, name: &str) {
    let other = ["Copy State", "Capture State"][usize::from(name == "Copy State")];
    tree::set_open(world, ["Model State", other], true);
    let row = live_controls::eventually("member row at rest", || {
        let first = member_row(world, name)?;
        let is_still = member_row(world, name)?.bounds == first.bounds;
        is_still.then_some(first).ok_or_else(|| "it moves".into())
    });
    let place = live_controls::center(&row);
    world
        .double_click_at(place)
        .expect("double-click the member");
    live_controls::eventually("active member", || {
        let row = member_row(world, name)?;
        let message = || format!("expected a mark, got {row:?}");
        row.checked.then_some(()).ok_or_else(message)
    });
}

fn expect_extrusion_cells(world: &BddWorld, wanted: &[(&str, &str)]) {
    let column = table_window::extrusion(world);
    table_window::expect_cells(world, &column, wanted);
}

/// The document has the extrusion suppressed, or not, in these members. A member without its own
/// state has the base one.
pub(super) fn expect_saved_states(world: &BddWorld, wanted: &[(&str, bool)]) {
    let table = table_window::saved_table(world);
    let rows = table.rows.unwrap_or_default();
    let mut states = table.suppressions.into_iter().flatten();
    let state = states.next().expect("the states of the extrusion");
    let cells = state.cells.unwrap_or_default();
    for (member, is_suppressed) in wanted {
        let row = rows.iter().find(|row| row.name == *member);
        let row = row.unwrap_or_else(|| panic!("{member}: expected it in {rows:?}"));
        let own = cells.iter().find(|cell| cell.row == row.ref_);
        let own = own.and_then(|cell| cell.suppressed.as_deref());
        let shown = own.copied().unwrap_or(state.base);
        assert_eq!(shown, *is_suppressed, "{member} in {cells:?}");
    }
}

#[given("The MCAD Software has a part with three model-state members")]
#[given("The MCAD Software has a part with Primary, Capture State, and Copy State model states")]
fn given_three_member_prism(world: &mut BddWorld) {
    expect_members(world, &["Primary", "Capture State", "Copy State"]);
}

#[given("an extrusion has a length parameter d0 of 1 in")]
#[given("an extrusion has a length parameter d0 of 1 in in each state")]
fn given_length_parameter(world: &mut BddWorld) {
    expect_parameter(world, "d0", "1 in");
}

#[given("the model-state table does not include d0")]
#[given("the model-state table does not include d0 among its chosen parameters")]
fn given_no_parameter_column(world: &mut BddWorld) {
    let columns = table_window::saved_table(world).columns.unwrap_or_default();
    assert!(
        columns.is_empty(),
        "expected a table without columns, got {columns:?}"
    );
}

#[given("Copy State is active")]
fn given_copy_active(world: &mut BddWorld) {
    verify::active_model_state_contains(world, "Copy State");
}

#[when("selects d0 under the extrusion on the Parameters tab")]
fn choose_parameter(world: &mut BddWorld) {
    live_controls::click(world, "button", "Parameters");
    live_controls::click(world, "list item", "d0");
}

#[when("transfers d0 to the chosen parameters")]
fn transfer_parameter(world: &mut BddWorld) {
    live_controls::click(world, "button", "Add >>");
}

#[then("the chosen parameters include d0")]
#[then("d0 is listed among the chosen parameters")]
fn chosen_parameter(world: &mut BddWorld) {
    live_controls::click(world, "button", "Parameters");
    table_window::expect_column(world, "d0", true);
}

#[then("the grid has a d0 column showing 1 in for each member")]
fn initial_parameter_values(world: &mut BddWorld) {
    table_window::expect_cells(
        world,
        "d0",
        &[
            ("Primary", "1 in"),
            ("Capture State", "1 in"),
            ("Copy State", "1 in"),
        ],
    );
}

#[when("the user changes the Copy State d0 cell to 2 in")]
#[when("changes the Copy State d0 cell to 2 in")]
fn change_copy_parameter(world: &mut BddWorld) {
    table_window::write_cell(world, "Copy State", "d0", "2 in");
}

#[then("that cell displays 2 in")]
#[then("the Copy State d0 cell displays 2 in")]
#[then("the Copy State d0 cell still displays 2 in")]
fn copy_parameter_display(world: &mut BddWorld) {
    table_window::expect_cells(world, "d0", &[("Copy State", "2 in")]);
}

#[then("the other two d0 cells display 1 in")]
#[then("the Primary and Capture State d0 cells display 1 in")]
#[then("the Primary and Capture State d0 cells still display 1 in")]
fn other_parameter_display(world: &mut BddWorld) {
    let unchanged = [("Primary", "1 in"), ("Capture State", "1 in")];
    table_window::expect_cells(world, "d0", &unchanged);
}

#[when("the user cancels and reopens the model-state table")]
#[when("the user cancels and reopens the table")]
fn cancel_and_reopen(world: &mut BddWorld) {
    close_model_state_table(world, false);
    open_model_state_table(world);
}

#[then("d0 is absent from the chosen parameters")]
fn parameter_not_chosen(world: &mut BddWorld) {
    live_controls::click(world, "button", "Parameters");
    live_controls::await_absent(world, "list item", "Chosen: d0");
}

#[then("the grid has no d0 column")]
fn no_parameter_grid(world: &mut BddWorld) {
    table_window::expect_column(world, "d0", false);
}

#[when("adds d0 from the extrusion to the chosen parameters")]
fn add_parameter_from_feature(world: &mut BddWorld) {
    table_window::add_parameter(world, "d0");
}

#[when("accepts the table")]
fn accept_parameter_table(world: &mut BddWorld) {
    close_model_state_table(world, true);
}

#[when("reopens the model-state table")]
fn reopen_parameter_table(world: &mut BddWorld) {
    open_model_state_table(world);
}

#[then("the parameter tree displays d0 as 2 in")]
fn tree_displays_two_inches(world: &mut BddWorld) {
    table_window::expect_active_value(world, "d0", "2 in");
}

#[then("the parameter tree displays d0 as 1 in")]
fn tree_displays_one_inch(world: &mut BddWorld) {
    table_window::expect_active_value(world, "d0", "1 in");
}

#[when("the user closes the table and activates Primary")]
fn close_table_and_activate_primary(world: &mut BddWorld) {
    close_model_state_table(world, false);
    activate_member(world, "Primary");
}

#[given("The MCAD Software has a model-state table containing parameter d0")]
fn given_existing_parameter_table(world: &mut BddWorld) {
    open_model_state_table(world);
    table_window::expect_column(world, "d0", true);
}

#[given(
    "the d0 values for Primary, Capture State, and Copy State are 1 in, 1 in, and 2 in respectively"
)]
fn expected_member_parameter_values(world: &mut BddWorld) {
    expected_member_parameter_values_2(world);
}

#[then(
    "the d0 values for Primary, Capture State, and Copy State are 1 in, 1 in, and 2 in respectively"
)]
fn expected_member_parameter_values_2(world: &mut BddWorld) {
    table_window::expect_cells(
        world,
        "d0",
        &[
            ("Primary", "1 in"),
            ("Capture State", "1 in"),
            ("Copy State", "2 in"),
        ],
    );
}

#[when("the user selects d0 in the chosen parameters")]
fn select_chosen_parameter(world: &mut BddWorld) {
    live_controls::click(world, "list item", "Chosen: d0");
}

#[when("transfers it out of the chosen parameters")]
fn remove_chosen_parameter(world: &mut BddWorld) {
    live_controls::click(world, "button", "<< Remove");
}

#[then("d0 is absent from the chosen parameters and the grid")]
fn removed_parameter_is_hidden(world: &mut BddWorld) {
    table_window::expect_column(world, "d0", false);
}

#[then("d0 is present in the chosen parameters and the grid")]
fn restored_parameter_is_visible(world: &mut BddWorld) {
    table_window::expect_column(world, "d0", true);
}

#[given("The MCAD Software has a part with an extrusion suppressed in Primary and Capture State")]
fn suppressed_fixture(world: &mut BddWorld) {
    expect_saved_states(world, &[("Primary", true), ("Capture State", true)]);
}

#[given("the extrusion is computed in Copy State")]
fn copy_computed(world: &mut BddWorld) {
    expect_saved_states(world, &[("Copy State", false)]);
}

#[then("the extrusion column shows Suppress for Primary and Capture State")]
fn primary_and_capture_suppressed(world: &mut BddWorld) {
    let suppressed = [("Primary", "Suppress"), ("Capture State", "Suppress")];
    expect_extrusion_cells(world, &suppressed);
}

#[then("the extrusion column shows Compute for Copy State")]
fn copy_cell_computed(world: &mut BddWorld) {
    expect_extrusion_cells(world, &[("Copy State", "Compute")]);
}

#[when("the user edits the Primary extrusion cell")]
fn open_primary_cell(world: &mut BddWorld) {
    table_window::open_state_menu(world, "Primary");
}

#[then("the cell offers Compute and Suppress")]
fn choices_visible(world: &mut BddWorld) {
    table_window::expect_menu_rows(world, &["Compute", "Suppress"], true);
}

#[when("the user selects Compute")]
fn select_compute(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "Compute");
}

#[then("the Primary cell displays Compute")]
fn primary_computed(world: &mut BddWorld) {
    expect_extrusion_cells(world, &[("Primary", "Compute")]);
}

#[then("the Primary extrusion cell displays Suppress")]
fn primary_restored(world: &mut BddWorld) {
    expect_extrusion_cells(world, &[("Primary", "Suppress")]);
}

#[then("the other two extrusion values are unchanged")]
fn other_values(world: &mut BddWorld) {
    let others = [("Capture State", "Suppress"), ("Copy State", "Compute")];
    expect_extrusion_cells(world, &others);
}

#[given("The MCAD Software has an extrusion suppressed in Primary and computed in Copy State")]
fn apply_fixture(world: &mut BddWorld) {
    expect_saved_states(world, &[("Primary", true), ("Copy State", false)]);
}

#[given("the active view representation permits the extrusion's solid body to be visible")]
fn active_view_shows_solid(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "active_view_shows_solid");
}

#[when("changes the Primary extrusion cell to Compute")]
fn change_primary_to_compute(world: &mut BddWorld) {
    table_window::set_extrusion_state(world, "Primary", "Compute");
}

#[when("activates the Primary model state")]
fn activate_primary(world: &mut BddWorld) {
    activate_member(world, "Primary");
}

#[then("the solid produced by the extrusion is visible")]
#[then("the solid is visible again")]
fn solid_is_visible(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "solid_is_visible");
}

#[then("the Primary extrusion cell displays Compute")]
fn primary_value_is_compute(world: &mut BddWorld) {
    expect_extrusion_cells(world, &[("Primary", "Compute")]);
}

#[when("the user changes the Primary extrusion cell to Suppress and accepts the table")]
fn suppress_primary_and_accept(world: &mut BddWorld) {
    table_window::set_extrusion_state(world, "Primary", "Suppress");
    close_model_state_table(world, true);
}

#[given("The MCAD Software has a model-state table containing the length parameter d0")]
fn parameter_table(world: &mut BddWorld) {
    given_existing_parameter_table(world);
}

#[given("no parameter named abc exists in the part")]
fn no_abc_parameter(world: &mut BddWorld) {
    let parameters = parameters(world);
    let has_abc = parameters.iter().any(|it| it.name == "abc");
    assert!(!has_abc, "expected no parameter abc, got {parameters:?}");
}

#[when("the user replaces the active member d0 value with \"abc\" and presses Enter")]
fn enter_invalid_equation(world: &mut BddWorld) {
    table_window::write_cell(world, "Copy State", "d0", "abc");
}

#[then("the d0 cell displays \"abc\" with a yellow background")]
#[then("the yellow d0 cell remains visible")]
fn equation_is_yellow(world: &mut BddWorld) {
    table_window::expect_cells(world, "d0", &[("Copy State", "abc")]);
    table_window::expect_fault(world, "Unevaluable", 1);
}

#[when("the user selects Verify")]
fn verify(world: &mut BddWorld) {
    ops::click_control(world, "Verify");
}

#[then("no separate message is displayed")]
fn no_message(world: &mut BddWorld) {
    live_controls::await_absent(world, "dialog", MESSAGE);
}

#[when("the user selects OK")]
fn accept(world: &mut BddWorld) {
    ops::click_control(world, "OK");
}

#[then(
    "a message reports an error in the table and identifies the unevaluable d0 equation \"abc\""
)]
fn error_message(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["error in the table", "\"abc\" of d0 in Copy State"],
    );
}

#[when("the user dismisses the message")]
fn dismiss_message(world: &mut BddWorld) {
    live_controls::click(world, "button", "OK");
    live_controls::await_absent(world, "dialog", MESSAGE);
}

#[then("the model-state table remains open with \"abc\" in the d0 cell")]
fn table_still_open(world: &mut BddWorld) {
    let _ = live_controls::await_control(world, "button", "Verify");
    table_window::expect_cells(world, "d0", &[("Copy State", "abc")]);
}

#[then("the table closes without accepting the entry")]
fn entry_was_discarded(world: &mut BddWorld) {
    live_controls::await_absent(world, "button", "Verify");
    expect_parameter(world, "d0", "1 in");
}
