// SPDX-License-Identifier: GPL-2.0-only
//! An index of the API is a position, also when features are between the sketches (#4437).
use crate::{
    host_caller::{call, call_err},
    part_harness::{TestPart, part_mm},
};
use oblikovati_api::wire::*;
use serde_json::{Value, json};

fn send(part: &mut TestPart, method: &str, args: Value) -> Value {
    call(&part.host(), method, args)
}

fn add(part: &mut TestPart, kind: &str, args: Value) -> Value {
    send(
        part,
        METHOD_FEATURES_ADD,
        json!({"kind": kind, "args": args}),
    )
}

fn square(part: &mut TestPart, sketch: &Value, side: &str) {
    let args = json!({"sketchIndex": sketch, "width": side, "height": side});
    let made = send(part, METHOD_SKETCH_RECTANGLE, args);
    assert_eq!(&made["sketchIndex"], sketch);
}

/// A 10 mm square, its extrusion, and then a 20 mm square; returns the second index.
fn part_with_a_feature_between_two_sketches() -> (TestPart, Value) {
    let mut part = part_mm();
    let first = send(&mut part, METHOD_SKETCH_CREATE, json!({"plane": "XY"}));
    assert_eq!(first["sketchIndex"], 0);
    square(&mut part, &first["sketchIndex"], "10 mm");
    let prism =
        json!({"sketchIndex": 0, "profileIndex": 0, "distance": "5 mm", "operation": "new"});
    let _ = add(&mut part, "extrude", prism);
    let second = send(&mut part, METHOD_SKETCH_CREATE, json!({"plane": "XZ"}));
    square(&mut part, &second["sketchIndex"], "20 mm");
    (part, second["sketchIndex"].clone())
}

#[test]
fn each_sketch_reply_gives_the_position() {
    let (mut part, second) = part_with_a_feature_between_two_sketches();
    assert_eq!(second, 1);
    let list = send(&mut part, METHOD_SKETCH_LIST, json!({}));
    let indexes: Vec<_> = (list["sketches"].as_array().unwrap().iter())
        .map(|sketch| sketch["index"].clone())
        .collect();
    assert_eq!(indexes, [json!(0), json!(1)]);
    for method in [METHOD_SKETCH_SOLVE, METHOD_SKETCH_EDIT] {
        let reply = send(&mut part, method, json!({"sketchIndex": 1}));
        assert_eq!(reply["sketchIndex"], 1, "{method}");
    }
    let shown = send(&mut part, METHOD_SKETCH_GET, json!({"sketchIndex": 1}));
    assert_eq!(
        (&shown["index"], &shown["plane"]),
        (&json!(1), &json!("XZ"))
    );
}

#[test]
fn a_number_that_is_only_an_identity_is_refused() {
    let (mut part, _) = part_with_a_feature_between_two_sketches();
    let identity = part.workspace.sketch_at_wire_index(1).expect("identity");
    assert!(identity > 1);
    let args = json!({"sketchIndex": identity});
    let refusal = call_err(&part.host(), METHOD_SKETCH_GET, args);
    assert!(refusal.contains("a position below 2"), "{refusal}");
}

#[test]
fn a_feature_takes_the_sketch_at_the_position() {
    let (mut part, second) = part_with_a_feature_between_two_sketches();
    let prism = json!({
        "sketchIndex": second, "profileIndex": 0, "distance": "5 mm", "operation": "new"
    });
    let _ = add(&mut part, "extrude", prism);
    let mut volumes = part.body_volumes_mm3();
    volumes.sort_by(f64::total_cmp);
    assert!(
        (volumes[0] - 500.0).abs() < 1e-6 && (volumes[1] - 2000.0).abs() < 1e-6,
        "{volumes:?}"
    );
}

#[test]
fn a_deleted_sketch_moves_the_later_positions() {
    let mut part = part_mm();
    for plane in ["XY", "XZ", "YZ"] {
        let _ = send(&mut part, METHOD_SKETCH_CREATE, json!({"plane": plane}));
    }
    let _ = send(&mut part, METHOD_SKETCH_DELETE, json!({"sketchIndex": 1}));
    let last = send(&mut part, METHOD_SKETCH_GET, json!({"sketchIndex": 1}));
    assert_eq!((&last["index"], &last["plane"]), (&json!(1), &json!("YZ")));
}

