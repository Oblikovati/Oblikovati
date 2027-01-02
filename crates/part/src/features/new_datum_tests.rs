// SPDX-License-Identifier: GPL-2.0-only
//! The name of a new work feature (#4430).
use super::super::test_args_fixture::{Fixture, fixture};
use oblikovati_api::{
    types::{WORK_AXIS_LINE, WORK_PLANE_FIXED, WORK_POINT_POSITION},
    wire::{
        METHOD_WORK_AXES_CREATE, METHOD_WORK_AXES_LIST, METHOD_WORK_PLANES_CREATE,
        METHOD_WORK_PLANES_LIST, METHOD_WORK_POINTS_CREATE, METHOD_WORK_POINTS_LIST,
    },
};
use serde_json::{Value, json};

/// The create method, the list method, the name of the list, and a request without a name.
fn requests() -> [(&'static str, &'static str, &'static str, Value); 3] {
    let zero = [0.0, 0.0, 0.0];
    let plane = json!({
        "kind": WORK_PLANE_FIXED.0, "origin": zero,
        "xAxis": [1.0, 0.0, 0.0], "yAxis": [0.0, 1.0, 0.0],
    });
    let axis = json!({"kind": WORK_AXIS_LINE.0, "origin": zero, "direction": [0.0, 0.0, 1.0]});
    let point = json!({"kind": WORK_POINT_POSITION.0, "at": zero});
    [
        (
            METHOD_WORK_PLANES_CREATE,
            METHOD_WORK_PLANES_LIST,
            "planes",
            plane,
        ),
        (METHOD_WORK_AXES_CREATE, METHOD_WORK_AXES_LIST, "axes", axis),
        (
            METHOD_WORK_POINTS_CREATE,
            METHOD_WORK_POINTS_LIST,
            "points",
            point,
        ),
    ]
}

fn named(body: &Value, name: &str) -> Value {
    let mut body = body.clone();
    body["name"] = json!(name);
    body["showName"] = json!(true);
    body
}

fn last_row(part: &mut Fixture, method: &str, list: &str) -> Value {
    let listed = part.request(method, &json!({})).unwrap();
    listed[list].as_array().unwrap().last().unwrap().clone()
}

#[test]
fn each_work_feature_takes_its_name_and_shows_it() {
    let mut part = fixture();
    for (create, list, rows, body) in requests() {
        let name = format!("my {rows}");
        let made = part
            .request(create, &named(&body, &format!(" {name} ")))
            .unwrap();
        assert_eq!(made["name"], json!(name), "{made}");
        let row = last_row(&mut part, list, rows);
        assert_eq!(
            (&row["name"], &row["showName"]),
            (&json!(name), &json!(true))
        );
        part.request(create, &body).unwrap();
        let row = last_row(&mut part, list, rows);
        assert_ne!(row["showName"], json!(true), "{row}");
        assert_ne!(row["name"], json!(name));
    }
}

#[test]
fn a_name_in_use_is_refused_and_nothing_is_made() {
    let mut part = fixture();
    for (create, _, _, body) in requests() {
        part.request(create, &named(&body, create)).unwrap();
        let before = part.doc.features().features().len();
        let refused = part.request(create, &named(&body, create)).unwrap_err();
        assert!(refused.contains(create), "{refused}");
        assert_eq!(part.doc.features().features().len(), before);
    }
}
