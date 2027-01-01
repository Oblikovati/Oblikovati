// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the report of a surface, a curve, and a mesh.
use crate::{
    kernel::body_queries::hex_key,
    locators::tests::{Model, flat_surface},
};
use serde_json::{Value, json};

/// The report of the first face or the first edge of the last body.
fn report(model: &mut Model, is_face: bool) -> Vec<(String, String)> {
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let body = evaluated.evaluation().ordered_bodies().last().unwrap();
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let item = match is_face {
        true => format!(
            "face:{}",
            hex_key(&body.face_reference_keys(scope, guid).unwrap()[0])
        ),
        false => format!(
            "edge:{}",
            hex_key(&body.edge_reference_keys(scope, guid).unwrap()[0])
        ),
    };
    evaluated.object_report(&item).unwrap()
}

fn value<'a>(rows: &'a [(String, String)], name: &str) -> &'a str {
    let found = rows.iter().find(|(row, _)| row == name);
    found.map_or_else(|| panic!("{name}: got {rows:?}"), |(_, value)| value)
}

fn primitive(args: &Value) -> Vec<(String, String)> {
    report(&mut Model::with("surfacePrimitive", args), true)
}

#[test]
fn a_flat_surface_has_its_degrees_its_spans_and_its_area() {
    let mut model = Model::with("networkSurface", &flat_surface());
    let rows = report(&mut model, true);
    for name in ["Spans U", "Spans V"] {
        assert_eq!(value(&rows, name), "1");
    }
    assert_eq!(value(&rows, "Form U"), "Open");
    assert_eq!(value(&rows, "Trimmed"), "No");
    assert_eq!(value(&rows, "Area"), "10000.0000 mm²", "100 mm by 100 mm");
}

#[test]
fn a_round_surface_is_closed_around_its_axis() {
    let rows = primitive(&json!({ "shape": "cylinder", "radius": "10 mm", "height": "20 mm" }));
    assert_eq!(
        (value(&rows, "Form U"), value(&rows, "Form V")),
        ("Closed", "Open")
    );
    assert_eq!(value(&rows, "Degree U"), "2");
    assert_eq!(value(&rows, "Area"), "1256.6371 mm²");
}

#[test]
fn a_side_of_a_surface_is_a_curve_with_its_length() {
    let mut model = Model::with("networkSurface", &flat_surface());
    let rows = report(&mut model, false);
    assert_eq!(value(&rows, "Object"), "Curve");
    assert_eq!(
        (value(&rows, "Form"), value(&rows, "Rational")),
        ("Open", "No")
    );
    assert!(value(&rows, "Length").ends_with(" mm"), "{rows:?}");
}
