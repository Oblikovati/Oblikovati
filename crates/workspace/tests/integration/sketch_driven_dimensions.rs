// SPDX-License-Identifier: GPL-2.0-only

//! The user switches a dimension between driving and driven (#4439).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::{METHOD_SKETCH_ADD_DIMENSION, METHOD_SKETCH_DIMENSIONS};
use oblikovati_command_core::SketchAnnotation;
use serde_json::{Value, json};

fn rows(bench: &mut SketchBench) -> Vec<Value> {
    let listed = bench.ok(
        METHOD_SKETCH_DIMENSIONS,
        json!({"sketchIndex": bench.sketch}),
    );
    listed["dimensions"].as_array().cloned().expect("rows")
}

fn size(row: &Value) -> (f64, bool) {
    let value = row["value"].as_f64().expect("value");
    ((value * 1e6).round() / 1e6, row["driven"] == true)
}

/// Select the dimension at `index` as a click on its label does.
fn select(bench: &mut SketchBench, index: usize) {
    let shown = bench.workspace.sketch_annotations().expect("labels");
    let mut labels = shown.into_iter().filter_map(|row| match row {
        SketchAnnotation::Dimension(label) => Some(label.constraint),
        _ => None,
    });
    let constraint = labels.nth(index).expect("label");
    assert!(bench.workspace.select_sketch_constraint(constraint, false));
}

fn add(bench: &mut SketchBench, line: u64, driven: bool) {
    let request = json!({"sketchIndex": bench.sketch, "kind": "distance", "entities": [line],
        "expression": "4 cm", "driven": driven});
    bench.ok(METHOD_SKETCH_ADD_DIMENSION, request);
}

#[test]
fn a_dimension_becomes_driven_and_drives_the_same_size_again() {
    let mut bench = SketchBench::open();
    let line = bench.add("line", json!({"points": [[0.0, 0.0], [4.0, 0.0]]}));
    add(&mut bench, line, false);
    select(&mut bench, 0);
    assert!(bench.workspace.toggle_driven_dimensions().expect("driven"));
    assert_eq!(size(&rows(&mut bench)[0]), (4.0, true));
    let marked = bench.workspace.selected_sketch_dimensions();
    assert!(marked.len() == 1 && marked[0].1, "it stays selected");
    assert!(!bench.workspace.toggle_driven_dimensions().expect("driving"));
    assert_eq!(size(&rows(&mut bench)[0]), (4.0, false));
    bench.workspace.undo(bench.document).expect("undo");
    assert_eq!(size(&rows(&mut bench)[0]), (4.0, true), "one step each");
}

#[test]
fn the_editor_text_of_a_driven_dimension_is_its_current_size() {
    let mut bench = SketchBench::open();
    let line = bench.add("line", json!({"points": [[0.0, 0.0], [4.0, 0.0]]}));
    add(&mut bench, line, true);
    let editor_text = |bench: &mut SketchBench| {
        let shown = bench.workspace.sketch_annotations().expect("labels");
        shown.into_iter().find_map(|row| match row {
            SketchAnnotation::Dimension(label) if label.driven => Some(label.expression),
            _ => None,
        })
    };
    assert_eq!(editor_text(&mut bench).as_deref(), Some("40.000 mm"));
    let request = json!({"sketchIndex": bench.sketch, "kind": "distance", "entities": [line],
        "expression": "6 cm"});
    bench.ok(METHOD_SKETCH_ADD_DIMENSION, request);
    assert_eq!(editor_text(&mut bench).as_deref(), Some("60.000 mm"));
}

#[test]
fn a_driven_dimension_that_repeats_a_size_can_not_drive() {
    let mut bench = SketchBench::open();
    let line = bench.add("line", json!({"points": [[0.0, 0.0], [4.0, 0.0]]}));
    add(&mut bench, line, false);
    add(&mut bench, line, true);
    select(&mut bench, 1);
    let before = rows(&mut bench);
    let refused = bench.workspace.toggle_driven_dimensions();
    let reason = refused.expect_err("two equal sizes").to_string();
    assert!(reason.contains("over-constrains"), "{reason}");
    assert_eq!(rows(&mut bench), before, "nothing changes");
}
