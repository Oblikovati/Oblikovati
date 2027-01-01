// SPDX-License-Identifier: GPL-2.0-only
//! A helix with rows and flat ends keeps them in each operation of the 3D sketch (#4405).
#![allow(unused_crate_dependencies)]

use oblikovati_api::wire::{
    METHOD_SKETCH3_D_ADD_ENTITY, METHOD_SKETCH3_D_CREATE, METHOD_SKETCH3_D_EDIT_HELIX,
    METHOD_SKETCH3_D_TRANSFORM,
};
use serde_json::{Value, json};

mod common;
use common::WireFixture;

fn varied() -> Value {
    json!({
        "sketchIndex": 0, "kind": "helical", "points": [[0.0, 0.0, 0.0]],
        "rows": [
            { "diameter": "20 mm", "pitch": "5 mm" },
            { "diameter": "30 mm", "pitch": "15 mm", "revolution": 2.0 }
        ],
        "end": { "kind": "flat", "transitionAngle": "90 deg", "flatAngle": "180 deg" }
    })
}

fn constant() -> Value {
    json!({
        "sketchIndex": 0, "kind": "helical", "points": [[0.0, 0.0, 0.0]],
        "radius": "10 mm", "pitch": "5 mm", "revolutions": 2.0
    })
}

fn with_helix(helix: Value) -> (WireFixture, u64) {
    let mut fx = WireFixture::new();
    fx.cmd(METHOD_SKETCH3_D_CREATE, json!({ "name": "S3D" }));
    let reply = fx.cmd(METHOD_SKETCH3_D_ADD_ENTITY, helix);
    let id = reply["entityId"].as_u64().expect("entity id");
    (fx, id)
}

fn variations(fx: &WireFixture) -> Vec<Value> {
    let helices = fx.sketches.spatial_sketches()[0].helices();
    helices
        .iter()
        .map(|it| serde_json::to_value(&it.variation).expect("variation"))
        .collect()
}

/// The points at the ends of each helix are where its curve has its ends.
fn assert_ends(fx: &WireFixture) {
    let sketch = &fx.sketches.spatial_sketches()[0];
    for helix in sketch.helices() {
        let ends = helix.endpoints.expect("end points");
        for (id, at_end) in ends.into_iter().zip([false, true]) {
            let place = sketch.point(id).expect("point").position;
            let (end, _) = helix.endpoint(at_end).expect("end");
            let is_near = place.iter().zip(end).all(|(a, b)| (a - b).abs() < 1e-9);
            assert!(is_near, "{place:?} {end:?}");
        }
    }
}

fn transform(op: &str) -> (Vec<Value>, Value) {
    let (mut fx, helix) = with_helix(varied());
    let source = variations(&fx).remove(0);
    let request = json!({
        "sketchIndex": 0, "op": op, "entities": [helix], "vector": [5.0, 0.0, 1.0],
        "center": [4.0, 0.0, 0.0], "axis": [1.0, 0.0, 0.0], "angle": "90 deg"
    });
    fx.cmd(METHOD_SKETCH3_D_TRANSFORM, request);
    assert_ends(&fx);
    (variations(&fx), source)
}

#[test]
fn a_moved_helix_keeps_its_rows() {
    let (found, source) = transform("move");
    assert_eq!(found, [source]);
}

#[test]
fn a_turned_helix_keeps_its_rows() {
    let (found, source) = transform("rotate");
    assert_eq!(found, [source]);
}

/// A copy of a helix was missing without an error.
#[test]
fn a_copied_helix_has_the_rows_also() {
    let (found, source) = transform("copy");
    assert_eq!(found, [source.clone(), source]);
}

#[test]
fn a_mirrored_helix_has_the_rows_also() {
    let (found, source) = transform("mirror");
    assert_eq!(found, [source.clone(), source]);
}

