// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `model_state_table_edits` (#4307).

use super::model_state_table_core::{close_model_state_table, open_model_state_table};
use super::model_state_table_params::{activate_member, expect_members};
use super::model_states_features::assert_extrusion_suppressed;
use super::{ops, parameter_rows::expect_parameter_row, table_window};
use crate::steps::{expect, shell::live_controls, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::ExecuteCommandArgs;

const SUM: &str = "1 in + 0.5 in";
/// The name that the table gives to an inserted row.
const GENERATED: &str = "Model State1";

/// The equation that a member has in the document; one without its own equation has the base one.
fn saved_expression(world: &BddWorld, member: &str, parameter: &str) -> String {
    let table = table_window::saved_table(world);
    let rows = table.rows.unwrap_or_default();
    let choices = table.available_parameters.unwrap_or_default();
    let row = rows.iter().find(|row| row.name == member);
    let choice = choices.iter().find(|it| it.name == parameter);
    let (row, choice) = row.zip(choice).expect("the member and the parameter");
    let mut columns = table.parameters.into_iter().flatten();
    let column = columns.find(|it| it.parameter_id == choice.id);
    let column = column.expect("the values of the parameter");
    let mut cells = column.cells.into_iter().flatten();
    let own = cells.find(|cell| cell.row == row.ref_);
    let own = own.and_then(|cell| cell.expression);
    own.map_or(column.base, |own| *own)
}

#[given("The MCAD Software has a model-state table containing length parameter d0")]
fn table_with_inch_parameter(world: &mut BddWorld) {
    open_model_state_table(world);
    table_window::expect_column(world, "d0", true);
}

#[given("the Primary and Capture State d0 values are 1 in")]
fn inherited_values(world: &mut BddWorld) {
    let inherited = [("Primary", "1 in"), ("Capture State", "1 in")];
    table_window::expect_cells(world, "d0", &inherited);
}

#[when("the user enters \"1 in + 0.5 in\" in the Copy State d0 cell")]
fn set_expression(world: &mut BddWorld) {
    table_window::write_cell(world, "Copy State", "d0", SUM);
}

#[when("accepts and reopens the model-state table")]
#[when("accepts and reopens the table")]
fn accept_and_reopen(world: &mut BddWorld) {
    close_model_state_table(world, true);
    open_model_state_table(world);
}

#[then("the Copy State d0 cell displays the entered arithmetic expression")]
fn cell_expression(world: &mut BddWorld) {
    table_window::expect_cells(world, "d0", &[("Copy State", SUM)]);
}

#[then("the parameter tree displays the active member expression")]
fn tree_expression_matches(world: &mut BddWorld) {
    table_window::expect_active_value(world, "d0", SUM);
}

#[when("the user closes the table and opens Parameters")]
fn open_parameters(world: &mut BddWorld) {
    close_model_state_table(world, false);
    open_parameter_editor(world);
}

#[then("d0 has nominal and model values of 1.5 in")]
fn nominal_and_model_values(world: &mut BddWorld) {
    expect_parameter_row(world, SUM, 38.1);
}

#[given("The MCAD Software has a Primary model state with d0 set to 1 in")]
fn primary_parameter_fixture(world: &mut BddWorld) {
    let member = saved_expression(world, "Primary", "d0");
    assert_eq!(member, "1 in", "Primary d0");
}

#[given("Copy State has d0 set to \"1 in + 0.5 in\"")]
fn copy_expression_fixture(world: &mut BddWorld) {
    let member = saved_expression(world, "Copy State", "d0");
    assert_eq!(member, SUM, "Copy State d0");
}

#[when("the user opens Parameters")]
#[when("opens Parameters again")]
fn open_parameter_editor(world: &mut BddWorld) {
    let id = "Manage.Parameters".into();
    let client = world.client().expect("wire client");
    let opened = client.commands().execute(&ExecuteCommandArgs { id });
    opened.expect("commands.execute(Manage.Parameters)");
    expect::panel_open(world, &["Parameters"], true);
}

#[then("d0 shows the arithmetic equation and nominal and model values of 1.5 in")]
fn copy_parameter_values(world: &mut BddWorld) {
    expect_parameter_row(world, SUM, 38.1);
}

#[when("the user closes Parameters and activates Primary")]
fn activate_primary(world: &mut BddWorld) {
    live_controls::click(world, "button", "Done");
    activate_member(world, "Primary");
}

#[then("d0 shows equation 1 in and nominal and model values of 1 in")]
fn primary_parameter_values(world: &mut BddWorld) {
    expect_parameter_row(world, "1 in", 25.4);
}

#[given("the user creates a fourth model state named Model State1 and reactivates Copy State")]
fn create_and_leave_fourth_member(world: &mut BddWorld) {
    let _ = ops::ensure_named_model_state(world, "Model State1", false);
    let _ = ops::ensure_named_model_state(world, "Copy State", true);
}

#[given("the user renames Model State1 to Table Variant")]
fn rename_fourth_member_fixture(world: &mut BddWorld) {
    open_model_state_table(world);
    table_window::rename_member(world, "Model State1", "Table Variant");
    close_model_state_table(world, true);
}

#[given("The MCAD Software has a model-state table with members Capture State and Model State1")]
fn duplicate_fixture(world: &mut BddWorld) {
    let members = ["Primary", "Capture State", "Copy State", "Model State1"];
    table_window::expect_member_rows(world, &members);
}

#[given("The MCAD Software has an active Copy State and an inactive Model State1")]
fn rename_fixture(world: &mut BddWorld) {
    verify::active_model_state_contains(world, "Copy State");
    expect_members(
        world,
        &["Primary", "Capture State", "Copy State", "Model State1"],
    );
}

#[given("The MCAD Software has an active Copy State and an inactive Table Variant")]
fn empty_fixture(world: &mut BddWorld) {
    verify::active_model_state_contains(world, "Copy State");
    expect_members(
        world,
        &["Primary", "Capture State", "Copy State", "Table Variant"],
    );
}

#[given("no model state is named Table Variant")]
fn no_variant(world: &mut BddWorld) {
    let rows = table_window::saved_table(world).rows.unwrap_or_default();
    let has_variant = rows.iter().any(|row| row.name == "Table Variant");
    assert!(!has_variant, "expected no Table Variant, got {rows:?}");
}

#[when("the user changes the Model State1 member cell to \"Capture State\" and presses Enter")]
fn duplicate_name(world: &mut BddWorld) {
    table_window::rename_member(world, "Model State1", "Capture State");
}

#[when("changes the Model State1 member cell to \"Table Variant\"")]
fn rename(world: &mut BddWorld) {
    table_window::rename_member(world, "Model State1", "Table Variant");
}

#[when("clears the Table Variant member name and presses Enter")]
fn clear_name(world: &mut BddWorld) {
    table_window::rename_member(world, "Table Variant", "");
}

#[then("both matching member-name cells are highlighted yellow")]
#[then("the table remains open with both duplicate names highlighted")]
fn duplicate_highlights(world: &mut BddWorld) {
    let _ = live_controls::await_control(world, "button", "Verify");
    table_window::expect_fault(world, "Duplicate name", 2);
}

#[then("the empty member cell is highlighted yellow")]
fn empty_highlight(world: &mut BddWorld) {
    table_window::expect_fault(world, "Empty name", 1);
}

#[then(
    "a warning identifies the duplicate name and says duplicates will be removed if the user continues"
)]
fn duplicate_warning(world: &mut BddWorld) {
    let warning = [
        "the name \"Capture State\"",
        "Duplicates will be removed if you continue",
    ];
    expect::text_shown(world, &warning);
}

