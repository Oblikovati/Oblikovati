// SPDX-License-Identifier: GPL-2.0-only

//! Lines from `sketch.addEntity` get their relations by the options of the document (#4436).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use serde_json::{Value, json};

fn line(bench: &mut SketchBench, ends: [[f64; 2]; 2]) -> Value {
    let body = json!({"sketchIndex": bench.sketch, "kind": "line", "points": ends});
    bench.ok(METHOD_SKETCH_ADD_ENTITY, body)
}

fn inferred(reply: &Value) -> Vec<String> {
    let rows = reply["inferredConstraints"].as_array();
    let kinds = rows.into_iter().flatten().map(|row| row["kind"].as_str());
    kinds.map(|kind| kind.expect("kind").to_owned()).collect()
}

fn status(bench: &mut SketchBench) -> Value {
    let body = json!({"sketchIndex": bench.sketch});
    bench.ok(METHOD_SKETCH_CONSTRAINT_STATUS, body)
}

fn relation_kinds(bench: &mut SketchBench) -> Vec<Value> {
    let body = json!({"sketchIndex": bench.sketch});
    let reply = bench.ok(METHOD_SKETCH_CONSTRAINTS, body);
    let rows = reply["constraints"].as_array().expect("rows").iter();
    let kinds = rows.map(|row| row["kind"].clone());
    kinds.filter(|kind| kind != "ground").collect()
}

#[test]
fn a_vertical_line_gets_one_relation_that_the_reply_names() {
    let mut bench = SketchBench::new();
    let made = line(&mut bench, [[2.8, -2.6], [2.8, 2.6]]);
    let id = &made["entityId"];
    // Index 0 is the ground relation of the sketch origin.
    let expected = json!([{"kind": "vertical", "constraintIndex": 1, "entities": [id]}]);
    assert_eq!(made["inferredConstraints"], expected);
    assert_eq!(relation_kinds(&mut bench), ["vertical"]);
    assert_eq!(status(&mut bench)["dof"], 3);
}

#[test]
fn the_line_and_its_relation_are_one_undo_step() {
    let mut bench = SketchBench::new();
    line(&mut bench, [[0.0, 0.0], [4.0, 0.0]]);
    let document = bench.document;
    bench.workspace.undo(document).expect("undo");
    assert!(bench.of_kind("line").is_empty());
    assert!(relation_kinds(&mut bench).is_empty());
}

#[test]
fn a_line_that_is_only_near_a_direction_stays_free_and_does_not_move() {
    let mut bench = SketchBench::new();
    let made = line(&mut bench, [[1.0, 1.0], [7.0, 1.1]]);
    assert!(inferred(&made).is_empty(), "{made}");
    let points = bench.of_kind("line")[0]["points"].clone();
    assert_eq!(points, json!([[1.0, 1.0], [7.0, 1.1]]));
}

fn allow_all_geometry(bench: &mut SketchBench) {
    let scope = json!({"sketchIndex": bench.sketch, "scope": "allGeometry", "entities": []});
    bench.ok(METHOD_SKETCH_SET_INFERENCE_SCOPE, scope);
}

#[test]
fn an_exact_parallel_wins_over_a_near_horizontal() {
    let mut bench = SketchBench::new();
    allow_all_geometry(&mut bench);
    let first = line(&mut bench, [[0.0, 0.0], [10.0, 0.1]]);
    let second = line(&mut bench, [[0.0, 3.0], [20.0, 3.2]]);
    assert_eq!(inferred(&second), ["parallel"]);
    let entities = &second["inferredConstraints"][0]["entities"];
    assert_eq!(entities, &json!([second["entityId"], first["entityId"]]));
}

