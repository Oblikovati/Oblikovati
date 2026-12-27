// SPDX-License-Identifier: GPL-2.0-only
//! The table of the Bill of Materials as the user sees it: heads, cells, and scroll position.

use crate::{
    a11y::A11yNode, steps::assembly::helpers::wait_for_widget, wait::wait_for, world::BddWorld,
};
use std::time::Duration;

const SETTLE_TIME: Duration = Duration::from_secs(3);
/// The left edges of a head and of its cells can differ by a rounded pixel.
const SAME_EDGE: i16 = 2;

/// The heads and the cells are the list items below "Cell Value:".
fn cells(world: &BddWorld) -> Vec<([i16; 4], String)> {
    let nodes = world.query_widgets().expect("query the table");
    let field = |node: &&A11yNode| node.name == "Cell Value:" && node.role != "label";
    let field = nodes.iter().find(field).and_then(|node| node.bounds);
    let top = field.expect("the field Cell Value: is on the screen")[1];
    let cells = nodes.into_iter().filter(|node| node.role == "list item");
    let cells = cells.filter_map(|node| Some((node.bounds?, node.name)));
    cells.filter(|(bounds, _)| bounds[1] > top).collect()
}

/// The area of the head `name`; `None` when it is not in the visible part of the table.
pub(super) fn head(world: &BddWorld, name: &str) -> Option<[i16; 4]> {
    let mut cells = cells(world).into_iter();
    cells
        .find(|(_, text)| text == name)
        .map(|(bounds, _)| bounds)
}

/// Wait until the head is on the screen; a new table has no areas in its first frame.
pub(super) fn wait_for_head(world: &BddWorld, name: &str) -> [i16; 4] {
    let found = wait_for(SETTLE_TIME, || head(world, name));
    found.unwrap_or_else(|| panic!("the column {name:?} has no head"))
}

/// The visible texts below the head `name`, from the first row.
pub(super) fn column(world: &BddWorld, name: &str) -> Vec<String> {
    let head = wait_for_head(world, name);
    let mut below: Vec<_> = cells(world)
        .into_iter()
        .filter(|(at, _)| (at[0] - head[0]).abs() <= SAME_EDGE && at[1] > head[1])
        .collect();
    below.sort_by_key(|(at, _)| at[1]);
    below.into_iter().map(|(_, text)| text).collect()
}

/// Wait until the column has exactly these texts.
pub(super) fn assert_column(world: &BddWorld, name: &str, expected: &[&str]) {
    let mut last = Vec::new();
    let reached = wait_for(SETTLE_TIME, || {
        last = column(world, name);
        (last == expected).then_some(())
    });
    assert!(
        reached.is_some(),
        "column {name:?}: expected {expected:?}, got {last:?}"
    );
}

/// The place of the first Part Number that has dots at its end, because its column is too narrow.
pub(super) fn cut_part_number(world: &BddWorld) -> Option<[i16; 4]> {
    let is_cut = |text: &str| text.starts_with("BOM") && text.ends_with("...");
    let cut = cells(world).into_iter().filter(|(_, text)| is_cut(text));
    cut.map(|(bounds, _)| bounds).min_by_key(|bounds| bounds[1])
}

/// The upper edges of the visible rows.
pub(super) fn row_tops(world: &BddWorld) -> Vec<i16> {
    let mut tops: Vec<i16> = cells(world).iter().map(|(at, _)| at[1]).collect();
    tops.sort_unstable();
    tops.dedup();
    // The first edge is that of the heads.
    tops.split_off(1)
}

/// The area of the table between its first head and the buttons below it.
pub(super) fn area(world: &BddWorld) -> [i16; 4] {
    let window = wait_for_widget(world, super::BOM_WINDOW).bounds;
    let [x, _, width, _] = window.expect("the window has an area");
    let top = cells(world).iter().map(|(bounds, _)| bounds[1]).min();
    let top = top.expect("the table has a head");
    let bottom = wait_for_widget(world, "Done")
        .bounds
        .expect("Done has an area")[1];
    [x, top, width, bottom - top]
}