#[then("the warning offers Yes and No")]
fn warning_options(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Yes", "No"], true);
}

#[then("a message says \"Could not create\"")]
fn empty_warning(world: &mut BddWorld) {
    expect::text_shown(world, &["Could not create"]);
}

#[when("the user cancels the message")]
fn cancel_warning(world: &mut BddWorld) {
    live_controls::click(world, "button", "Cancel");
}

#[when("the user accepts the table")]
fn accept(world: &mut BddWorld) {
    close_model_state_table(world, true);
}

#[then("the table closes without accepting the rename")]
fn rename_cancelled(world: &mut BddWorld) {
    live_controls::await_absent(world, "button", "Verify");
    expect_members(
        world,
        &["Primary", "Capture State", "Copy State", "Model State1"],
    );
}

#[then("the model browser shows Table Variant in place of Model State1")]
fn variant_visible(world: &mut BddWorld) {
    variant_visible_2(world);
    expect::browser_rows(world, &["Model State1"], false);
}

#[then("the browser still shows Table Variant")]
fn variant_visible_2(world: &mut BddWorld) {
    ops::ensure_model_state_branch_open(world);
    expect::browser_rows(world, &["Table Variant"], true);
}

#[then("the model-state table closes")]
fn table_closed(world: &mut BddWorld) {
    live_controls::await_absent(world, "button", "Verify");
}

