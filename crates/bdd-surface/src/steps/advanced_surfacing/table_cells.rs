// SPDX-License-Identifier: GPL-2.0-only
//! The cells of a table in an open tool panel. The title of a column is the name of its cells, thus
//! the value in the first column finds the row (#4405).

use super::shared::click_ui_widget;
use crate::{
    a11y::A11yNode, input_actions::KEYSYM_CONTROL_L, steps::part::panel_scroll::reveal,
    wait::wait_for, world::BddWorld,
};
use std::time::Duration;

/// A table shows a new row, or a new value, some frames after the input.
const CELL_TIME: Duration = Duration::from_secs(10);

/// The cells of a table column, from the top to the bottom.
fn cells(world: &BddWorld, title: &str) -> Vec<A11yNode> {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let is_cell = |node: &A11yNode| node.role == "text" && node.name == title;
    let mut cells: Vec<_> = nodes.into_iter().filter(is_cell).collect();
    cells.sort_by_key(|node| node.bounds.map(|[_, top, ..]| top));
    cells
}

/// Wait until the second column has a cell that fulfils `wanted` in the row with the value `at`.
///
/// # Example
/// `row_cell(world, ["Position", "Radius"], "0.5", |shown| shown == "3 mm");`
pub(super) fn row_cell(
    world: &BddWorld,
    titles: [&str; 2],
    at: &str,
    wanted: impl Fn(&str) -> bool,
) -> A11yNode {
    let found = wait_for(CELL_TIME, || {
        let [first, second] = titles.map(|title| cells(world, title));
        let row = first.iter().position(|cell| cell.value == at)?;
        let cell = second.get(row)?.clone();
        wanted(&cell.value).then_some(cell)
    });
    found.unwrap_or_else(|| {
        let shown = titles.map(|title| cells(world, title));
        panic!("expected a row {at} in {titles:?}, got {shown:?}")
    })
}

/// Click `button`, which adds the row with the value `at`, and type `value` in its second cell.
///
/// # Example
/// `add_row(world, "Add Position", ["Position", "Radius"], ["0.5", "3 mm"]);`
pub(super) fn add_row(
    world: &mut BddWorld,
    button: &str,
    titles: [&str; 2],
    [at, value]: [&str; 2],
) {
    reveal(world, button);
    click_ui_widget(world, button);
    let cell = row_cell(world, titles, at, |_| true);
    let place = cell.center().expect("a cell on the screen");
    world.click_at(place).expect("click the cell");
    world
        .key_combo(&[KEYSYM_CONTROL_L], u32::from(b'a'))
        .expect("select the text");
    world.type_text(value).expect("type the value");
    row_cell(world, titles, at, |shown| shown == value);
}