#[test]
fn an_edit_replies_with_the_stored_rows_and_ends() {
    let (mut fx, helix) = with_helix(constant());
    let edit = json!({
        "sketchIndex": 0, "entity": helix, "rows": varied()["rows"], "end": varied()["end"]
    });
    let view = fx.cmd(METHOD_SKETCH3_D_EDIT_HELIX, edit);
    assert_eq!(view["variable"], true);
    assert_eq!(view["rows"][1]["height"], "2 cm");
    assert_eq!(view["rows"][1]["revolution"], 2.0);
    assert_eq!(view["start"]["kind"], "natural");
    assert_eq!(view["end"]["kind"], "flat");
    let height = view["height"].as_f64().expect("height");
    assert!((height - (2.0 + 0.5 * 1.5 * 0.25)).abs() < 1e-9, "{height}");
    assert_ends(&fx);
    let (made, _) = with_helix(varied());
    assert_eq!(variations(&fx), variations(&made));
}

#[test]
fn an_edit_of_one_part_keeps_the_others() {
    let (mut fx, helix) = with_helix(varied());
    let source = variations(&fx).remove(0);
    let turned = json!({ "sketchIndex": 0, "entity": helix, "clockwise": true });
    let view = fx.cmd(METHOD_SKETCH3_D_EDIT_HELIX, turned);
    assert_eq!(view["variable"], true);
    assert_eq!(variations(&fx)[0], source);
    let constant = json!({ "sketchIndex": 0, "entity": helix, "pitch": "8 mm" });
    let view = fx.cmd(METHOD_SKETCH3_D_EDIT_HELIX, constant);
    assert_eq!(
        (&view["variable"], &view["pitch"]),
        (&json!(false), &json!(0.8))
    );
    assert_eq!(variations(&fx)[0]["end"], source["end"]);
    assert_ends(&fx);
}

#[test]
fn a_combination_that_is_not_possible_tells_its_reason() {
    let (mut fx, helix) = with_helix(varied());
    let mut both = varied();
    both["radius"] = json!("10 mm");
    let mut spiral = varied();
    spiral["mode"] = json!("spiral");
    let mut corner = varied();
    corner["end"]["transitionAngle"] = json!("0 deg");
    for (request, reason) in [
        (both, "helix with rows: got radius"),
        (spiral, "got the mode \"spiral\""),
        (corner, "transition angle 0"),
    ] {
        let cause = fx.refusal(METHOD_SKETCH3_D_ADD_ENTITY, &request);
        assert!(cause.contains(reason), "{cause}");
    }
    let taper = json!({ "sketchIndex": 0, "entity": helix, "taper": "1 mm" });
    let cause = fx.refusal(METHOD_SKETCH3_D_EDIT_HELIX, &taper);
    assert!(cause.contains("rows and a taper"), "{cause}");
    assert_eq!(variations(&fx).len(), 1, "a refusal adds nothing");
}

/// The taper was a length for each turn in one request and an angle in the other (#4405).
#[test]
fn the_taper_is_the_growth_in_one_turn_in_both_requests() {
    let mut cone = constant();
    cone["taper"] = json!("2 mm");
    let (made, _) = with_helix(cone);
    let (mut fx, helix) = with_helix(constant());
    let edit = json!({ "sketchIndex": 0, "entity": helix, "taper": "2 mm" });
    let view = fx.cmd(METHOD_SKETCH3_D_EDIT_HELIX, edit);
    let angle = |fx: &WireFixture| fx.sketches.spatial_sketches()[0].helices()[0].taper_radians;
    assert!(angle(&fx) != 0.0);
    assert_eq!(angle(&fx), angle(&made));
    let is_growth = |view: &Value| (view["taper"].as_f64().expect("taper") - 0.2).abs() < 1e-12;
    assert!(is_growth(&view), "{view}");
    let pitch = json!({ "sketchIndex": 0, "entity": helix, "pitch": "20 mm" });
    let view = fx.cmd(METHOD_SKETCH3_D_EDIT_HELIX, pitch);
    assert!(is_growth(&view), "a new pitch keeps the growth: {view}");
    let turned = json!({ "sketchIndex": 0, "entity": helix, "taper": "5 deg" });
    fx.refusal(METHOD_SKETCH3_D_EDIT_HELIX, &turned);
}
