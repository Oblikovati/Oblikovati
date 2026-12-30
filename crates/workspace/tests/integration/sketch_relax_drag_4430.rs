// SPDX-License-Identifier: GPL-2.0-only
//! What Relax Mode of the Constraint Settings permits a drag to change (#4430).

use crate::sketch_bench::SketchBench;
use oblikovati_api::types::*;
use serde_json::{Value, json};

/// A horizontal line of 40 mm with a dimension, and its end point.
fn line_with_size(expression: &str) -> (SketchBench, u64) {
    let mut bench = SketchBench::open();
    let line = json!({"points": [[1.0, 1.0], [5.0, 1.0]]});
    let (line, points) = bench.add_with_points("line", line);
    let sketch = bench.sketch;
    let mut relate = |kind: &str, entities: &[u64]| {
        let body = json!({"sketchIndex": sketch, "kind": kind, "entities": entities});
        bench.ok("sketch.addConstraint", body)
    };
    relate("fix", &points[..1]);
    relate("horizontal", &[line]);
    let size = json!({"sketchIndex": sketch, "kind": "distance", "entities": points,
        "expression": expression});
    bench.ok("sketch.addDimension", size);
    (bench, points[1])
}

fn relax(bench: &mut SketchBench, types: SketchRelaxTypes, keeps_equations: bool) {
    bench.change_settings(json!({
        "enableRelaxMode": true,
        "customRelaxTypes": true,
        "relaxTypes": types.0,
        "keepDimensionsWithEquationInRelaxMode": keeps_equations,
    }));
}

/// The end point of the only line.
fn place(bench: &mut SketchBench) -> [f64; 2] {
    let end = bench.of_kind("line")[0]["points"][1].clone();
    [0, 1].map(|axis| end[axis].as_f64().expect("coordinate"))
}

fn is_at(bench: &mut SketchBench, expected: [f64; 2]) {
    let [x, y] = place(bench);
    let away = (x - expected[0]).hypot(y - expected[1]);
    assert!(away < 1e-6, "expected {expected:?}, got {:?}", [x, y]);
}

fn relations(bench: &mut SketchBench) -> Vec<String> {
    let listed = bench.ok("sketch.constraints", json!({"sketchIndex": bench.sketch}));
    let rows = listed["constraints"].as_array().cloned();
    let kind = |row: Value| row["kind"].as_str().map(str::to_owned);
    // The origin of each sketch has a ground relation.
    let own = |kind: &String| kind != "ground";
    rows.unwrap_or_default()
        .into_iter()
        .filter_map(kind)
        .filter(own)
        .collect()
}

#[test]
fn without_relax_mode_the_relations_stop_the_drag() {
    let (mut bench, end) = line_with_size("40 mm");
    assert!(!bench.workspace.sketch_relax_mode_is_on());
    assert!(
        bench
            .workspace
            .drag_sketch_entities(&[end], [2.0, 0.0])
            .is_err()
    );
    is_at(&mut bench, [5.0, 1.0]);
}

#[test]
fn a_drag_gives_the_dimension_its_new_value_in_one_undo_step() {
    let (mut bench, end) = line_with_size("40 mm");
    relax(&mut bench, SKETCH_RELAX_HORIZONTAL, true);
    let changes = bench.workspace.drag_sketch_entities(&[end], [2.0, 0.0]);
    let changes = changes.expect("drag");
    assert_eq!(changes.dimensions.map(|rows| rows.len()), Some(1));
    assert_eq!(changes.geometric.map(|rows| rows.len()), Some(0));
    is_at(&mut bench, [7.0, 1.0]);
    bench.workspace.undo(bench.document).expect("undo");
    is_at(&mut bench, [5.0, 1.0]);
}

#[test]
fn a_drag_removes_only_the_selected_relation_that_stops_it() {
    let (mut bench, end) = line_with_size("40 mm");
    relax(&mut bench, SKETCH_RELAX_VERTICAL, true);
    let _ = bench.workspace.drag_sketch_entities(&[end], [0.0, 3.0]);
    assert_eq!(relations(&mut bench), ["horizontal", "fix"]);
    is_at(&mut bench, [5.0, 1.0]);
    let types = SKETCH_RELAX_HORIZONTAL.0 | SKETCH_RELAX_FIX.0;
    relax(&mut bench, SketchRelaxTypes(types), true);
    let changes = bench.workspace.drag_sketch_entities(&[end], [0.0, 3.0]);
    assert_eq!(
        changes.expect("drag").geometric.map(|rows| rows.len()),
        Some(1)
    );
    assert_eq!(relations(&mut bench), ["fix"]);
    is_at(&mut bench, [5.0, 4.0]);
}

#[test]
fn a_dimension_with_an_equation_stays_until_the_option_is_off() {
    let (mut bench, end) = line_with_size("40 mm");
    let width = json!({"name": "Width", "expression": "40 mm"});
    bench.ok("parameters.add", width);
    let listed = bench.ok("sketch.dimensions", json!({"sketchIndex": bench.sketch}));
    let name = listed["dimensions"][0]["name"].clone();
    bench.ok(
        "parameters.set",
        json!({"name": name, "expression": "Width"}),
    );
    relax(&mut bench, SKETCH_RELAX_HORIZONTAL, true);
    assert!(
        bench
            .workspace
            .drag_sketch_entities(&[end], [2.0, 0.0])
            .is_err()
    );
    is_at(&mut bench, [5.0, 1.0]);
    relax(&mut bench, SKETCH_RELAX_HORIZONTAL, false);
    bench
        .workspace
        .drag_sketch_entities(&[end], [2.0, 0.0])
        .expect("drag");
    is_at(&mut bench, [7.0, 1.0]);
}
