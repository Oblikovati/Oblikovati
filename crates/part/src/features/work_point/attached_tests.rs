// SPDX-License-Identifier: GPL-2.0-only
//! Points at fixed parameters of a curve or a surface, in the API and in the file (#4430).
use crate::{
    PartCodec,
    features::test_args_fixture::{Fixture, fixture},
};
use oblikovati_api::{
    types::{WORK_POINT_ON_CURVE, WORK_POINT_ON_SURFACE},
    wire::{
        METHOD_FEATURES_DELETE, METHOD_FEATURES_EDIT, METHOD_WORK_POINTS_CREATE,
        METHOD_WORK_POINTS_LIST,
    },
};
use serde_json::{Value, json};

fn last(part: &mut Fixture) -> Value {
    let listed = part.request(METHOD_WORK_POINTS_LIST, &json!({})).unwrap();
    listed["points"].as_array().unwrap().last().unwrap().clone()
}

fn reopen(part: &mut Fixture) {
    part.doc = PartCodec::load_opd(&PartCodec::save_opd(&part.doc).unwrap()).unwrap();
}

fn assert_near(found: &Value, wanted: &[f64]) {
    let found: Vec<f64> = serde_json::from_value(found.clone()).unwrap();
    assert_eq!(found.len(), wanted.len(), "{found:?}");
    for (a, b) in found.iter().zip(wanted) {
        assert!((a - b).abs() < 1e-7, "{found:?} {wanted:?}");
    }
}

fn create(part: &mut Fixture, mut body: Value, attachment: &Value) -> Result<Value, String> {
    body["attachment"] = attachment.clone();
    part.request(METHOD_WORK_POINTS_CREATE, &body)
}

fn on_curve(param: f64) -> Value {
    json!({ "kind": WORK_POINT_ON_CURVE.0, "param": param })
}

fn on_surface(uv: [f64; 2]) -> Value {
    json!({ "kind": WORK_POINT_ON_SURFACE.0, "uv": uv })
}

/// A flat surface of 6 x 6 cm.
fn surface_part() -> (Fixture, Value) {
    let mut part = fixture();
    let body = part.add_surface(0.0, 0.0);
    let feature: u64 = body.trim_start_matches("body:").parse().unwrap();
    (part, json!({ "featureId": feature }))
}

#[test]
fn a_point_on_a_surface_keeps_its_parameters_in_the_file() {
    let (mut part, surface) = surface_part();
    create(&mut part, on_surface([0.25, 0.625]), &surface).unwrap();
    let before = last(&mut part);
    reopen(&mut part);
    let after = last(&mut part);
    assert_eq!(before, after);
    assert_eq!(after["kind"], "on-surface");
    assert_eq!(after["uv"], json!([0.25, 0.625]));
    assert_eq!(after["attachment"]["featureId"], surface["featureId"]);
    assert_eq!(after["healthy"], true);
    let frame = &after["frame"];
    for side in ["tangentU", "tangentV", "normal"] {
        let side: [f64; 3] = serde_json::from_value(frame[side].clone()).unwrap();
        assert!((crate::vec3::norm(side) - 1.0).abs() < 1e-12, "{frame}");
    }
    assert!(frame.get("tangent").is_none(), "{frame}");
}

#[test]
fn a_point_on_a_sketch_curve_has_the_directions_of_the_curve() {
    let mut part = fixture();
    // The side from (2, 0) to (2, 1).
    let line = json!({ "sketchIndex": 0, "entityId": 1 });
    create(&mut part, on_curve(0.25), &line).unwrap();
    reopen(&mut part);
    let row = last(&mut part);
    assert_eq!(row["attachment"], line);
    assert_eq!(row["param"], 0.25);
    assert_near(&row["position"], &[2.0, 0.25, 0.0]);
    assert_near(&row["frame"]["tangent"], &[0.0, 1.0, 0.0]);
    assert!(row["frame"]["binormal"].is_array() && row["frame"].get("tangentU").is_none());
}

