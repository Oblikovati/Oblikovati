// SPDX-License-Identifier: GPL-2.0-only
//! A sketch that has a circular model edge as its origin, with a projected point (#4430).
//!
//! The place of the projected point in the sketch depends on the edge, and only an evaluated part
//! knows the edge. Each reader of the sketch failed without it.

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use oblikovati_sketch::DocumentSketchId;
use serde_json::{Value, json};
use std::sync::Arc;

/// The center of the cylinder in the part, in centimeters.
const CENTER: [f64; 2] = [3.0, 1.0];
/// The name "end-edge" in a key; the other edge of a cylinder is its straight seam.
const END_EDGE: &str = "656e642d65646765";
const NEAR: f64 = 1.0e-9;

/// The bench edits a second sketch, which has the projected origin of the part and a line.
fn sketch_on_edge() -> (SketchBench, u64) {
    let mut bench = SketchBench::new();
    bench.add("circle", json!({"points": [CENTER], "radius": "10 mm"}));
    let args = json!({"sketchIndex": 0, "profileIndex": 0, "distance": "5 mm"});
    let extrude = json!({"kind": "extrude", "args": args});
    bench.ok(METHOD_FEATURES_ADD, extrude);
    let created = bench.ok(METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    bench.sketch = created["sketchIndex"].as_i64().expect("sketch");
    project_part_origin(&mut bench);
    let line = bench.add("line", json!({"points": [[1, 2], [4, 2.5]]}));
    let keys = bench.ok(METHOD_MODEL_REFERENCE_KEYS, json!({}));
    let mut edges = keys["bodies"][0]["edges"].as_array().expect("edges").iter();
    let edge = edges.find(|edge| edge["key"].as_str().expect("key").contains(END_EDGE));
    let edge = &edge.expect("a circular edge")["key"];
    let change = json!({"sketchIndex": bench.sketch, "origin": {"topologyKey": edge}});
    bench.ok(METHOD_SKETCH_SET_COORDINATE_FRAME, change);
    (bench, line)
}

/// Bind a point of the sketch to the origin of the part, as a file can have it.
fn project_part_origin(bench: &mut SketchBench) {
    let anchor = bench.add("point", json!({"points": [[0, 0]]}));
    let sketch = DocumentSketchId(bench.sketch_id());
    let binding = json!([{"anchor": anchor, "reference": "Origin"}]);
    let binding = serde_json::from_value(binding).expect("a binding");
    let bound = bench.workspace.edit_part(bench.document, "Bind", |part| {
        part.edit_sketches(|sketches, _, _| {
            let set = sketches.set_point_projections(sketch, binding);
            set.map_err(|cause| cause.into_domain_error())
        })
    });
    bound.expect("bind the point");
}

/// The origin of the part is at the opposite of the center, because the sketch moved there.
fn assert_projected_origin(bench: &mut SketchBench) {
    let rows = bench.of_kind("point");
    let places = rows.iter().map(|row| &row["points"][0]);
    let is_there = |at: &Value| {
        let miss = |axis: usize| at[axis].as_f64().expect("number") + CENTER[axis];
        miss(0).hypot(miss(1)) < NEAR
    };
    assert_eq!(places.filter(|at| is_there(at)).count(), 1, "{rows:?}");
}

fn status(bench: &mut SketchBench) -> Value {
    let body = json!({"sketchIndex": bench.sketch});
    bench.ok(METHOD_SKETCH_CONSTRAINT_STATUS, body)
}

fn level(bench: &mut SketchBench, line: u64) -> Value {
    let body = json!({"sketchIndex": bench.sketch, "kind": "horizontal", "entities": [line]});
    bench.ok(METHOD_SKETCH_ADD_CONSTRAINT, body)
}

#[test]
fn the_entities_and_the_status_know_the_edge() {
    let (mut bench, _) = sketch_on_edge();
    assert_projected_origin(&mut bench);
    assert_eq!(status(&mut bench)["dof"], 4, "a free line");
}

#[test]
fn a_new_constraint_solves_the_sketch() {
    let (mut bench, line) = sketch_on_edge();
    assert_eq!(level(&mut bench, line)["dof"], 3);
    let lines = bench.of_kind("line");
    let ends = &lines[0]["points"];
    let height = |end: usize| ends[end][1].as_f64().expect("number");
    assert!((height(0) - height(1)).abs() < NEAR, "{lines:?}");
    assert_projected_origin(&mut bench);
}

#[test]
fn undo_reads_the_place_before_the_change() {
    let (mut bench, line) = sketch_on_edge();
    let document = bench.document;
    level(&mut bench, line);
    bench.workspace.undo(document).expect("undo the constraint");
    assert_projected_origin(&mut bench);
    bench.workspace.undo(document).expect("undo the origin");
    let rows = bench.of_kind("point");
    assert!(rows.iter().any(|row| row["points"][0] == json!([0.0, 0.0])));
}

#[test]
fn a_saved_document_opens_with_the_same_place() {
    let (mut bench, line) = sketch_on_edge();
    let name = json!({"document": bench.document.raw(), "newFullDocumentName": "edge.opd"});
    bench.ok(METHOD_DOCUMENTS_SAVE_AS, name);
    bench.ok(METHOD_DOCUMENTS_CLOSE, json!({"id": bench.document.raw()}));
    bench.ok(
        METHOD_DOCUMENTS_OPEN,
        json!({"fullDocumentName": "edge.opd"}),
    );
    assert_projected_origin(&mut bench);
    assert_eq!(status(&mut bench)["dof"], 4);
    assert_eq!(level(&mut bench, line)["dof"], 3);
}

#[test]
fn a_read_keeps_the_valid_evaluation() {
    let (mut bench, _) = sketch_on_edge();
    let document = bench.document;
    let before = bench.workspace.evaluate_part(document).expect("part");
    bench.entities();
    status(&mut bench);
    let after = bench.workspace.evaluate_part(document).expect("part");
    assert!(
        Arc::ptr_eq(&before, &after),
        "a read evaluated the part again"
    );
}
