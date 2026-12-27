// SPDX-License-Identifier: GPL-2.0-only
//! The cells of the member table of iPart Author. The name of a cell is the title of its column.

use crate::{a11y::A11yNode, steps::part::shared::wait_for_widgets, world::BddWorld};

/// The cells below the title `column`, from the first member to the last one. A tab, a source, or a
/// row of the browser can have the same name; only a cell is a field or a list.
fn cells<'a>(nodes: &'a [A11yNode], column: &str) -> Vec<&'a A11yNode> {
    let is_cell = |node: &&A11yNode| {
        let holds_value = ["text", "entry", "list item", "menu item", "combo box"];
        node.name == column && holds_value.contains(&node.role.as_str())
    };
    nodes.iter().filter(is_cell).collect()
}

/// Wait until the column has exactly these values, one for each member.
pub(super) fn wait_for_column(world: &BddWorld, column: &str, values: &[&str]) {
    let shown = |nodes: &[A11yNode]| {
        let cells = cells(nodes, column);
        let shown = cells.iter().map(|cell| cell.value.as_str());
        shown.eq(values.iter().copied()).then_some(())
    };
    wait_for_widgets(world, &format!("column {column:?} with {values:?}"), shown);
}

/// Wait until the table has no column with this title.
pub(super) fn wait_for_no_column(world: &BddWorld, column: &str) {
    let absent = |nodes: &[A11yNode]| {
        let has_table = !cells(nodes, "Member").is_empty();
        (has_table && cells(nodes, column).is_empty()).then_some(())
    };
    wait_for_widgets(world, &format!("a table without {column:?}"), absent);
}

/// The place on the screen of the last cell of `column` whose value ends with `ending`.
pub(super) fn cell_center(world: &BddWorld, column: &str, ending: &str) -> [i16; 2] {
    let found = |nodes: &[A11yNode]| {
        let cells = cells(nodes, column);
        let cell = cells.iter().rfind(|cell| cell.value.ends_with(ending));
        cell.and_then(|cell| cell.center())
    };
    wait_for_widgets(world, &format!("a {column:?} cell with {ending:?}"), found)
}
