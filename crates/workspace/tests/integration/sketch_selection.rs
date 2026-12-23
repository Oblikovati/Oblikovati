// SPDX-License-Identifier: GPL-2.0-only

//! Selection of entities in the open sketch, and the commands that use it (#4308).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::{
    METHOD_MODEL_SELECTION, METHOD_PARAMETERS_LIST, METHOD_SKETCH_ADD_DIMENSION,
    METHOD_SKETCH_CONSTRAINTS, METHOD_SKETCH_SET_FORMAT_MODES, METHOD_TRANSACTION_UNDO,
};
use oblikovati_command_core::{SketchOverlayPalette, SketchRenderPlane, ToolLaunchMode};
use serde_json::{Value, json};

const RADIUS_CM: f64 = 0.1;
const ON_FIRST: [f64; 2] = [2.0, 0.0];
const ON_SECOND: [f64; 2] = [2.0, 1.0];

/// Two lines, one of them not horizontal.
fn two_lines() -> (SketchBench, [u64; 2]) {
    let mut bench = SketchBench::open();
    let first = bench.add("line", json!({"points": [[0.0, 0.0], [40.0, 0.0]]}));
    let second = bench.add("line", json!({"points": [[0.0, 9.0], [40.0, 11.0]]}));
    (bench, [first, second])
}

fn select(bench: &mut SketchBench, at: [f64; 2], extend: bool) -> Vec<u64> {
    bench
        .workspace
        .select_sketch_entity_at(at, RADIUS_CM, extend);
    bench.workspace.selected_sketch_entities()
}

fn start(bench: &mut SketchBench, command: &str) {
    bench
        .workspace
        .start_command_in_repl(command, ToolLaunchMode::Create)
        .expect("tool");
}

fn count(bench: &mut SketchBench, method: &str, list: &str) -> usize {
    let reply = bench.ok(method, json!({"sketchIndex": bench.sketch}));
    reply[list].as_array().map_or(0, Vec::len)
}

#[test]
fn a_click_selects_and_an_extending_click_adds_or_removes() {
    let (mut bench, [first, second]) = two_lines();
    assert_eq!(select(&mut bench, ON_FIRST, false), [first]);
    assert_eq!(select(&mut bench, ON_SECOND, true), [first, second]);
    assert_eq!(select(&mut bench, ON_FIRST, true), [second]);
    assert_eq!(select(&mut bench, [9.0, 9.0], true), [second]);
    let refs = bench.ok(METHOD_MODEL_SELECTION, json!({}))["refs"].clone();
    let expected = format!("sketch:{}/entity/{second}", bench.sketch);
    assert_eq!(refs, json!([expected]), "add-ins see the selection");
    assert!(select(&mut bench, [9.0, 9.0], false).is_empty());
}

#[test]
fn selected_entities_have_the_selection_colour() {
    let (mut bench, _) = two_lines();
    select(&mut bench, ON_FIRST, false);
    let strokes = bench
        .workspace
        .preview_sketch_click(None, SketchRenderPlane::XY)
        .expect("an open sketch");
    let batch = strokes.sample(0.01, &SketchOverlayPalette::default());
    assert_eq!(batch.expect("samples").items.len(), 1);
}

#[test]
fn delete_removes_the_geometry_its_dimension_and_the_parameter_in_one_step() {
    let (mut bench, [first, _]) = two_lines();
    let before = count(&mut bench, METHOD_PARAMETERS_LIST, "parameters");
    let width = json!({"sketchIndex": bench.sketch, "kind": "distance", "entities": [first],
        "expression": "40 mm"});
    bench.ok(METHOD_SKETCH_ADD_DIMENSION, width);
    let with_width = count(&mut bench, METHOD_PARAMETERS_LIST, "parameters");
    assert_eq!(with_width, before + 1);
    select(&mut bench, ON_FIRST, false);
    let deleted = bench.workspace.delete_selected_sketch_entities();
    assert!(deleted.expect("deleted") >= 1);
    assert_eq!(bench.of_kind("line").len(), 1);
    assert_eq!(
        bench.of_kind("point").len(),
        1,
        "only the sketch origin stays"
    );
    let after = count(&mut bench, METHOD_PARAMETERS_LIST, "parameters");
    assert_eq!(after, before);
    assert!(bench.workspace.selected_sketch_entities().is_empty());
    bench.ok(METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(bench.of_kind("line").len(), 2);
    let restored = count(&mut bench, METHOD_PARAMETERS_LIST, "parameters");
    assert_eq!(restored, with_width);
}

#[test]
fn delete_without_a_selection_is_refused() {
    let (mut bench, _) = two_lines();
    let refused = bench.workspace.delete_selected_sketch_entities();
    let reason = refused.unwrap_err().to_string();
    assert!(reason.contains("expected selected entities"), "{reason}");
}

#[test]
fn a_constraint_uses_the_entities_that_are_selected_before_it_starts() {
    let (mut bench, _) = two_lines();
    select(&mut bench, ON_FIRST, false);
    select(&mut bench, ON_SECOND, true);
    let before = count(&mut bench, METHOD_SKETCH_CONSTRAINTS, "constraints");
    start(&mut bench, "Sketch.Parallel");
    let step = bench.workspace.pick_selection_with_sketch_tool();
    let step = step.expect("the constraint takes a selection");
    assert_eq!((step.error.as_str(), step.awaiting), ("", false));
    assert_eq!(
        count(&mut bench, METHOD_SKETCH_CONSTRAINTS, "constraints"),
        before + 1
    );
}

#[test]
fn trim_and_line_do_not_take_the_selection() {
    let (mut bench, [first, _]) = two_lines();
    select(&mut bench, ON_FIRST, false);
    for command in ["Sketch.Trim", "Sketch.Line"] {
        start(&mut bench, command);
        assert!(bench.workspace.pick_selection_with_sketch_tool().is_none());
        assert_eq!(bench.workspace.selected_sketch_entities(), [first]);
    }
}

#[test]
fn new_shapes_are_construction_geometry_while_the_format_is_on() {
    let mut bench = SketchBench::open();
    let modes = json!({"modes": {"construction": true, "centerline": false, "centerPoint": false}});
    bench.ok(METHOD_SKETCH_SET_FORMAT_MODES, modes);
    start(&mut bench, "Sketch.Circle");
    bench.workspace.apply_sketch_format_to_tool();
    for at in [[0.0, 0.0], [1.0, 0.0]] {
        bench.workspace.pick_with_sketch_tool(at, RADIUS_CM);
    }
    let circle: Value = bench.of_kind("circle")[0].clone();
    assert_eq!(circle["construction"], true, "{circle}");
}
