// SPDX-License-Identifier: GPL-2.0-only
//! A sketch request that changes only the session adds no undo step and keeps the redo steps (#4426).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
use oblikovati_command_core::ToolLaunchMode;
use serde_json::{Value, json};

/// A sketch with one line, and one undone step, thus the document has a redo step.
fn bench_with_redo() -> (SketchBench, u64) {
    let mut bench = SketchBench::open();
    let line = bench.add("line", json!({"points": [[0, 0], [4, 0]]}));
    bench.add("line", json!({"points": [[0, 1], [4, 1]]}));
    bench.ok(METHOD_TRANSACTION_UNDO, json!({}));
    (bench, line)
}

fn history(bench: &mut SketchBench) -> Value {
    bench.ok(METHOD_TRANSACTION_HISTORY, json!({}))
}

#[test]
fn a_session_setting_keeps_the_history() {
    let (mut bench, line) = bench_with_redo();
    let before = history(&mut bench);
    let mut modes = bench.ok(METHOD_SKETCH_GET_FORMAT_MODES, json!({}));
    modes["modes"]["construction"] = json!(true);
    modes["modes"]["suppressFormatOverrides"] = json!(true);
    let sketch = bench.sketch;
    let scope = json!({"sketchIndex": sketch, "scope": "selectedGeometry", "entities": [line]});
    let property = |name: &str| json!({"sketchIndex": sketch, "property": name, "value": "true"});
    let requests = [
        (METHOD_SKETCH_SET_FORMAT_MODES, modes.clone()),
        (METHOD_SKETCH_SET_INFERENCE_SCOPE, scope),
        (METHOD_SKETCH_SET_PROPERTY, property("deferUpdates")),
    ];
    for (method, body) in requests {
        bench.ok(method, body);
        assert_eq!(history(&mut bench), before, "{method}");
    }
    let kept = bench.ok(METHOD_SKETCH_GET_FORMAT_MODES, json!({}));
    assert_eq!(kept, modes, "the session keeps the new modes");
    let shown = bench.workspace.sketch_format_modes();
    assert!(shown.suppress_format_overrides, "the view has the new mode");
}

/// The file keeps a shared sketch, thus it is a change of the document for both kinds (#4430).
#[test]
fn a_shared_sketch_is_one_undo_step() {
    let mut bench = SketchBench::open();
    bench.ok(METHOD_SKETCH3_D_CREATE, json!({"name": "Guide3D"}));
    let planar = (METHOD_SKETCH_SET_PROPERTY, METHOD_SKETCH_GET, bench.sketch);
    let spatial = (METHOD_SKETCH3_D_SET_PROPERTY, METHOD_SKETCH3_D_GET, 0);
    for (set, get, sketch) in [planar, spatial] {
        let share = json!({"sketchIndex": sketch, "property": "shared", "value": "true"});
        assert_eq!(bench.ok(set, share)["shared"], true, "{set}");
        bench.ok(METHOD_TRANSACTION_UNDO, json!({}));
        let info = bench.ok(get, json!({"sketchIndex": sketch}));
        assert_ne!(info["shared"], true, "{get}");
    }
}

#[test]
fn a_change_of_the_document_is_still_one_undo_step() {
    let (mut bench, _) = bench_with_redo();
    let sketch = bench.sketch;
    let steps = |bench: &mut SketchBench| history(bench)["entries"].as_array().map(Vec::len);
    let before = steps(&mut bench).expect("entries");
    let name = json!({"sketchIndex": sketch, "property": "name", "value": "Outline"});
    bench.ok(METHOD_SKETCH_SET_PROPERTY, name.clone());
    let after = history(&mut bench);
    assert_ne!(steps(&mut bench), None);
    bench.ok(METHOD_SKETCH_SET_PROPERTY, name);
    assert_eq!(history(&mut bench), after, "the same name changes nothing");
    bench.ok(METHOD_TRANSACTION_UNDO, json!({}));
    let info = bench.ok(METHOD_SKETCH_GET, json!({"sketchIndex": sketch}));
    assert_ne!(info["name"], "Outline", "{before} {after}");
}

#[test]
fn a_noop_3d_sketch_edit_or_property_keeps_the_history() {
    let mut bench = SketchBench::open();
    bench.ok(METHOD_SKETCH3_D_CREATE, json!({"name": "Guide3D"}));
    bench.ok(METHOD_SKETCH3_D_EDIT, json!({"sketchIndex": 0}));
    bench.ok(
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({"sketchIndex": 0, "kind": "line", "points": [[0, 0, 0], [1, 0, 0]]}),
    );
    bench.ok(METHOD_TRANSACTION_UNDO, json!({}));
    let before = history(&mut bench);
    let unchanged = json!({"sketchIndex": 0, "property": "name", "value": "Guide3D"});
    for (method, body) in [
        (METHOD_SKETCH3_D_EDIT, json!({"sketchIndex": 0})),
        (METHOD_SKETCH3_D_SET_PROPERTY, unchanged),
    ] {
        bench.ok(method, body);
        assert_eq!(history(&mut bench), before, "{method}");
    }
}

fn draw(bench: &mut SketchBench, tool: &str, clicks: &[[f64; 2]]) {
    let started = bench
        .workspace
        .start_command_in_repl(&format!("Sketch.{tool}"), ToolLaunchMode::Create);
    started.unwrap_or_else(|cause| panic!("{tool}: {cause}"));
    for at in clicks {
        let picked = bench.workspace.pick_with_sketch_tool(*at, 0.1);
        assert_eq!(picked.error, "", "{tool} at {at:?}");
    }
    if bench.workspace.repl().active_tool().is_some() {
        bench.type_line("");
    }
}

fn last_step(bench: &mut SketchBench) -> Value {
    let steps = history(bench);
    let steps = steps["entries"].as_array().expect("entries");
    steps.last().expect("a step")["label"].clone()
}

#[test]
fn an_undo_step_has_the_name_of_its_tool() {
    let mut bench = SketchBench::open();
    draw(&mut bench, "Line", &[[0.0, 0.0], [4.0, 0.0]]);
    assert_eq!(last_step(&mut bench), "Create Line");
    draw(&mut bench, "Arc.Tangent", &[[4.0, 0.0], [6.0, 2.0]]);
    assert_eq!(last_step(&mut bench), "Create Tangent Arc");
    let line = bench.add("line", json!({"points": [[0, 5], [4, 6]]}));
    let axis = bench.add("line", json!({"points": [[0, 9], [4, 9]]}));
    bench.apply("GCPARALLEL", &[line, axis]).expect("parallel");
    assert_eq!(last_step(&mut bench), "Create Parallel Constraint");
    // A contract method does the work of this tool, and it must not give its own name.
    bench.apply("MIRROR", &[line, axis]).expect("mirror");
    assert_eq!(last_step(&mut bench), "Mirror");
}