#[given(
    "The MCAD Software has a model-state table with Primary, Capture State, and Copy State in that order"
)]
#[given(
    "The MCAD Software has a model-state table with Capture State followed by active Copy State"
)]
fn given_suppressed_rows(world: &mut BddWorld) {
    expect_members(world, &["Primary", "Capture State", "Copy State"]);
}

#[given("Capture State has extrusion status Suppress and d0 value 1 in")]
fn capture_values(world: &mut BddWorld) {
    let column = table_window::extrusion(world);
    table_window::expect_cells(world, &column, &[("Capture State", "Suppress")]);
    table_window::expect_cells(world, "d0", &[("Capture State", "1 in")]);
}

#[given("the extrusion is suppressed in Capture State and computed in Copy State")]
fn capture_and_copy_values(world: &mut BddWorld) {
    open_model_state_table(world);
    let column = table_window::extrusion(world);
    let states = [("Capture State", "Suppress"), ("Copy State", "Compute")];
    table_window::expect_cells(world, &column, &states);
}

#[when("the user opens the context menu on the Capture State row number")]
fn open_capture_row_menu(world: &mut BddWorld) {
    table_window::open_row_menu(world, "Capture State");
}

#[then("Insert Row and Delete Row are available")]
fn row_actions_available(world: &mut BddWorld) {
    table_window::expect_menu_rows(world, &["Insert Row", "Delete Row"], true);
}

#[then("the default-row, parameter-range and column commands appear disabled")]
fn row_other_actions_disabled(world: &mut BddWorld) {
    let others = [
        "Set As Default Row",
        "Specify Parameter Range",
        "Delete Column",
        "Custom Parameter Column",
    ];
    table_window::expect_menu_rows(world, &others, false);
}

#[when("the user chooses Insert Row")]
fn choose_insert_row(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "Insert Row");
}

#[when("the user inserts a row after Capture State")]
fn insert_capture_row(world: &mut BddWorld) {
    open_capture_row_menu(world);
    choose_insert_row(world);
    generated_row_position(world);
}

#[then("a generated member row appears immediately after Capture State")]
fn generated_row_position(world: &mut BddWorld) {
    let members = ["Primary", "Capture State", GENERATED, "Copy State"];
    table_window::expect_member_rows(world, &members);
}

#[then("the new row shows extrusion status Suppress and d0 value 1 in")]
fn generated_row_values(world: &mut BddWorld) {
    let column = table_window::extrusion(world);
    table_window::expect_cells(world, &column, &[(GENERATED, "Suppress")]);
    table_window::expect_cells(world, "d0", &[(GENERATED, "1 in")]);
}

#[then("only the original three member rows are shown in their original order")]
fn original_rows_restored(world: &mut BddWorld) {
    let members = ["Primary", "Capture State", "Copy State"];
    table_window::expect_member_rows(world, &members);
}

#[when("accepts the model-state table")]
fn accept_inserted_row(world: &mut BddWorld) {
    close_model_state_table(world, true);
}

#[then("the generated member appears between Capture State and Copy State in the model browser")]
fn generated_browser_position(world: &mut BddWorld) {
    ops::ensure_model_state_branch_open(world);
    let top = |name: &str| {
        let row = live_controls::still_control(world, "tree item", name);
        live_controls::center(&row)[1]
    };
    let places = ["Capture State", GENERATED, "Copy State"].map(top);
    assert!(places.is_sorted(), "rows of the members: {places:?}");
}

#[then("Copy State remains active")]
fn copy_stays_active(world: &mut BddWorld) {
    verify::active_model_state_contains(world, "Copy State");
}

#[when("the user activates the generated member")]
fn activate_generated(world: &mut BddWorld) {
    activate_member(world, GENERATED);
}

#[then("the generated member is marked active")]
fn generated_is_active(world: &mut BddWorld) {
    verify::active_model_state_contains(world, GENERATED);
}

#[then("the extrusion row is struck through")]
fn generated_extrusion_suppressed(world: &mut BddWorld) {
    assert_extrusion_suppressed(world, true);
}

#[then("the solid is absent from the viewport")]
fn generated_solid_absent(world: &mut BddWorld) {
    expect::solid_count(world, 0);
}
