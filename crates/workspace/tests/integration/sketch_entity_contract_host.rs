// SPDX-License-Identifier: GPL-2.0-only
//! Fields of `sketch.addEntity` that the host ignored, and the sketch index rule (#4308).

use super::{
    host_caller::{call, call_err},
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

/// Run `check` on a part with one empty sketch.
fn with_sketch(check: impl FnOnce(&dyn Caller, i64)) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "P"}),
    );
    let sketch = call(&host, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    check(&host, sketch["sketchIndex"].as_i64().unwrap());
}

/// Add an entity and give its state from `sketch.entities`.
fn add_and_read(host: &dyn Caller, sketch: i64, mut args: Value) -> Value {
    args["sketchIndex"] = sketch.into();
    let id = call(host, METHOD_SKETCH_ADD_ENTITY, args)["entityId"].clone();
    let listed = call(host, METHOD_SKETCH_ENTITIES, json!({"sketchIndex": sketch}));
    let entities = listed["entities"].as_array().unwrap();
    entities
        .iter()
        .find(|item| item["id"] == id)
        .unwrap()
        .clone()
}

#[test]
fn construction_applies_to_each_curve_kind() {
    with_sketch(|host, sketch| {
        for args in [
            json!({"kind": "line", "points": [[0.0, 0.0], [0.9, 0.0]]}),
            json!({"kind": "circle", "points": [[3.0, 0.0]], "radius": "5 mm"}),
            json!({"kind": "arc", "points": [[6.0, 0.0], [7.0, 0.0], [6.0, 1.0]], "ccw": true}),
        ] {
            let mut marked = args.clone();
            marked["construction"] = true.into();
            assert_eq!(
                add_and_read(host, sketch, marked)["construction"],
                true,
                "{args}"
            );
        }
    });
}

#[test]
fn a_centerline_is_construction_geometry() {
    with_sketch(|host, sketch| {
        let axis = json!({"kind": "line", "points": [[0.0, 0.0], [0.9, 0.0]], "centerline": true});
        assert_eq!(add_and_read(host, sketch, axis)["construction"], true);
    });
}

#[test]
fn point_expressions_use_parameters_and_centimetres() {
    with_sketch(|host, sketch| {
        let width = json!({"name": "width", "expression": "30 mm"});
        call(host, METHOD_PARAMETERS_ADD, width);
        let line = json!({"kind": "line", "pointExprs": [["0", "0"], ["width", "2"]]});
        let line = add_and_read(host, sketch, line);
        assert_eq!(line["points"], json!([[0.0, 0.0], [3.0, 2.0]]), "{line}");

        let bad = json!({"sketchIndex": sketch, "kind": "line", "pointExprs": [["1"], ["1", "2"]]});
        let cause = call_err(host, METHOD_SKETCH_ADD_ENTITY, bad);
        assert!(cause.contains(r#"pointExprs 0 ["1"]"#), "{cause}");
        let angle = json!({
            "sketchIndex": sketch, "kind": "line", "pointExprs": [["0", "0"], ["90 deg", "2"]]
        });
        let cause = call_err(host, METHOD_SKETCH_ADD_ENTITY, angle);
        assert!(cause.contains("expected a length"), "{cause}");
    });
}

#[test]
fn a_point_with_one_coordinate_is_refused() {
    with_sketch(|host, sketch| {
        let line =
            json!({"sketchIndex": sketch, "kind": "line", "points": [[0.0, 0.0], [1], [0.5, 0.5]]});
        let cause = call_err(host, METHOD_SKETCH_ADD_ENTITY, line);
        assert!(cause.contains("point 1 [1.0]"), "{cause}");
    });
}

#[test]
fn a_sketch_index_is_a_position_and_never_another_sketch() {
    with_sketch(|host, first| {
        call(host, METHOD_SKETCH_CREATE, json!({"plane": "xz"}));
        let circle = |index: i64| json!({"sketchIndex": index, "kind": "circle", "points": [[0.0, 0.0]], "radius": "9 mm"});
        call(host, METHOD_SKETCH_ADD_ENTITY, circle(0));
        let entities = call(host, METHOD_SKETCH_ENTITIES, json!({"sketchIndex": first}));
        let kinds = entities["entities"].as_array().unwrap().iter();
        assert_eq!(kinds.filter(|item| item["kind"] == "circle").count(), 1);
        let cause = call_err(host, METHOD_SKETCH_ADD_ENTITY, circle(99));
        assert!(
            cause.contains("sketchIndex 99: expected a position below 2"),
            "{cause}"
        );

        let extrude = json!({"kind": "extrude", "args": {"sketchIndex": 0, "distance": "5 mm"}});
        call(host, METHOD_FEATURES_ADD, extrude);
    });
}

#[test]
fn a_spline_keeps_its_fit_method_and_an_unknown_one_is_refused() {
    with_sketch(|host, sketch| {
        let points = json!([[0.0, 0.0], [1.0, 2.0], [3.0, 0.5], [3.2, 0.0]]);
        let mut spline = json!({"kind": "spline", "points": points});
        assert_eq!(
            add_and_read(host, sketch, spline.clone())["fitMethod"],
            "smooth"
        );
        for method in ["smooth", "chord", "sweet"] {
            spline["fitMethod"] = method.into();
            let read = add_and_read(host, sketch, spline.clone());
            assert_eq!(read["fitMethod"], method);
        }
        spline["fitMethod"] = "round".into();
        spline["sketchIndex"] = sketch.into();
        let refused = call_err(host, METHOD_SKETCH_ADD_ENTITY, spline);
        assert!(
            refused.contains("expected smooth, chord, or sweet"),
            "{refused}"
        );
    });
}
