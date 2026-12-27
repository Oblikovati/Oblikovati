// SPDX-License-Identifier: GPL-2.0-only
//! Fit Mesh Face finds the size of the surface under the facets of a mesh (#4395).
use super::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, chosen, fixture, selected, typed},
};
use crate::feature::FeatureEvaluationStatus;
use oblikovati_command_core::PanelValue;
use serde_json::json;
use std::f64::consts::PI;

/// A mesh of a surface shape, and the panel references of all its facets.
fn mesh_of(shape: &[(&str, PanelValue)]) -> (Fixture, Vec<String>) {
    let mut part = fixture();
    part.panel(Kind::SurfacePrimitive, shape);
    let source = part.doc.features().features().last().unwrap().id().0;
    let source = selected([&format!("feature:{source}")]);
    part.panel(Kind::EditMesh, &[("surfaces", source)]);
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let body = evaluated.evaluation().ordered_bodies().last().unwrap();
    let keys = body.face_reference_keys(evaluated.scope(), evaluated.document_guid());
    let name = |key: &Vec<u8>| format!("face:{}", crate::kernel::body_queries::hex_key(key));
    let facets = keys.unwrap().iter().map(name).collect();
    (part, facets)
}

fn fit(part: &mut Fixture, facets: &[String], face_type: &str) {
    let values = [
        ("facets", PanelValue::Selection(facets.to_vec())),
        ("face_type", chosen(face_type)),
        ("tolerance", typed("0.01 mm")),
    ];
    part.panel(Kind::FitMeshFace, &values);
}

/// The area of the newest body in cm^2.
fn area(part: &mut Fixture) -> f64 {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let failed = evaluated.health().iter();
    let failed: Vec<_> = failed
        .filter(|record| record.status != FeatureEvaluationStatus::Healthy)
        .collect();
    assert!(failed.is_empty(), "{failed:?}");
    let body = evaluated.evaluation().ordered_bodies().last().unwrap();
    let area = body.surface_area_mm2(evaluated.scope(), evaluated.document_guid());
    area.unwrap() / 100.0
}

fn assert_area(part: &mut Fixture, expected: f64) {
    let area = area(part);
    assert!(
        (area - expected).abs() < 1e-4 * expected,
        "{area} != {expected}"
    );
}

#[test]
fn all_facets_of_a_round_mesh_give_the_exact_full_surface() {
    let radius = ("radius", typed("2 cm"));
    let height = ("height", typed("3 cm"));
    let cylinder = [("shape", chosen("Cylinder")), radius.clone(), height];
    let sphere = [("shape", chosen("Sphere")), radius];
    let cases = [
        (&cylinder[..], "Cylinder", 2.0 * PI * 2.0 * 3.0),
        (&sphere[..], "Sphere", 4.0 * PI * 4.0),
    ];
    for (shape, face_type, expected) in cases {
        for selected_type in [face_type, "Automatic"] {
            let (mut part, facets) = mesh_of(shape);
            fit(&mut part, &facets, selected_type);
            assert_area(&mut part, expected);
        }
    }
}

#[test]
fn all_facets_of_a_cone_mesh_give_the_exact_cone() {
    let cone = [
        ("shape", chosen("Cone")),
        ("radius", typed("2 cm")),
        ("second_radius", typed("1 cm")),
        ("height", typed("3 cm")),
    ];
    let (mut part, facets) = mesh_of(&cone);
    fit(&mut part, &facets, "Cone");
    assert_area(&mut part, PI * (2.0 + 1.0) * 10_f64.sqrt());
}

#[test]
fn a_type_that_is_not_in_the_tolerance_is_a_failure_of_the_feature() {
    let sphere = [("shape", chosen("Sphere")), ("radius", typed("2 cm"))];
    let (mut part, facets) = mesh_of(&sphere);
    let values = [
        ("facets", PanelValue::Selection(facets)),
        ("face_type", chosen("Cylinder")),
    ];
    let reply = part.try_panel(Kind::FitMeshFace, &values);
    let text = format!("{reply:?}");
    assert!(text.contains("deviation"), "{text}");
}

#[test]
fn the_request_needs_facets_a_brush_and_a_type_with_a_solver() {
    let sphere = [("shape", chosen("Sphere")), ("radius", typed("2 cm"))];
    let (mut part, facets) = mesh_of(&sphere);
    let key = facets[0].trim_start_matches("face:");
    let base = json!({ "facetRefs": [key], "tolerance": "0.1 mm" });
    part.assert_refused("fitMeshFace", &base, "facetRefs", json!([]));
    part.assert_refused("fitMeshFace", &base, "brushSize", json!(0));
    part.assert_refused("fitMeshFace", &base, "faceType", json!("torus"));
    part.assert_refused("fitMeshFace", &base, "tolerance", json!("0 mm"));
}