#[test]
fn a_closed_loop_gets_no_redundant_relation() {
    let mut bench = SketchBench::new();
    allow_all_geometry(&mut bench);
    let corners = [[1.0, 1.0], [5.0, 2.0], [4.0, 6.0], [0.0, 5.0]];
    let kinds: Vec<_> = (0..4)
        .map(|i| line(&mut bench, [corners[i], corners[(i + 1) % 4]]))
        .map(|made| inferred(&made))
        .collect();
    assert_eq!(kinds.concat().len(), 3, "{kinds:?}");
    let state = status(&mut bench);
    assert_eq!((&state["redundant"], &state["dof"]), (&json!(0), &json!(5)));
}

#[test]
fn a_line_that_starts_on_a_point_joins_it_and_reports_it() {
    let mut bench = SketchBench::new();
    let first = line(&mut bench, [[0.0, 0.0], [4.0, 1.0]]);
    let second = line(&mut bench, [[4.0, 1.0], [6.0, 7.0]]);
    let corner = &first["pointIds"][1];
    assert_eq!(&second["pointIds"][0], corner);
    let expected = json!([{"kind": "onPoint", "pointId": corner, "entities": [corner]}]);
    assert_eq!(second["inferredPoints"], expected);
}

#[test]
fn the_options_turn_the_inference_off() {
    for off in ["inferEnabled", "constrainEnabled"] {
        let mut bench = SketchBench::new();
        let mut options = bench.ok(METHOD_SKETCH_GET_INFERENCE_OPTIONS, json!({}));
        options[off] = json!(false);
        bench.ok(METHOD_SKETCH_SET_INFERENCE_OPTIONS, options);
        let first = line(&mut bench, [[0.0, 0.0], [4.0, 0.0]]);
        let second = line(&mut bench, [[4.0, 0.0], [4.0, 3.0]]);
        assert!(inferred(&first).is_empty(), "{off}: {first}");
        assert!(second.get("inferredPoints").is_none(), "{off}: {second}");
        assert!(relation_kinds(&mut bench).is_empty(), "{off}");
    }
}

#[test]
fn the_priority_selects_the_family_of_the_relation() {
    let mut bench = SketchBench::new();
    allow_all_geometry(&mut bench);
    line(&mut bench, [[0.0, 0.0], [4.0, 0.0]]);
    let mut options = bench.ok(METHOD_SKETCH_GET_INFERENCE_OPTIONS, json!({}));
    options["priority"] = json!("parallelPerpendicular");
    bench.ok(METHOD_SKETCH_SET_INFERENCE_OPTIONS, options);
    let made = line(&mut bench, [[0.0, 2.0], [0.0, 5.0]]);
    assert_eq!(inferred(&made), ["perpendicular"]);
}

#[test]
fn a_constraint_that_the_line_has_already_is_not_added_again() {
    let mut bench = SketchBench::new();
    let made = line(&mut bench, [[1.0, 1.0], [4.0, 1.0]]);
    let args = json!({"sketchIndex": bench.sketch, "kind": "horizontal",
        "entities": [made["entityId"]]});
    let reply = bench.ok(METHOD_SKETCH_ADD_CONSTRAINT, args);
    assert_eq!((&reply["index"], &reply["dof"]), (&json!(1), &json!(3)));
    assert_eq!(relation_kinds(&mut bench), ["horizontal"]);
}

#[test]
fn a_rotation_releases_only_the_relations_that_it_breaks() {
    let mut bench = SketchBench::new();
    let first = line(&mut bench, [[1.0, 1.0], [4.0, 1.0]])["entityId"].clone();
    line(&mut bench, [[1.0, 3.0], [4.0, 3.0]]);
    let mut turn = |angle: &str| {
        let args = json!({"sketchIndex": bench.sketch, "op": "rotate", "entities": [first],
            "center": [1.0, 1.0], "angle": angle});
        bench.ok(METHOD_SKETCH_TRANSFORM, args);
        relation_kinds(&mut bench)
    };
    assert_eq!(turn("180 deg"), ["horizontal", "horizontal"]);
    assert_eq!(turn("90 deg"), ["horizontal"]);
}
