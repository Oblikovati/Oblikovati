// SPDX-License-Identifier: GPL-2.0-only
//! A surface or a point that lost its curve keeps its place and its mark in the file (#4405).
use crate::{
    base_feature_from_handle::save_and_reopen,
    host_caller::call,
    part_harness::{TestPart, part_mm},
};
use oblikovati_api::{types::WORK_POINT_MIDPOINT_OF_EDGE, wire::*};
use serde_json::{Value, json};

fn add(part: &mut TestPart, kind: &str, args: Value) -> Value {
    let request = json!({"kind": kind, "args": args});
    call(&part.host(), METHOD_FEATURES_ADD, request)["id"].clone()
}

fn line(part: &mut TestPart, start: [f64; 3], end: [f64; 3]) -> Value {
    let args = json!({"shape": "line", "points": [start, end]});
    add(part, "keypointCurve", args)
}

/// A flat square of 100 x 100 mm, and the first of its four lines.
fn add_square(part: &mut TestPart) -> [Value; 2] {
    let [a, b, c, d] = [[0., 0.], [10., 0.], [10., 10.], [0., 10.]].map(|[x, y]| [x, y, 0.0]);
    let sides = [(a, b), (d, c), (a, d), (b, c)];
    let sides = sides.map(|(start, end)| line(part, start, end));
    let side = |index: usize| json!({"featureId": sides[index]});
    let args = json!({"c0": side(0), "c1": side(1), "d0": side(2), "d1": side(3)});
    let square = add(part, "square", args);
    [square, sides[0].clone()]
}

fn health(part: &mut TestPart, id: &Value) -> String {
    let reply = call(&part.host(), METHOD_FEATURES_GET, json!({"id": id}));
    let health = reply["feature"]["health"].as_str();
    health.unwrap_or_default().to_owned()
}

/// The body of the only surface, without its place in the list.
fn surface(part: &mut TestPart) -> Value {
    let reply = call(&part.host(), METHOD_BODY_LIST, json!({}));
    let bodies = reply["bodies"].as_array().unwrap().iter();
    let mut surfaces = bodies.filter(|body| body["faces"] == 1);
    let mut body = surfaces.next().expect("the square").clone();
    assert!(surfaces.next().is_none(), "expected one surface");
    body.as_object_mut().unwrap().remove("index");
    body
}

#[test]
fn a_file_keeps_the_surface_and_the_mark_of_its_broken_history() {
    let mut part = part_mm();
    let [square, side] = add_square(&mut part);
    let linked = surface(&mut part);
    call(&part.host(), METHOD_FEATURES_DELETE, json!({"id": side}));
    assert_eq!(health(&mut part, &square), "History broken");
    assert_eq!(surface(&mut part), linked);
    save_and_reopen(&mut part);
    assert_eq!(health(&mut part, &square), "History broken");
    assert_eq!(surface(&mut part), linked);
}

#[test]
fn a_file_keeps_the_point_and_the_name_of_its_lost_curve() {
    let mut part = part_mm();
    let curve = line(&mut part, [0.0; 3], [10.0, 0.0, 0.0]);
    let bodies = call(&part.host(), METHOD_BODY_LIST, json!({}));
    let edge = bodies["bodies"][0]["edgeKeys"][0].as_str();
    let edge = format!("edge:{}", edge.expect("the edge of the line"));
    let request = json!({"kind": WORK_POINT_MIDPOINT_OF_EDGE.0, "refs": [edge]});
    call(&part.host(), METHOD_WORK_POINTS_CREATE, request);
    call(&part.host(), METHOD_FEATURES_DELETE, json!({"id": curve}));
    let point = |part: &mut TestPart| {
        let points = call(&part.host(), METHOD_WORK_POINTS_LIST, json!({}));
        points["points"][1].clone()
    };
    let lost = point(&mut part);
    assert_eq!(lost["position"], json!([5.0, 0.0, 0.0]));
    assert_eq!(lost["healthy"], false);
    assert!(
        lost["reason"]
            .as_str()
            .unwrap()
            .starts_with("lost reference: "),
        "{lost}"
    );
    save_and_reopen(&mut part);
    assert_eq!(point(&mut part), lost);
}
