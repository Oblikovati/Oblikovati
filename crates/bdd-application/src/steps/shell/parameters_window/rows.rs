// SPDX-License-Identifier: GPL-2.0-only
//! The cells of a row of the Parameters window.

use crate::a11y::A11yNode;
use crate::steps::shell::live_controls;
use crate::world::BddWorld;

/// Two cells with a smaller vertical distance than this are in the same row.
const ROW: i16 = 8;

/// The field with the name of the parameter. A row that is out of view has no area.
///
/// # Example
/// `let name = rows::name_cell(&nodes, "width")?;`
pub(in crate::steps::shell) fn name_cell<'a>(
    nodes: &'a [A11yNode],
    parameter: &str,
) -> Result<&'a A11yNode, String> {
    let mut fields = nodes.iter().filter(|node| node.name == "Name");
    let found = fields.find(|node| node.value == parameter && node.bounds.is_some());
    found.ok_or_else(|| format!("expected the parameter {parameter:?} in {:?}", names(nodes)))
}

/// The names of all rows in view, from the top to the bottom. The title of the column has no value.
pub(super) fn names(nodes: &[A11yNode]) -> Vec<String> {
    let mut found: Vec<_> = nodes.iter().filter(|node| node.name == "Name").collect();
    found.retain(|node| node.bounds.is_some() && !node.value.is_empty());
    found.sort_by_key(|node| middle(node));
    found.into_iter().map(|node| node.value.clone()).collect()
}

/// A control in the row of the parameter: Equation, Comment, Key, or Export.
///
/// # Example
/// `let equation = rows::cell(&nodes, "d0", "Equation")?;`
pub(in crate::steps::shell) fn cell<'a>(
    nodes: &'a [A11yNode],
    parameter: &str,
    column: &str,
) -> Result<&'a A11yNode, String> {
    let row = middle(name_cell(nodes, parameter)?);
    let mut cells = nodes.iter().filter(|node| node.name == column);
    let own = cells.find(|node| node.bounds.is_some() && (middle(node) - row).abs() < ROW);
    own.ok_or_else(|| format!("{parameter}: expected a cell {column:?}"))
}

/// The labels of the row, from the left to the right: the users, the unit, the nominal value,
/// the model value, and the tolerance. An empty label is not in the list.
pub(in crate::steps::shell) fn labels(
    nodes: &[A11yNode],
    parameter: &str,
) -> Result<Vec<String>, String> {
    let row = middle(name_cell(nodes, parameter)?);
    let mut found: Vec<_> = nodes.iter().filter(|node| node.role == "label").collect();
    found.retain(|node| node.bounds.is_some() && (middle(node) - row).abs() < ROW);
    found.sort_by_key(|node| live_controls::center(node)[0]);
    Ok(found.into_iter().map(|node| node.name.clone()).collect())
}

pub(super) fn await_cell(world: &BddWorld, parameter: &str, column: &str) -> A11yNode {
    live_controls::eventually("cell of the Parameters window", || {
        let nodes = live_controls::nodes(world);
        match column {
            "Name" => name_cell(&nodes, parameter).cloned(),
            column => cell(&nodes, parameter, column).cloned(),
        }
    })
}

fn middle(node: &A11yNode) -> i16 {
    live_controls::center(node)[1]
}
