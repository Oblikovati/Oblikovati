// SPDX-License-Identifier: GPL-2.0-only

//! Lines that the user draws with the mouse get their relations at once (#4308).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use oblikovati_command_core::{SketchOverlayPalette, SketchRenderPlane, ToolLaunchMode};
use serde_json::{Value, json};

const RADIUS_CM: f64 = 0.1;

fn start_line(bench: &mut SketchBench) {
    bench
        .workspace
        .start_command_in_repl("Sketch.Line", ToolLaunchMode::Create)
        .expect("tool");
}

fn draw(bench: &mut SketchBench, clicks: &[[f64; 2]]) {
    start_line(bench);
    for &at in clicks {
        let step = bench.workspace.pick_with_sketch_tool(at, RADIUS_CM);
        assert_eq!(step.error, "", "{at:?}");
    }
    assert_eq!(bench.workspace.escape_command_line().error, "");
}

fn relations(bench: &mut SketchBench) -> Vec<String> {
    let body = json!({"sketchIndex": bench.sketch});
    let reply = bench.ok(METHOD_SKETCH_CONSTRAINTS, body);
    let rows = reply["constraints"].as_array().expect("constraints").iter();
    let kinds = rows.map(|row| row["kind"].as_str().expect("kind").to_owned());
    kinds.filter(|kind| kind != "ground").collect()
}

fn last_line(bench: &mut SketchBench) -> Value {
    bench.of_kind("line").last().expect("line")["points"].clone()
}

fn change_settings(bench: &mut SketchBench, change: Value) {
    let mut view = bench.ok(METHOD_DOCUMENT_GET_SKETCH_SETTINGS, json!({}));
    for (key, value) in change.as_object().expect("settings") {
        view["settings"][key] = value.clone();
    }
    bench.ok(METHOD_DOCUMENT_SET_SKETCH_SETTINGS, view);
}

#[test]
fn an_almost_horizontal_line_becomes_horizontal() {
    let mut bench = SketchBench::open();
    draw(&mut bench, &[[1.0, 1.0], [7.0, 1.1]]);
    assert_eq!(last_line(&mut bench), json!([[1.0, 1.0], [7.0, 1.0]]));
    assert_eq!(relations(&mut bench), ["horizontal"]);
}

#[test]
fn a_line_far_from_each_direction_gets_no_relation() {
    let mut bench = SketchBench::open();
    draw(&mut bench, &[[1.0, 1.0], [5.0, 3.0]]);
    assert_eq!(last_line(&mut bench), json!([[1.0, 1.0], [5.0, 3.0]]));
    assert!(relations(&mut bench).is_empty());
}

#[test]
fn a_line_can_follow_a_line_of_the_sketch_or_of_its_own_chain() {
    let mut bench = SketchBench::open();
    draw(&mut bench, &[[0.0, 1.0], [4.0, 3.0]]);
    draw(&mut bench, &[[0.0, 3.0], [4.1, 5.0], [3.0, 7.2]]);
    assert_eq!(relations(&mut bench), ["parallel", "perpendicular"]);
    let lines = bench.of_kind("line");
    assert_eq!(lines[0]["points"], json!([[0.0, 1.0], [4.0, 3.0]]), "stays");
    let ends = &lines[1]["points"][1];
    let slope = (ends[1].as_f64().unwrap() - 3.0) / ends[0].as_f64().unwrap();
    assert!((slope - 0.5).abs() < 1e-9, "{slope}");
}

#[test]
fn a_click_near_the_start_closes_the_chain_without_too_many_relations() {
    let mut bench = SketchBench::open();
    let clicks = [
        [0.52, 1.0],
        [4.0, 1.0],
        [4.0, 3.0],
        [0.5, 3.0],
        [0.55, 1.05],
    ];
    draw(&mut bench, &clicks);
    assert_eq!(bench.of_kind("line").len(), 4);
    assert_eq!(
        bench.of_kind("point").len(),
        1,
        "the chain has shared corners"
    );
    let kinds = relations(&mut bench);
    assert_eq!(kinds, ["horizontal", "vertical", "horizontal", "vertical"]);
    let info = bench.ok(METHOD_SKETCH_LIST, json!({}));
    assert_eq!(info["sketches"][0]["dof"], 4, "{info}");
}

#[test]
fn typed_coordinates_and_lengths_stay_exact() {
    let mut bench = SketchBench::open();
    bench.type_line("LINE");
    for word in ["10,10", "100,11", "DONE"] {
        bench.type_line(word);
    }
    assert_eq!(last_line(&mut bench), json!([[1.0, 1.0], [10.0, 1.1]]));
    assert!(relations(&mut bench).is_empty());
    start_line(&mut bench);
    bench.workspace.pick_with_sketch_tool([1.0, 5.0], RADIUS_CM);
    bench.type_line("30");
    bench.workspace.pick_with_sketch_tool([8.0, 5.1], RADIUS_CM);
    bench.workspace.escape_command_line();
    assert_eq!(last_line(&mut bench), json!([[1.0, 5.0], [4.0, 5.0]]));
    assert_eq!(relations(&mut bench), ["horizontal"]);
}

#[test]
fn the_document_settings_select_what_the_inference_does() {
    let mut bench = SketchBench::open();
    change_settings(&mut bench, json!({"persistInferredConstraints": false}));
    draw(&mut bench, &[[1.0, 1.0], [7.0, 1.1]]);
    assert_eq!(last_line(&mut bench), json!([[1.0, 1.0], [7.0, 1.0]]));
    assert!(relations(&mut bench).is_empty(), "aligned only");
    change_settings(&mut bench, json!({"autoApplyConstraints": false}));
    draw(&mut bench, &[[1.0, 3.0], [7.0, 3.1]]);
    assert_eq!(last_line(&mut bench), json!([[1.0, 3.0], [7.0, 3.1]]));
}

#[test]
fn the_inference_scope_limits_the_lines_that_a_new_line_follows() {
    let mut bench = SketchBench::open();
    draw(&mut bench, &[[0.0, 1.0], [4.0, 3.0]]);
    let scope = json!({"sketchIndex": bench.sketch, "scope": "currentCommand", "entities": []});
    bench.ok(METHOD_SKETCH_SET_INFERENCE_SCOPE, scope);
    draw(&mut bench, &[[0.0, 3.0], [4.1, 5.0]]);
    assert!(relations(&mut bench).is_empty());
}

#[test]
fn the_preview_shows_the_aligned_line() {
    let mut bench = SketchBench::open();
    start_line(&mut bench);
    bench.workspace.pick_with_sketch_tool([1.0, 1.0], RADIUS_CM);
    let cursor = Some(([7.0, 1.1], RADIUS_CM));
    let strokes = bench
        .workspace
        .preview_sketch_click(cursor, SketchRenderPlane::XY)
        .expect("an open sketch");
    let batch = strokes.sample(0.01, &SketchOverlayPalette::default());
    let picture = format!("{:?}", batch.expect("samples").items);
    assert!(picture.contains("[[1.0, 1.0], [7.0, 1.0]]"), "{picture}");
}
