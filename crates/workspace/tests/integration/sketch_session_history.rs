// SPDX-License-Identifier: GPL-2.0-only
//! A sketch request that changes only the session adds no undo step and keeps the redo steps (#4426).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::*;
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
        (METHOD_SKETCH_SET_PROPERTY, property("shared")),
    ];
    for (method, body) in requests {
        bench.ok(method, body);
        assert_eq!(history(&mut bench), before, "{method}");
    }
    let kept = bench.ok(METHOD_SKETCH_GET_FORMAT_MODES, json!({}));
    assert_eq!(kept, modes, "the session keeps the new modes");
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
