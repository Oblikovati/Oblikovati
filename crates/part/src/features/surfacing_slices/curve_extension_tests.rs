// SPDX-License-Identifier: GPL-2.0-only
//! More points after the ends of drawn curves (#4405).
use crate::features::test_args_fixture::{Fixture, fixture};
use serde_json::{Value, json};

fn curve(part: &mut Fixture, kind: &str, args: Value) -> u64 {
    part.add(kind, args)["id"].as_u64().unwrap()
}

#[test]
fn a_cv_curve_gets_a_cv_with_weight_1_at_the_chosen_end() {
    let mut part = fixture();
    let cvs = json!([[0, 0, 0], [1, 1, 0], [2, 0, 0]]);
    let args = json!({ "degree": 2, "points": cvs, "weights": [1.0, 2.0, 1.0] });
    let id = curve(&mut part, "cvCurve", args);
    let args = part.doc.extended_curve(id, true, [-1.0, 0.0, 0.0]).unwrap();
    assert_eq!(args["points"][0], json!([-1.0, 0.0, 0.0]));
    assert_eq!(args["weights"], json!([1.0, 1.0, 2.0, 1.0]));
    assert_eq!(args["knots"], Value::Null);
}

#[test]
fn an_edit_point_curve_goes_through_the_new_point() {
    let mut part = fixture();
    let args = json!({ "degree": 3, "points": [[0, 0, 0], [6, 0, 0]] });
    let id = curve(&mut part, "editPointCurve", args);
    assert_eq!(part.doc.extendable_ends(id).unwrap()[1], [6.0, 0.0, 0.0]);
    let args = part
        .doc
        .extended_curve(id, false, [8.0, -1.0, 0.0])
        .unwrap();
    assert_eq!(args["points"][2], json!([8.0, -1.0, 0.0]));
}

#[test]
fn a_closed_curve_and_a_surface_are_refused() {
    let mut part = fixture();
    let circle = json!({ "shape": "circle", "points": [[0, 0, 0]], "radius": "2 cm" });
    let circle = curve(&mut part, "keypointCurve", circle);
    let refusal = part
        .doc
        .extended_curve(circle, false, [8.0; 3])
        .unwrap_err();
    assert!(refusal.contains("closed"), "{refusal}");
    let cube = json!({ "shape": "cube", "width": "1 cm", "depth": "1 cm", "height": "1 cm" });
    let cube = curve(&mut part, "surfacePrimitive", cube);
    let refusal = part.doc.extendable_ends(cube).unwrap_err();
    assert!(refusal.contains("Cannot add points"), "{refusal}");
}
