// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Face and Convert to Freeform (#4395).
use super::PartFeatureKind as Kind;
use super::test_args_fixture::{Fixture, fixture, selected, typed};
use crate::feature::{
    part::PartFeatureDefinition as Definition,
    surfacing_feature::{CurveEditRecipe, SurfacingOperation},
};
use crate::features::spec::prelude::choice_value;
use serde_json::json;

fn cage(part: &Fixture) -> (Vec<[f64; 3]>, usize) {
    let Definition::Surfacing(made) = part.last() else {
        panic!("{:?}", part.last());
    };
    match made.operation() {
        SurfacingOperation::SubdSurface {
            vertices, faces, ..
        } => (vertices.clone(), faces.len()),
        other => panic!("{other:?}"),
    }
}

const CORNERS: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [4.0, 0.0, 0.0],
    [4.0, 3.0, 1.0],
    [0.0, 3.0, 0.0],
];

#[test]
fn a_freeform_face_has_the_four_corners() {
    let mut part = fixture();
    part.add("freeformFace", json!({ "corners": CORNERS }));
    assert_eq!(cage(&part), (CORNERS.to_vec(), 1));
    part.assert_panel_shows_all_inputs();
}

#[test]
fn a_freeform_face_refuses_corners_that_do_not_go_around() {
    let mut part = fixture();
    let base = json!({ "corners": CORNERS });
    let [a, b, c, d] = CORNERS;
    let inward = [1.0, 1.0, 0.0];
    for wrong in [
        json!([a, c, b, d]),
        json!([a, a, c, d]),
        json!([a, b, inward, d]),
        json!([a, b, c]),
    ] {
        part.assert_refused("freeformFace", &base, "corners", wrong);
    }
}

#[test]
fn a_converted_surface_keeps_its_shape_and_has_the_chosen_faces() {
    let mut part = fixture();
    let surface = part.add_surface(1.0, 2.0);
    let values = [
        ("surfaces", selected([&surface])),
        ("length_faces", typed("3")),
        ("width_faces", typed("5")),
    ];
    part.panel(Kind::FreeformConvert, &values);
    let (points, faces) = cage(&part);
    assert_eq!((points.len(), faces), (4 * 6, 3 * 5));
    assert!(points.iter().all(|point| (point[2] - 2.0).abs() < 1e-9));
    let size = |axis: usize| {
        let along = points.iter().map(|point| point[axis]);
        along.clone().fold(f64::MIN, f64::max) - along.fold(f64::MAX, f64::min)
    };
    assert!((size(0) - 6.0).abs() < 1e-9 && (size(1) - 6.0).abs() < 1e-9);
}

#[test]
fn convert_refuses_a_closed_surface_and_a_wrong_number_of_faces() {
    let mut part = fixture();
    part.add(
        "surfacePrimitive",
        json!({ "shape": "sphere", "radius": "2 cm" }),
    );
    let ball = part.doc.features().features().last().unwrap().id().0;
    let ball = format!("body:{ball}");
    let values = [("surfaces", selected([&ball]))];
    part.assert_panel_refused(Kind::FreeformConvert, &values, "four different corners");
    let flat = part.add_surface(1.0, 2.0);
    let values = [
        ("surfaces", selected([&flat])),
        ("length_faces", typed("65")),
    ];
    part.assert_panel_refused(Kind::FreeformConvert, &values, "1 to 64");
}

#[test]
fn a_direction_with_curvature_spacing_has_the_faces_that_its_deviation_needs() {
    let mut part = fixture();
    let surface = part.add_surface(1.0, 2.0);
    let values = [
        ("surfaces", selected([&surface])),
        ("length_spacing", choice_value("Curvature")),
        ("length_deviation", typed("1.000 mm")),
        ("width_faces", typed("5")),
    ];
    part.panel(Kind::FreeformConvert, &values);
    assert_eq!(cage(&part).1, 5, "a flat direction needs one face");
    part.assert_panel_shows_all_inputs();
}

#[test]
fn convert_refuses_a_wrong_deviation() {
    let mut part = fixture();
    let surface = part.add_surface(1.0, 2.0);
    let base = json!({ "surface": surface, "facesLength": 3 });
    part.assert_refused("freeformConvert", &base, "deviationLength", json!("1 mm"));
    part.assert_refused("freeformConvert", &base, "deviationWidth", json!("0 mm"));
}

/// A file from before the deviation has none, and a cage without one writes the same file.
#[test]
fn a_grid_without_a_deviation_has_the_form_of_an_old_file() {
    let old = json!({ "op": "freeformGrid", "params": { "faces": [3, 5] } });
    let read: CurveEditRecipe = serde_json::from_value(old.clone()).unwrap();
    assert_eq!(serde_json::to_value(&read).unwrap(), old);
}
