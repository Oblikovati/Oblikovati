// SPDX-License-Identifier: GPL-2.0-only
//! `sketch.projectSilhouette` gives exact curves on the plane of the sketch (#4397).

use super::{
    host_caller::{call, call_err},
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

/// Run `check` on a part that has one feature from a sketch on the XY plane. `feature` gets the
/// identity of the last entity.
fn with_part(
    entities: &[Value],
    feature: impl Fn(&Value) -> Value,
    check: impl FnOnce(&dyn Caller),
) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");
    let part = json!({"type": "part", "name": "P"});
    call(&host, METHOD_DOCUMENTS_CREATE, part);
    call(&host, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let mut last = Value::Null;
    for entity in entities {
        last = call(&host, METHOD_SKETCH_ADD_ENTITY, entity.clone())["entityId"].clone();
    }
    call(&host, METHOD_FEATURES_ADD, feature(&last));
    check(&host);
}

fn cylinder(check: impl FnOnce(&dyn Caller)) {
    let circle = json!({"sketchIndex": 0, "kind": "circle", "points": [[0, 0]], "radius": "10 mm"});
    let extrude = json!({"kind": "extrude", "args": {"sketchIndex": 0, "distance": "20 mm"}});
    with_part(&[circle], |_| extrude.clone(), check);
}

/// Project on a new sketch and give its curves from `sketch.entities`.
fn outline(host: &dyn Caller, plane: &str, mut args: Value) -> Vec<Value> {
    let sketch = call(host, METHOD_SKETCH_CREATE, json!({ "plane": plane }))["sketchIndex"].clone();
    args["sketchIndex"] = sketch.clone();
    let created = call(host, METHOD_SKETCH_PROJECT_SILHOUETTE, args)["created"].clone();
    let listed = call(
        host,
        METHOD_SKETCH_ENTITIES,
        json!({ "sketchIndex": sketch }),
    );
    let created = created.as_array().unwrap();
    let entities = listed["entities"].as_array().unwrap().iter();
    entities
        .filter(|item| created.contains(&item["id"]))
        .cloned()
        .collect()
}

fn x_of(point: &Value) -> f64 {
    point[0].as_f64().unwrap()
}

#[test]
fn a_cylinder_from_the_side_gives_two_lines() {
    cylinder(|host| {
        let curves = outline(host, "xz", json!({"faceRef": "all"}));
        assert_eq!(curves.len(), 2, "{curves:?}");
        for line in &curves {
            assert_eq!(line["kind"], "line");
            assert_eq!(line["construction"], true);
            let x = [&line["points"][0], &line["points"][1]].map(x_of);
            assert!((x[0].abs() - 1.0).abs() < 1e-9 && (x[0] - x[1]).abs() < 1e-9);
        }
    });
}

#[test]
fn the_proximity_point_selects_one_line_of_a_cylinder() {
    cylinder(|host| {
        let args = json!({"faceRef": "all", "proximityPoint": [2.0, 0.0, 1.0]});
        let curves = outline(host, "xz", args);
        assert_eq!(curves.len(), 1, "{curves:?}");
        let x = curves[0]["points"][0][0].as_f64().unwrap();
        // The x axis of the XZ sketch can point to -X, thus the model point decides.
        assert!((x.abs() - 1.0).abs() < 1e-9);
        let args = json!({"faceRef": "all", "proximityPoint": [-2.0, 0.0, 1.0]});
        let other = outline(host, "xz", args);
        let other = other[0]["points"][0][0].as_f64().unwrap();
        assert!(
            (other + x).abs() < 1e-9,
            "{x} and {other}: expected opposite lines"
        );
    });
}

#[test]
fn the_edges_of_a_cylinder_face_come_with_include_boundary() {
    cylinder(|host| {
        let args = json!({"faceRef": "body/0", "includeBoundary": true});
        let curves = outline(host, "xz", args);
        assert!(curves.len() >= 2, "{curves:?}");
        let refused = |reference: &str| {
            let args = json!({"sketchIndex": 0, "faceRef": reference});
            call_err(host, METHOD_SKETCH_PROJECT_SILHOUETTE, args)
        };
        assert!(refused("face/99").contains("face/99"));
        assert!(refused("body/7").contains("body/7"));
        assert!(refused("nokey").contains("nokey"));
    });
}

#[test]
fn a_sphere_gives_one_circle() {
    let entities = [
        json!({"sketchIndex": 0, "kind": "arc", "points": [[0, 0], [0, -1.5], [0, 1.5]], "ccw": true}),
        json!({"sketchIndex": 0, "kind": "line", "points": [[0, 1.5], [0, -1.5]]}),
    ];
    let revolve = |axis: &Value| {
        let args =
            json!({"sketchIndex": 0, "axisRef": format!("entity/{axis}"), "angle": "360 deg"});
        json!({"kind": "revolve", "args": args})
    };
    with_part(&entities, revolve, |host| {
        let curves = outline(host, "xz", json!({"faceRef": "all"}));
        assert_eq!(curves.len(), 1, "{curves:?}");
        assert_eq!(curves[0]["kind"], "circle");
        let radius = curves[0]["radius"].as_f64().unwrap();
        assert!((radius - 1.5).abs() < 1e-9, "{radius}");
    });
}
