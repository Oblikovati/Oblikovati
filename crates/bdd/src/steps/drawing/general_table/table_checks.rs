// SPDX-License-Identifier: GPL-2.0-only
//! What the sheet and the Table Editor show of a table, read from their labels.

use crate::{steps::expect, world::BddWorld};
use std::time::{Duration, Instant};

const SETTLE: Duration = Duration::from_secs(5);
/// The styles that tell a text of the sheet from a control with the same name.
const STYLES: [&str; 2] = ["regular", "bold"];

/// The middle of each place where the sheet shows a text.
fn sheet_places(world: &BddWorld, text: &str) -> Vec<[i16; 2]> {
    let nodes = world.query_widgets().unwrap_or_default();
    let shown = nodes.iter().filter(|node| node.name == text);
    let shown = shown.filter(|node| STYLES.contains(&node.value.as_str()));
    shown.filter_map(|node| node.center()).collect()
}

/// Wait until the sheet shows a text at `count` places.
pub(super) fn sheet_has(world: &BddWorld, text: &str, count: usize) -> Vec<[i16; 2]> {
    let end = Instant::now() + SETTLE;
    loop {
        let places = sheet_places(world, text);
        if places.len() == count {
            return places;
        }
        let found = places.len();
        assert!(
            Instant::now() < end,
            "text {text:?} on the sheet: expected {count} times, got {found}"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
}

pub(super) fn on_sheet(world: &BddWorld, text: &str) -> [i16; 2] {
    sheet_has(world, text, 1)[0]
}

/// The texts are on the sheet in this order, from top to bottom.
pub(super) fn from_top_to_bottom(world: &BddWorld, texts: &[&str]) {
    in_order(world, texts, 1);
}

/// The texts are on the sheet in this order, from left to right.
pub(super) fn from_left_to_right(world: &BddWorld, texts: &[&str]) {
    in_order(world, texts, 0);
}

fn in_order(world: &BddWorld, texts: &[&str], axis: usize) {
    let places: Vec<_> = texts.iter().map(|text| on_sheet(world, text)).collect();
    let is_ordered = places.is_sorted_by(|a, b| a[axis] < b[axis]);
    assert!(is_ordered, "{texts:?}: expected this order, got {places:?}");
}

/// The heads of the grid in the editor are in this order, from left to right.
pub(super) fn heads_in_order(world: &BddWorld, headings: &[&str]) {
    let nodes = world.query_widgets().expect("widgets");
    let place = |heading: &&str| {
        let mut heads = nodes.iter().filter(|node| node.role == "button");
        let head = heads.find(|node| node.name == **heading);
        let head = head.unwrap_or_else(|| panic!("head {heading:?}: expected in the editor"));
        head.center().expect("a place")[0]
    };
    let places: Vec<_> = headings.iter().map(place).collect();
    let is_ordered = places.is_sorted_by(|a, b| a < b);
    assert!(
        is_ordered,
        "{headings:?}: expected this order, got {places:?}"
    );
}

/// A row of the editor, which starts with 1, has these values in the first columns.
pub(super) fn row_has(world: &BddWorld, row: usize, cells: [(&str, &str); 2]) {
    for (heading, value) in cells {
        expect::field_value(world, &format!("Row {row}, {heading}"), value);
    }
}

/// The part of the height of the marked table where a text is: 0 is its top and 1 is its bottom.
pub(super) fn height_in_table(world: &BddWorld, text: &str) -> f64 {
    let [_, at] = on_sheet(world, text);
    let outline = world
        .find_widget("Selected Table")
        .expect("the marks of the table");
    let [_, top, _, height] = outline.bounds.expect("the place of the table");
    f64::from(at - top) / f64::from(height)
}
