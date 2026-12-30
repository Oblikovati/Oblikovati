// SPDX-License-Identifier: GPL-2.0-only
//! What a user does and reads in the window of the model-state table (#4429).

use super::{model_state_table_core::open_model_state_table, ops};
use crate::a11y::A11yNode;
use crate::steps::{drawing::frame_probe::colors_at, shell::live_controls};
use crate::world::BddWorld;
use oblikovati_api::{json::EmptyObject, wire::ModelStateTableView};

const CELL_FIELD: &str = "Cell Value";

/// The table of the document, which does not have the edits of the open window.
pub(super) fn saved_table(world: &BddWorld) -> ModelStateTableView {
    let client = world.client().expect("wire client");
    let table = client.model_states().get_table(&EmptyObject::default());
    table.expect("modelStates.getTable should succeed")
}

/// The name of the extrusion, which is also the name of its suppression column.
pub(super) fn extrusion(world: &BddWorld) -> String {
    let features = saved_table(world).available_features.unwrap_or_default();
    let mut names = features.into_iter().map(|feature| feature.name);
    let found = names.find(|name| name.starts_with("Extru"));
    found.expect("expected an extrusion in the features of the table")
}

/// The cell of a member in a column, and the text that it shows.
fn cell(world: &BddWorld, member: &str, column: &str) -> Result<(A11yNode, String), String> {
    let start = format!("{member} {column}:");
    let mut nodes = live_controls::nodes(world).into_iter();
    let found = nodes.find_map(|node| {
        let text = node.name.strip_prefix(&start)?.trim().to_owned();
        (node.role == "list item").then_some((node, text))
    });
    found.ok_or_else(|| format!("cell {start:?}: expected it in the table"))
}

/// The cell of each member shows its text.
///
/// # Example
/// `expect_cells(world, "d0", &[("Primary", "1 in"), ("Copy State", "2 in")])`
pub(super) fn expect_cells(world: &BddWorld, column: &str, wanted: &[(&str, &str)]) {
    live_controls::eventually("cells of the table", || {
        for (member, text) in wanted {
            let shown = cell(world, member, column)?.1;
            if shown != *text {
                return Err(format!(
                    "{member} {column}: expected {text:?}, got {shown:?}"
                ));
            }
        }
        Ok(())
    });
}

fn still_cell(world: &BddWorld, member: &str, column: &str) -> A11yNode {
    let shown = live_controls::eventually("cell of the table", || cell(world, member, column));
    live_controls::still_control(world, "list item", &shown.0.name)
}

/// Write a text in a cell and press Enter.
pub(super) fn write_cell(world: &mut BddWorld, member: &str, column: &str, text: &str) {
    let cell = still_cell(world, member, column);
    write_in(world, &cell, text);
    expect_cells(world, column, &[(member, text)]);
}

/// Write the name of a member; the active one has a mark after its name.
pub(super) fn rename_member(world: &mut BddWorld, member: &str, name: &str) {
    let cell = live_controls::still_control(world, "list item", member);
    write_in(world, &cell, name);
}

fn write_in(world: &mut BddWorld, cell: &A11yNode, text: &str) {
    let place = live_controls::center(cell);
    world.double_click_at(place).expect("double-click the cell");
    let _ = live_controls::await_control(world, "text", CELL_FIELD);
    ops::select_all_and_type(world, CELL_FIELD, text);
    ops::tap_key(world, "Return");
    live_controls::await_absent(world, "text", CELL_FIELD);
}

/// Open the two choices of a suppression cell.
pub(super) fn open_state_menu(world: &mut BddWorld, member: &str) {
    let column = extrusion(world);
    let cell = still_cell(world, member, &column);
    live_controls::click_node(world, &cell);
    let _ = live_controls::await_menu_row(world, "Compute");
}

pub(super) fn set_extrusion_state(world: &mut BddWorld, member: &str, state: &str) {
    open_state_menu(world, member);
    live_controls::click_menu_row(world, state);
    let column = extrusion(world);
    expect_cells(world, &column, &[(member, state)]);
}

/// Put a parameter in the chosen list of the open table, as a user does.
pub(super) fn add_parameter(world: &mut BddWorld, name: &str) {
    open_model_state_table(world);
    live_controls::click(world, "button", "Parameters");
    if live_controls::control(world, "list item", &chosen(name)).is_ok() {
        return;
    }
    live_controls::click(world, "list item", name);
    live_controls::click(world, "button", "Add >>");
    expect_column(world, name, true);
}

fn chosen(name: &str) -> String {
    format!("Chosen: {name}")
}

