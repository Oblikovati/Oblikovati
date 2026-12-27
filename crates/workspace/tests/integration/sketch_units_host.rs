// SPDX-License-Identifier: GPL-2.0-only
//! The plain numbers of the sketch methods are centimetres, as the API contract says (#4426).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use serde_json::{Value, json};

/// The line starts away from the origin, because a point at the origin is grounded.
fn line(bench: &mut SketchBench) -> Value {
    let body = json!({"sketchIndex": bench.sketch, "kind": "line", "points": [[1, 1], [4, 3]]});
    bench.ok(METHOD_SKETCH_ADD_ENTITY, body)
}

fn assert_ends(bench: &mut SketchBench, expected: [[f64; 2]; 2]) {
    let rows = bench.of_kind("line");
    let points = rows.last().expect("line")["points"].clone();
    for (index, coordinate) in expected.iter().flatten().enumerate() {
        let actual = points[index / 2][index % 2].as_f64().expect("coordinate");
        assert!(
            (actual - coordinate).abs() < 1.0e-9,
            "{points}: {expected:?}"
        );
    }
}

#[test]
fn add_entity_reads_points_in_centimetres() {
    let mut bench = SketchBench::open();
    line(&mut bench);
    assert_ends(&mut bench, [[1.0, 1.0], [4.0, 3.0]]);
}

#[test]
fn a_transform_reads_its_vector_and_its_center_in_centimetres() {
    let mut bench = SketchBench::open();
    let id = line(&mut bench)["entityId"].clone();
    let base = json!({"sketchIndex": bench.sketch, "entities": [id]});
    let mut shift = base.clone();
    shift["op"] = json!("move");
    shift["vector"] = json!([1, 4]);
    bench.ok(METHOD_SKETCH_TRANSFORM, shift);
    assert_ends(&mut bench, [[2.0, 5.0], [5.0, 7.0]]);
    let mut turn = base;
    turn["op"] = json!("rotate");
    turn["center"] = json!([2, 5]);
    turn["angle"] = json!("90 deg");
    bench.ok(METHOD_SKETCH_TRANSFORM, turn);
    assert_ends(&mut bench, [[2.0, 5.0], [0.0, 8.0]]);
}

#[test]
fn a_planned_move_reads_its_vector_in_centimetres() {
    let mut bench = SketchBench::open();
    let id = line(&mut bench)["entityId"].clone();
    let plan = json!({
        "sketchIndex": bench.sketch, "entities": [id], "vector": [2, 0],
        "dimensionPolicy": "never", "geometricPolicy": "never"
    });
    let token = bench.ok(METHOD_SKETCH_PLAN_MOVE, plan)["token"].clone();
    let commit = json!({"token": token, "approveDimensions": false, "approveGeometric": false});
    bench.ok(METHOD_SKETCH_COMMIT_MOVE, commit);
    assert_ends(&mut bench, [[3.0, 1.0], [6.0, 3.0]]);
}

/// The tools send the same request as an API client, thus a wrong unit moved ten times too little.
#[test]
fn the_move_tool_moves_by_the_typed_distance() {
    let mut bench = SketchBench::open();
    let id = line(&mut bench)["entityId"].to_string();
    let started = bench
        .workspace
        .start_command_in_repl("Sketch.Move", ToolLaunchMode::Create);
    started.expect("move");
    let ids = PanelValue::Selection(vec![id]);
    bench.workspace.edit_active_tool_field("entities", ids);
    bench.type_line("0,0");
    bench.type_line("0,20");
    assert_ends(&mut bench, [[1.0, 3.0], [4.0, 5.0]]);
}