#[test]
fn a_point_on_an_edge_of_a_body_follows_the_body() {
    let mut part = fixture();
    part.add_box();
    let edge = json!({ "referenceKey": part.edge([1.0, 0.0, 1.0]) });
    let body = json!({ "kind": WORK_POINT_ON_CURVE.0, "at": [9.0, 9.0, 0.5] });
    create(&mut part, body, &edge).unwrap();
    let row = last(&mut part);
    assert_near(&row["position"], &[1.0, 0.0, 0.5]);
    assert_eq!(row["attachment"]["referenceKey"], edge["referenceKey"]);
}

#[test]
fn a_place_gives_the_nearest_parameters_inside_the_surface() {
    let (mut part, surface) = surface_part();
    let body = json!({ "kind": WORK_POINT_ON_SURFACE.0, "at": [3.0, 9.0, 2.0] });
    create(&mut part, body, &surface).unwrap();
    assert_near(&last(&mut part)["position"], &[3.0, 6.0, 0.0]);
}

#[test]
fn a_wrong_place_is_refused_and_leaves_no_point() {
    let (mut part, surface) = surface_part();
    let count = part.doc.features().features().len();
    let line = json!({ "sketchIndex": 0, "entityId": 0 });
    let mut mixed = on_curve(0.5);
    mixed["uv"] = json!([0.5, 0.5]);
    let none = json!({ "kind": WORK_POINT_ON_CURVE.0 });
    for (body, attachment, text) in [
        (on_surface([1.5, 0.5]), &surface, "range"),
        (on_curve(-0.5), &line, "range"),
        (mixed, &line, "uv"),
        (none, &line, "parameters"),
        (on_curve(0.5), &json!({}), "attachment"),
        (on_curve(0.5), &json!({ "sketchIndex": 7 }), "7"),
        (json!({ "kind": "position" }), &line, "attachment"),
    ] {
        let refused = create(&mut part, body, attachment).unwrap_err();
        assert!(refused.contains(text), "{text}: {refused}");
    }
    assert_eq!(part.doc.features().features().len(), count);
}

/// The box becomes 5 mm high, thus the edge ends below the point (P3-1 of Construction Point).
#[test]
fn a_shorter_edge_keeps_the_parameter_and_moves_the_point_to_its_end() {
    let mut part = fixture();
    part.add_box();
    let solid = part.doc.features().features().last().unwrap().id();
    let edge = json!({ "referenceKey": part.edge([1.0, 0.0, 1.0]) });
    create(&mut part, on_curve(1.5), &edge).unwrap();
    let before = last(&mut part);
    assert!(before.get("outOfRange").is_none(), "{before}");
    let scalars = json!([{ "index": 0, "value": "5 mm" }]);
    let body = json!({ "id": solid.0, "scalars": scalars });
    part.request(METHOD_FEATURES_EDIT, &body).unwrap();
    let after = last(&mut part);
    assert_near(&after["position"], &[1.0, 0.0, 0.5]);
    assert_eq!(
        [&after["param"], &after["outOfRange"]],
        [&json!(1.5), &json!(true)]
    );
    assert_eq!(after["healthy"], true);
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    assert_eq!(evaluated.points_out_of_range(&part.doc).len(), 1);
}

/// A surface and a solid both leave a free point with the last place (T3 of Construction Point).
#[test]
fn a_deleted_parent_leaves_a_free_point_at_its_place() {
    let (mut part, surface) = surface_part();
    create(&mut part, on_surface([0.25, 0.5]), &surface).unwrap();
    let place = last(&mut part)["position"].clone();
    let parent = json!({ "id": surface["featureId"] });
    part.request(METHOD_FEATURES_DELETE, &parent).unwrap();
    let free = last(&mut part);
    assert_eq!(free["position"], place);
    assert!(free.get("attachment").is_none(), "{free}");

    let mut part = fixture();
    part.add_box();
    let parent = part.doc.features().features().last().unwrap().id();
    let edge = json!({ "referenceKey": part.edge([1.0, 0.0, 1.0]) });
    create(&mut part, on_curve(0.5), &edge).unwrap();
    let place = last(&mut part)["position"].clone();
    part.request(METHOD_FEATURES_DELETE, &json!({ "id": parent.0 }))
        .unwrap();
    assert_eq!(last(&mut part)["position"], place);
}
