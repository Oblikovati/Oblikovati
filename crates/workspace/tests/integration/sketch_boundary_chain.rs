// SPDX-License-Identifier: GPL-2.0-only
//! One curve of a sketch gives the closed boundary that it is a part of (#4432).

use crate::sketch_bench::SketchBench;
use serde_json::json;

fn line_items(bench: &mut SketchBench) -> Vec<String> {
    let sketch = bench.sketch_id();
    let lines = bench.of_kind("line").into_iter();
    lines
        .map(|line| format!("sketch:{sketch}/entity/{}", line["id"]))
        .collect()
}

#[test]
fn one_side_gives_all_sides_once_and_other_items_stay() {
    let mut bench = SketchBench::open();
    bench.add("rectangle", json!({"points": [[0, 0], [4, 4]]}));
    let mut sides = line_items(&mut bench);
    sides.sort();
    bench.add("line", json!({"points": [[8, 0], [9, 0]]}));
    let other = format!("sketch:{}/profile/0", bench.sketch_id());
    let items = [sides[0].clone(), sides[2].clone(), other.clone()];
    let mut chain = bench.workspace.boundary_chain(&items).expect("a chain");
    assert_eq!(chain.pop(), Some(other));
    chain.sort();
    assert_eq!(chain, sides);
}

#[test]
fn a_curve_of_a_missing_sketch_is_refused() {
    let mut bench = SketchBench::open();
    let missing = ["sketch:99/entity/1".to_owned()];
    assert!(bench.workspace.boundary_chain(&missing).is_err());
}