/// A column has a row in the chosen list and a head in the grid; without one it has none.
pub(super) fn expect_column(world: &BddWorld, name: &str, is_there: bool) {
    for shown in [chosen(name), format!("Column: {name}")] {
        if is_there {
            let _ = live_controls::await_control(world, "list item", &shown);
        } else {
            live_controls::await_absent(world, "list item", &shown);
        }
    }
}

/// The parameter list shows the value of the active member.
pub(super) fn expect_active_value(world: &mut BddWorld, parameter: &str, value: &str) {
    live_controls::click(world, "button", "Parameters");
    live_controls::eventually("value in the parameter list", || {
        let row = live_controls::control(world, "list item", parameter)?;
        let message = || format!("{parameter}: expected {value:?}, got {:?}", row.value);
        (row.value == value).then_some(()).ok_or_else(message)
    });
}

/// The members from the first row to the last one.
pub(super) fn member_rows(world: &BddWorld) -> Vec<String> {
    let nodes = live_controls::nodes(world);
    let row = |number: usize| {
        let name = format!("Row {number}");
        let mut nodes = nodes.iter();
        nodes.find(|node| node.role == "list item" && node.name == name)
    };
    let rows = (1..).map_while(row);
    rows.map(|node| node.value.clone()).collect()
}

pub(super) fn expect_member_rows(world: &BddWorld, wanted: &[&str]) {
    live_controls::eventually("member rows of the table", || {
        let rows = member_rows(world);
        let message = || format!("expected {wanted:?}, got {rows:?}");
        (rows == wanted).then_some(()).ok_or_else(message)
    });
}

/// Open the menu of the number of a member row.
pub(super) fn open_row_menu(world: &mut BddWorld, member: &str) {
    let rows = member_rows(world);
    let index = rows.iter().position(|row| row == member);
    let index = index.unwrap_or_else(|| panic!("member {member:?}: expected it in {rows:?}"));
    let row = live_controls::still_control(world, "list item", &format!("Row {}", index + 1));
    open_menu_at(world, &row);
}

pub(super) fn open_column_menu(world: &mut BddWorld, column: &str) {
    let head = live_controls::still_control(world, "list item", &format!("Column: {column}"));
    open_menu_at(world, &head);
}

pub(super) fn open_cell_menu(world: &mut BddWorld, member: &str, column: &str) {
    let cell = still_cell(world, member, column);
    open_menu_at(world, &cell);
}

fn open_menu_at(world: &mut BddWorld, node: &A11yNode) {
    let place = live_controls::center(node);
    world.right_click_at(place).expect("right-click the table");
}

/// Each row of the open menu is available, or is not.
pub(super) fn expect_menu_rows(world: &BddWorld, names: &[&str], is_free: bool) {
    for name in names {
        live_controls::eventually("row of the table menu", || {
            let row = live_controls::menu_row(world, name)?;
            let message = || format!("expected enabled = {is_free}, got {row:?}");
            (row.enabled == is_free).then_some(()).ok_or_else(message)
        });
    }
}

/// The cell tells its fault, and its background is yellow.
pub(super) fn expect_fault(world: &mut BddWorld, fault: &str, count: usize) {
    let cells = live_controls::eventually("cells with a fault", || {
        let mut nodes = live_controls::nodes(world);
        nodes.retain(|node| node.role == "list item" && node.value == fault);
        let message = || format!("expected {count} with {fault:?}, got {nodes:?}");
        (nodes.len() == count)
            .then(|| nodes.clone())
            .ok_or_else(message)
    });
    for cell in cells {
        expect_background(world, &cell, "yellow", |[r, g, b]| {
            r > 220 && g > 200 && b < 150
        });
    }
}

/// The name cell of the active member is pale green.
pub(super) fn expect_active_row(world: &mut BddWorld, member: &str) {
    let name = format!("{member} (Active)");
    let cell = live_controls::still_control(world, "list item", &name);
    assert_eq!(cell.value, "Active member", "{name}");
    expect_background(world, &cell, "pale green", |[r, g, b]| {
        g > 200 && r < g - 20 && b < g - 20 && r > 150
    });
}

fn expect_background(
    world: &mut BddWorld,
    cell: &A11yNode,
    name: &str,
    is_color: impl Fn([u8; 3]) -> bool,
) {
    let place = cell.bounds.expect("a cell with an area");
    let colors = colors_at(world, place);
    let has_color = colors.iter().any(|color| is_color(*color));
    assert!(has_color, "{}: expected {name} in {colors:?}", cell.name);
}