#[test]
fn a_new_work_feature_replies_with_its_place_in_the_list() {
    let (mut part, _) = part_with_a_feature_between_two_sketches();
    let plane = json!({"kind": "fixed", "origin": [0.0, 0.0, 3.0]});
    let axis =
        json!({"kind": "plane-intersection", "refs": ["origin/plane/xy", "origin/plane/xz"]});
    let point = json!({"kind": "position", "at": [1.0, 2.0, 3.0]});
    let rows = [
        (
            METHOD_WORK_PLANES_CREATE,
            METHOD_WORK_PLANES_LIST,
            "planes",
            plane,
            3,
        ),
        (
            METHOD_WORK_AXES_CREATE,
            METHOD_WORK_AXES_LIST,
            "axes",
            axis,
            3,
        ),
        (
            METHOD_WORK_POINTS_CREATE,
            METHOD_WORK_POINTS_LIST,
            "points",
            point,
            1,
        ),
    ];
    for (create, list, field, args, place) in rows {
        let made = send(&mut part, create, args);
        assert_eq!(made["index"], place, "{create}");
        let listed = send(&mut part, list, json!({}));
        let rows = listed[field].as_array().unwrap();
        let indexes = rows.iter().map(|row| row["index"].as_u64().unwrap());
        assert!(indexes.eq(0..rows.len() as u64), "{listed}");
        assert_eq!(rows[place]["ref"], made["ref"]);
    }
}

#[test]
fn a_work_plane_index_places_a_sketch_and_a_flip() {
    let (mut part, _) = part_with_a_feature_between_two_sketches();
    let plane = json!({"kind": "fixed", "origin": [0.0, 0.0, 3.0]});
    let plane = send(&mut part, METHOD_WORK_PLANES_CREATE, plane);
    let on = json!({"workPlaneIndex": plane["index"]});
    let sketch = send(&mut part, METHOD_SKETCH_CREATE, on);
    square(&mut part, &sketch["sketchIndex"], "20 mm");
    let prism = json!({
        "sketchIndex": sketch["sketchIndex"], "distance": "2 mm", "operation": "new"
    });
    let _ = add(&mut part, "extrude", prism);
    let heights: Vec<f64> = (part.body_properties().iter())
        .map(|body| body.centroid_z_mm)
        .collect();
    assert!(
        heights.iter().any(|z| (z - 31.0).abs() < 1e-6),
        "{heights:?}"
    );
    let flipped = send(
        &mut part,
        METHOD_WORK_PLANES_FLIP_NORMAL,
        json!({"index": 3}),
    );
    assert_eq!(flipped["plane"]["index"], 3);
    let refusal = call_err(
        &part.host(),
        METHOD_WORK_PLANES_FLIP_NORMAL,
        json!({"index": 2}),
    );
    assert!(
        refusal.contains("the index of a user work-plane, from 3 below 4"),
        "{refusal}"
    );
}

#[test]
fn the_first_three_work_plane_indexes_are_the_origin_planes() {
    let mut part = part_mm();
    for (index, plane) in ["YZ", "XZ", "XY"].into_iter().enumerate() {
        let made = send(
            &mut part,
            METHOD_SKETCH_CREATE,
            json!({"workPlaneIndex": index}),
        );
        let args = json!({"sketchIndex": made["sketchIndex"]});
        let shown = send(&mut part, METHOD_SKETCH_GET, args);
        assert_eq!(shown["plane"], plane);
    }
}

#[test]
fn an_add_in_selects_a_sketch_and_its_entities_by_their_reference_keys() {
    let (mut part, second) = part_with_a_feature_between_two_sketches();
    let identity = part.workspace.sketch_at_wire_index(1).unwrap();
    let index = json!({"sketchIndex": second});
    let sketch = send(&mut part, METHOD_SKETCH_REFERENCE_KEY, index.clone());
    let entities = send(&mut part, METHOD_SKETCH_ENTITIES, index);
    let entity = &entities["entities"][0];
    let refs = json!([sketch["referenceKey"], entity["referenceKey"]]);
    let selected = send(&mut part, METHOD_MODEL_SELECT, json!({"refs": refs}));
    let expected = json!([
        format!("sketch:{identity}"),
        format!("sketch:{identity}/entity/{}", entity["id"])
    ]);
    assert_eq!(selected["refs"], expected);
    let left = send(
        &mut part,
        METHOD_MODEL_DESELECT,
        json!({"refs": [entity["referenceKey"]]}),
    );
    assert_eq!(left["refs"], json!([format!("sketch:{identity}")]));
}
