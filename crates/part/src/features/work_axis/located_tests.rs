// SPDX-License-Identifier: GPL-2.0-only
//! The ends of a work axis (#4430).
use super::super::super::{
    PartFeatureKind, PartFeatureSlice,
    test_args_fixture::{Fixture, fixture, identity_in, typed},
};
use super::*;
use crate::{PartCodec, feature::FeatureId};
use oblikovati_api::{
    types::{WORK_AXIS_LINE, WORK_AXIS_TWO_POINTS},
    wire::{METHOD_FEATURES_EDIT, METHOD_WORK_AXES_LIST},
};

fn vector(part: &mut Fixture, body: Value) -> Result<Value, String> {
    let mut body = body;
    body["kind"] = json!(WORK_AXIS_LINE.0);
    part.request(METHOD_WORK_AXES_CREATE, &body)
}

fn last(part: &mut Fixture) -> Value {
    let listed = part.request(METHOD_WORK_AXES_LIST, &json!({})).unwrap();
    listed["axes"].as_array().unwrap().last().unwrap().clone()
}

fn ends(part: &mut Fixture, id: u64) -> Vec<[f64; 3]> {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let shapes = evaluated.datum_shapes(&part.doc);
    let name = format!("axis/{id}");
    let shape = shapes.into_iter().find(|(key, ..)| *key == name);
    shape.unwrap().2
}

#[test]
fn an_end_gives_the_direction_and_the_length_also_in_a_saved_file() {
    let mut part = fixture();
    let body = json!({"origin": [1.0, 0.0, 0.0], "endPoint": [1.0, 3.0, 4.0]});
    let made = vector(&mut part, body).unwrap();
    assert_eq!(
        ends(&mut part, identity_in(&made)),
        [[1.0, 0.0, 0.0], [1.0, 3.0, 4.0]]
    );
    part.doc = PartCodec::load_opd(&PartCodec::save_opd(&part.doc).unwrap()).unwrap();
    let row = last(&mut part);
    assert_eq!(row["length"], json!(5.0), "{row}");
    assert_eq!(row["direction"], json!([0.0, 0.6, 0.8]));
    assert_eq!(row["kind"], json!(WORK_AXIS_LINE.0));
}

#[test]
fn a_length_follows_its_parameter_and_zero_is_an_error() {
    let mut part = fixture();
    part.doc.add_user_parameter("reach", "4 cm").unwrap();
    let body = json!({"direction": [2.0, 0.0, 0.0], "length": "reach / 2"});
    vector(&mut part, body).unwrap();
    assert_eq!(last(&mut part)["length"], json!(2.0));
    part.doc.set_parameter_expression("reach", "6 cm").unwrap();
    assert_eq!(last(&mut part)["length"], json!(3.0));
    part.doc.set_parameter_expression("reach", "0 cm").unwrap();
    let row = last(&mut part);
    assert_eq!(
        (&row["healthy"], &row["length"]),
        (&json!(false), &Value::Null)
    );
    assert!(
        row["reason"].as_str().unwrap().contains("more than zero"),
        "{row}"
    );
}

#[test]
fn a_wrong_end_is_refused_by_name() {
    let mut part = fixture();
    let end = [0.0, 0.0, 1.0];
    for (body, text) in [
        (json!({"endPoint": end, "length": "1 cm"}), "length"),
        (json!({"endPoint": end, "direction": end}), "direction"),
        (json!({"endPoint": [0.0, 0.0, 0.0]}), "length"),
        (json!({"length": "-1 cm"}), "more than zero"),
    ] {
        let refused = vector(&mut part, body).unwrap_err();
        assert!(refused.contains(text), "{refused}");
    }
    let other = json!({"kind": WORK_AXIS_TWO_POINTS.0, "refs": [], "length": "1 cm"});
    let refused = part.request(METHOD_WORK_AXES_CREATE, &other).unwrap_err();
    assert!(refused.contains("length"), "{refused}");
}

#[test]
fn the_panel_shows_the_length_and_an_edit_keeps_the_other_inputs() {
    let mut part = fixture();
    let values = [("length", typed("3 cm")), ("origin_x", typed("1 cm"))];
    let made = part.panel(PartFeatureKind::WorkAxisLine, &values);
    let id = identity_in(&made);
    let values = [("origin_y".to_owned(), typed("2 cm"))].into();
    PartFeatureSlice::edit_from_panel(&mut part.doc, &mut part.eval, FeatureId(id), &values)
        .unwrap();
    assert_eq!(ends(&mut part, id), [[1.0, 2.0, 0.0], [1.0, 2.0, 3.0]]);
    let longer = json!({"id": id, "scalars": [{"index": 3, "value": "7 cm"}]});
    part.request(METHOD_FEATURES_EDIT, &longer).unwrap();
    assert_eq!(last(&mut part)["length"], json!(7.0));
    let endless = [("length".to_owned(), typed("0 cm"))].into();
    PartFeatureSlice::edit_from_panel(&mut part.doc, &mut part.eval, FeatureId(id), &endless)
        .unwrap();
    assert_eq!(last(&mut part)["length"], Value::Null);
}

#[test]
fn an_axis_tells_its_sizes_in_the_order_of_the_api() {
    let axis = LocatedAxis {
        origin: [DatumLength::Constant(1.0); 3],
        direction: [0.0, 0.0, 1.0],
        length: Some(DatumLength::Constant(2.0)),
    };
    let sizes: Vec<_> = axis
        .sizes()
        .map(|(index, label, _)| (index, label))
        .collect();
    assert_eq!(sizes[3], (3, "Length"));
    assert_eq!(LocatedAxis::of(&axis.definition().unwrap()), Some(axis));
}
