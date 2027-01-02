// SPDX-License-Identifier: GPL-2.0-only
//! The shown lengths and the kinds of a placed plane (#4430).
use super::super::super::test_args_fixture::{Fixture, fixture};
use crate::PartCodec;
use oblikovati_api::{
    types::{WORK_PLANE_FIXED, WORK_PLANE_OFFSET, WORK_PLANE_SLICE, WORK_PLANE_VIEW},
    wire::{METHOD_WORK_PLANES_CREATE, METHOD_WORK_PLANES_LIST},
};
use serde_json::{Value, json};

const HALF: f64 = std::f64::consts::FRAC_1_SQRT_2;

fn last(part: &mut Fixture) -> Value {
    let listed = part.request(METHOD_WORK_PLANES_LIST, &json!({})).unwrap();
    listed["planes"].as_array().unwrap().last().unwrap().clone()
}

fn framed(kind: &str) -> Value {
    json!({
        "kind": kind, "origin": [1.0, 2.0, 3.0],
        "xaxis": [0.0, 1.0, 0.0], "yaxis": [0.0, 0.0, 1.0], "size": ["4 cm", "20 mm"],
    })
}

#[test]
fn a_plane_keeps_its_kind_its_axes_and_its_two_lengths() {
    let mut part = fixture();
    for kind in [WORK_PLANE_VIEW, WORK_PLANE_SLICE, WORK_PLANE_FIXED] {
        let body = framed(&kind.0);
        part.request(METHOD_WORK_PLANES_CREATE, &body).unwrap();
        part.doc = PartCodec::load_opd(&PartCodec::save_opd(&part.doc).unwrap()).unwrap();
        let row = last(&mut part);
        for key in ["kind", "origin", "xaxis", "yaxis"] {
            assert_eq!(row[key], body[key], "{key} {row}");
        }
        assert_eq!(row["normal"], json!([1.0, 0.0, 0.0]));
        assert_eq!(row["size"], json!([[1.0, 0.0, 2.0], [1.0, 4.0, 4.0]]));
    }
}

#[test]
fn the_lengths_go_along_the_axes_of_a_turned_plane() {
    let mut part = fixture();
    let body = json!({
        "kind": WORK_PLANE_VIEW.0, "origin": [0.0, 0.0, 0.0],
        "xaxis": [HALF, HALF, 0.0], "yaxis": [0.0, 0.0, 1.0], "size": ["2 cm", "2 cm"],
    });
    part.request(METHOD_WORK_PLANES_CREATE, &body).unwrap();
    let corner = &last(&mut part)["size"][1];
    for (place, wanted) in [HALF, HALF, 1.0].into_iter().enumerate() {
        let got = corner[place].as_f64().unwrap();
        assert!((got - wanted).abs() < 1e-12, "{corner}");
    }
}

#[test]
fn a_wrong_size_is_refused_by_name() {
    let mut part = fixture();
    for size in [
        json!(["1 cm"]),
        json!(["1 cm", "0 cm"]),
        json!(["1 cm", "30 deg"]),
    ] {
        let mut body = framed(&WORK_PLANE_VIEW.0);
        body["size"] = size;
        let refused = part.request(METHOD_WORK_PLANES_CREATE, &body).unwrap_err();
        assert!(refused.contains("size"), "{refused}");
    }
}

#[test]
fn a_plane_that_follows_another_one_can_have_a_size() {
    let mut part = fixture();
    let body = json!({
        "kind": WORK_PLANE_OFFSET.0, "refs": ["origin/plane/xy"], "offset": "1 cm",
        "size": ["6", "8"],
    });
    part.request(METHOD_WORK_PLANES_CREATE, &body).unwrap();
    // The document unit is mm.
    let size: [[f64; 3]; 2] = serde_json::from_value(last(&mut part)["size"].clone()).unwrap();
    for (got, wanted) in size
        .as_flattened()
        .iter()
        .zip([-0.3, -0.4, 1.0, 0.3, 0.4, 1.0])
    {
        assert!((got - wanted).abs() < 1e-12, "{size:?}");
    }
}
