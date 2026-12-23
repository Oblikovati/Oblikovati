// SPDX-License-Identifier: GPL-2.0-only
//! Closed loops of arcs and lines on a plane that cuts a body (#4436).
use crate::{
    host_caller::call,
    part_harness::{TestPart, part_mm},
};
use oblikovati_api::wire::*;
use serde_json::{Value, json};

fn send(part: &mut TestPart, method: &str, args: Value) -> Value {
    call(&part.host(), method, args)
}

/// Add one curve from points in millimeters; the API reads centimeters.
fn curve(
    part: &mut TestPart,
    sketch: i64,
    kind: &str,
    points: &[[f64; 2]],
    ccw: bool,
) -> Vec<Value> {
    let points: Vec<_> = points.iter().map(|p| p.map(|v| v / 10.0)).collect();
    let variant = if kind == "arc" { "centerStartEnd" } else { "" };
    let args = json!({
        "sketchIndex": sketch, "kind": kind, "variant": variant, "points": points, "ccw": ccw
    });
    let made = send(part, METHOD_SKETCH_ADD_ENTITY, args);
    made["pointIds"]
        .as_array()
        .expect("point identities")
        .clone()
}

fn cylinder(part: &mut TestPart) {
    let _ = send(part, METHOD_SKETCH_CREATE, json!({"plane": "XY"}));
    let circle =
        json!({"sketchIndex": 0, "kind": "circle", "points": [[0, 0]], "radius": "43.1 mm"});
    let _ = send(part, METHOD_SKETCH_ADD_ENTITY, circle);
    let args =
        json!({"sketchIndex": 0, "profileIndex": 0, "distance": "55 mm", "operation": "new"});
    let _ = send(
        part,
        METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": args}),
    );
}

fn tilted_sketch(part: &mut TestPart) -> i64 {
    let plane = json!({
        "kind": "fixed-frame", "origin": [0.0, -0.03947300232920622, -0.13205652381991434],
        "xAxis": [-1.0, 0.0, 0.0], "yAxis": [0.0, 0.9581132662832115, -0.2863895406122855]
    });
    let index = send(part, METHOD_WORK_PLANES_CREATE, plane)["index"].clone();
    let made = send(part, METHOD_SKETCH_CREATE, json!({"workPlaneIndex": index}));
    made["sketchIndex"].as_i64().unwrap()
}

#[test]
fn a_loop_on_a_plane_through_a_body_is_one_profile() {
    let mut part = part_mm();
    cylinder(&mut part);
    let sketch = tilted_sketch(&mut part);
    let right = [[18.5, -12.5], [2.75, -22.205024], [18.5, 6.0]];
    let left = [[-18.5, -12.5], [-2.75, -22.205024], [-18.5, 6.0]];
    let r = curve(&mut part, sketch, "arc", &right, true);
    let l = curve(&mut part, sketch, "arc", &left, false);
    let bottom = curve(&mut part, sketch, "line", &[left[1], right[1]], false);
    let top = curve(&mut part, sketch, "line", &[left[2], right[2]], false);
    for pair in [
        [&r[1], &bottom[1]],
        [&r[2], &top[1]],
        [&l[1], &bottom[0]],
        [&l[2], &top[0]],
    ] {
        let args = json!({"sketchIndex": sketch, "kind": "coincident", "entities": pair});
        let _ = send(&mut part, METHOD_SKETCH_ADD_CONSTRAINT, args);
    }
    let found = send(
        &mut part,
        METHOD_SKETCH_PROFILES,
        json!({"sketchIndex": sketch}),
    );
    let profiles = found["profiles"].as_array().expect("profiles");
    assert_eq!(profiles.len(), 1, "{found}");
    assert_eq!(profiles[0]["closed"], true, "{found}");
    let area = profiles[0]["area"].as_f64().unwrap();
    assert!((area - 23.145_426).abs() < 1e-5, "{area}");
}

fn status(part: &mut TestPart) -> Value {
    let found = send(
        part,
        METHOD_SKETCH_CONSTRAINT_STATUS,
        json!({"sketchIndex": 0}),
    );
    let solved = send(part, METHOD_SKETCH_SOLVE, json!({"sketchIndex": 0}));
    assert_eq!(found["status"], solved["status"], "{found} and {solved}");
    found["status"].clone()
}

#[test]
fn a_sketch_reports_its_state_with_the_names_of_the_contract() {
    let mut part = part_mm();
    let _ = send(&mut part, METHOD_SKETCH_CREATE, json!({"plane": "XY"}));
    let point = json!({"sketchIndex": 0, "kind": "point", "points": [[1, 2]]});
    let point = send(&mut part, METHOD_SKETCH_ADD_ENTITY, point)["entityId"].clone();
    assert_eq!(status(&mut part), "under");
    let fix = json!({"sketchIndex": 0, "kind": "fix", "entities": [point]});
    let _ = send(&mut part, METHOD_SKETCH_ADD_CONSTRAINT, fix);
    assert_eq!(status(&mut part), "well");
}
