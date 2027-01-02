// SPDX-License-Identifier: GPL-2.0-only
//! `sketch3d.transform` moves the curves that have a place, and refuses the others (#4430).
#![allow(unused_crate_dependencies)]

use oblikovati_api::wire::{
    METHOD_SKETCH3_D_ADD_ENTITY, METHOD_SKETCH3_D_CREATE, METHOD_SKETCH3_D_TRANSFORM,
};
use serde_json::{Value, json};

mod common;
use common::WireFixture;

fn with_curve(curve: Value) -> (WireFixture, u64) {
    let mut fx = WireFixture::new();
    fx.cmd(METHOD_SKETCH3_D_CREATE, json!({"name": "S3D"}));
    let reply = fx.cmd(METHOD_SKETCH3_D_ADD_ENTITY, curve);
    let id = reply["entityId"].as_u64().expect("entity id");
    (fx, id)
}

/// The ends of the axis and the start of the helix.
fn helix_places(fx: &WireFixture) -> [[f64; 3]; 3] {
    let helix = &fx.sketches.spatial_sketches()[0].helices()[0];
    [helix.axis_start, helix.axis_end, helix.start_point]
}

#[test]
fn a_rotation_turns_a_helix_with_its_axis() {
    let (mut fx, helix) = with_curve(json!({
        "sketchIndex": 0, "kind": "helical", "points": [[0.0, 0.0, 0.0]],
        "radius": "10 mm", "pitch": "5 mm", "revolutions": 2.0
    }));
    let before = helix_places(&fx);
    let request = json!({
        "sketchIndex": 0, "op": "rotate", "entities": [helix],
        "center": [1.0, 0.0, 0.0], "axis": [1.0, 0.0, 0.0], "angle": "90 deg"
    });
    fx.cmd(METHOD_SKETCH3_D_TRANSFORM, request);
    let after = helix_places(&fx);
    assert_ne!(before, after);
    for ([x, y, z], new) in before.into_iter().zip(after) {
        let wanted = [x, -z, y];
        let is_near = new.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 1e-9);
        assert!(is_near, "expected {wanted:?}, got {new:?}");
    }
}

#[test]
fn an_equation_curve_refuses_a_movement_and_a_rotation() {
    let (mut fx, curve) = with_curve(json!({
        "sketchIndex": 0, "kind": "equationCurve",
        "xExpr": "20*t", "yExpr": "0", "zExpr": "20*t", "t0": 0.0, "t1": 1.0
    }));
    for op in ["move", "rotate"] {
        let request = json!({
            "sketchIndex": 0, "op": op, "entities": [curve], "vector": [1.0, 0.0, 0.0],
            "center": [0.0, 0.0, 0.0], "angle": "90 deg"
        });
        let reason = refusal(&mut fx, &request);
        let wanted = format!("cannot {op} equation curve {curve}");
        assert!(reason.contains(&wanted), "{reason}");
    }
}

#[test]
fn a_mirror_adds_a_copy_across_the_plane_and_needs_the_plane() {
    let (mut fx, line) = with_curve(json!({
        "sketchIndex": 0, "kind": "line", "points": [[1.0, 0.0, 0.0], [3.0, 2.0, 1.0]]
    }));
    let mut request = json!({
        "sketchIndex": 0, "op": "mirror", "entities": [line], "center": [-1.0, 5.0, 0.0],
        "axis": [2.0, 0.0, 0.0]
    });
    let reply = fx.cmd(METHOD_SKETCH3_D_TRANSFORM, request.clone());
    assert_eq!(reply["created"].as_array().map(Vec::len), Some(1));
    let sketch = &fx.sketches.spatial_sketches()[0];
    let ends = sketch.lines()[1].endpoints;
    let ends = ends.map(|id| sketch.point(id).expect("end").position);
    assert_eq!(ends, [[-3.0, 0.0, 0.0], [-5.0, 2.0, 1.0]]);
    for field in ["center", "axis"] {
        let mut request = request.clone();
        request.as_object_mut().expect("request").remove(field);
        assert!(refusal(&mut fx, &request).contains(field), "{field}");
    }
    request["entities"] = json!([]);
    assert!(refusal(&mut fx, &request).contains("expected points or curves"));
    assert_eq!(fx.sketches.spatial_sketches()[0].lines().len(), 2);
}

fn refusal(fx: &mut WireFixture, request: &Value) -> String {
    fx.refusal(METHOD_SKETCH3_D_TRANSFORM, request)
}

/// The copy of these curves was missing without an error (#4405).
#[test]
fn a_copy_of_an_arc_and_of_a_spline_is_in_the_reply() {
    for curve in [
        json!({"sketchIndex": 0, "kind": "arc", "ccw": true,
            "points": [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]}),
        json!({"sketchIndex": 0, "kind": "spline",
            "points": [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 2.0]]}),
    ] {
        let (mut fx, id) = with_curve(curve.clone());
        let request = json!({
            "sketchIndex": 0, "op": "copy", "entities": [id], "vector": [0.0, 0.0, 3.0]
        });
        let reply = fx.cmd(METHOD_SKETCH3_D_TRANSFORM, request);
        assert_eq!(
            reply["created"].as_array().map(Vec::len),
            Some(1),
            "{curve}"
        );
        let sketch = &fx.sketches.spatial_sketches()[0];
        assert_eq!(sketch.arcs().len() + sketch.splines().len(), 2, "{curve}");
    }
}

/// The plane of the arc stayed when its points turned (#4405).
#[test]
fn a_rotation_turns_the_plane_of_an_arc() {
    let (mut fx, arc) = with_curve(json!({
        "sketchIndex": 0, "kind": "arc", "ccw": true,
        "points": [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]
    }));
    let request = json!({
        "sketchIndex": 0, "op": "rotate", "entities": [arc],
        "center": [0.0, 0.0, 0.0], "axis": [1.0, 0.0, 0.0], "angle": "90 deg"
    });
    fx.cmd(METHOD_SKETCH3_D_TRANSFORM, request);
    let normal = fx.sketches.spatial_sketches()[0].arcs()[0].normal;
    let is_near = normal
        .iter()
        .zip([0.0, -1.0, 0.0])
        .all(|(a, b)| (a - b).abs() < 1e-9);
    assert!(is_near, "expected [0, -1, 0], got {normal:?}");
}
