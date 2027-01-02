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
            .drag_sketch_entities(&[end], ([2.0, 0.0], 0.05))
            .is_err()
    );
    is_at(&mut bench, [5.0, 1.0]);
}

#[test]
fn a_drag_gives_the_dimension_its_new_value_in_one_undo_step() {
    let (mut bench, end) = line_with_size("40 mm");
    relax(&mut bench, SKETCH_RELAX_HORIZONTAL, true);
    let changes = bench
        .workspace
        .drag_sketch_entities(&[end], ([2.0, 0.0], 0.05));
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
    let _ = bench
        .workspace
        .drag_sketch_entities(&[end], ([0.0, 3.0], 0.05));
    assert_eq!(relations(&mut bench), ["horizontal", "fix"]);
    is_at(&mut bench, [5.0, 1.0]);
    let types = SKETCH_RELAX_HORIZONTAL.0 | SKETCH_RELAX_FIX.0;
    relax(&mut bench, SketchRelaxTypes(types), true);
    let changes = bench
        .workspace
        .drag_sketch_entities(&[end], ([0.0, 3.0], 0.05));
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
            .drag_sketch_entities(&[end], ([2.0, 0.0], 0.05))
            .is_err()
    );
    is_at(&mut bench, [5.0, 1.0]);
    relax(&mut bench, SKETCH_RELAX_HORIZONTAL, false);
    bench
        .workspace
        .drag_sketch_entities(&[end], ([2.0, 0.0], 0.05))
        .expect("drag");
    is_at(&mut bench, [7.0, 1.0]);
}

/// `sketch/constraint-glyph-hover`: the edges have Parallel marks, and the outline stays a
/// rectangle when the user drags a corner.
#[test]
fn a_drawn_rectangle_stays_a_rectangle_in_a_drag() {
    let mut bench = SketchBench::open();
    for line in ["RECTANGLE", "10,10", "50,40"] {
        bench.type_line(line);
    }
    let kinds = relations(&mut bench);
    let count = |kind: &str| kinds.iter().filter(|found| *found == kind).count();
    let found = ["horizontal", "perpendicular", "parallel"].map(count);
    assert_eq!(found, [1, 1, 2], "{kinds:?}");
    bench.change_settings(json!({"enableRelaxMode": true}));
    let corner = point_at(&bench, [5.0, 4.0]);
    let moved = bench
        .workspace
        .drag_sketch_entities(&[corner], ([2.0, 1.0], 0.05))
        .expect("drag");
    assert_eq!(moved.geometric.map(|rows| rows.len()), Some(0));
    assert_eq!(point_at(&bench, [7.0, 5.0]), corner);
    for line in bench.of_kind("line") {
        let ends = &line["points"];
        let size = |axis: usize| {
            let along = |end: usize| ends[end][axis].as_f64().expect("coordinate");
            (along(1) - along(0)).abs()
        };
        let [short, long] = [size(0).min(size(1)), size(0).max(size(1))];
        assert!(short < 1e-6 && long > 1.0, "{line}");
    }
}

fn point_at(bench: &SketchBench, at: [f64; 2]) -> u64 {
    let near = bench.workspace.sketch_entities_near(at, 1e-3);
    let point = near.iter().find(|(_, kind)| kind.0 == "point");
    point
        .unwrap_or_else(|| panic!("expected a point at {at:?}, got {near:?}"))
        .0
}

/// The origin of the sketch stays also when Relax Mode can remove Fix.
#[test]
fn a_drag_does_not_free_the_origin() {
    let mut bench = SketchBench::open();
    bench.change_settings(json!({"enableRelaxMode": true}));
    relax(&mut bench, SKETCH_RELAX_FIX, true);
    let before = bench.of_kind("point");
    let origin = before[0]["id"].as_u64().expect("identity");
    let _ = bench
        .workspace
        .drag_sketch_entities(&[origin], ([2.0, 1.0], 0.05));
    assert_eq!(bench.of_kind("point"), before);
}

/// A pointer is on a complete pixel, thus it is not exactly level with the line.
#[test]
fn a_drag_that_is_almost_level_keeps_horizontal() {
    let (mut bench, end) = line_with_size("40 mm");
    bench.change_settings(json!({"enableRelaxMode": true}));
    let by = [2.012_345_678_9, 0.013_7];
    let changes = bench.workspace.drag_sketch_entities(&[end], (by, 0.05));
    assert_eq!(
        changes.expect("drag").geometric.map(|rows| rows.len()),
        Some(0)
    );
    assert_eq!(relations(&mut bench), ["horizontal", "fix"]);
    let changes = bench
        .workspace
        .drag_sketch_entities(&[end], ([0.012_345, 3.0], 0.05));
    assert_eq!(
        changes.expect("drag").geometric.map(|rows| rows.len()),
        Some(1)
    );
    assert_eq!(relations(&mut bench), ["fix"]);
}
