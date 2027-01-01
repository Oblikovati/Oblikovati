// SPDX-License-Identifier: GPL-2.0-only
//! The default sizes, the typed position, and the sphere types of Surface Primitive (#4405).
use crate::{
    feature::{
        non_parametric_base::BrepBodyModel, part::PartFeatureDefinition,
        surfacing_feature::SurfacingFeatureDefinition,
    },
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, chosen, fixture, selected},
    },
};
use oblikovati_command_core::PanelValue;
use serde_json::json;

const CLOSE_CM: f64 = 1e-9;

fn surface(part: &Fixture) -> &SurfacingFeatureDefinition {
    match part.doc.features().features().last().unwrap().definition() {
        PartFeatureDefinition::Surfacing(surface) => surface,
        other => panic!("expected a surface, got {other:?}"),
    }
}

fn body(part: &Fixture) -> BrepBodyModel {
    let parameters = part.doc.parameters();
    let current = surface(part).with_current_sizes(parameters);
    current.operation().build_body_model().unwrap()
}

/// The control points of each face.
fn nets(body: &BrepBodyModel) -> Vec<Vec<[f64; 3]>> {
    let splines = body.faces.iter().map(|face| face.surface.bspline.as_ref());
    let points = splines.map(|spline| {
        spline
            .unwrap()
            .poles
            .iter()
            .map(|pole| [pole.x, pole.y, pole.z])
            .collect()
    });
    points.collect()
}

fn assert_box(body: &BrepBodyModel, low: f64, high: f64) {
    for axis in 0..3 {
        let values = nets(body).concat().into_iter().map(|point| point[axis]);
        let range = values.fold([f64::MAX, f64::MIN], |[a, b], v| [a.min(v), b.max(v)]);
        let is_same = (range[0] - low).abs() < CLOSE_CM && (range[1] - high).abs() < CLOSE_CM;
        assert!(is_same, "axis {axis}: {range:?}");
    }
}

#[test]
fn a_cube_at_a_typed_position_has_six_bicubic_sides_of_one_millimeter() {
    let mut part = fixture();
    let typed_at = |text: &str| ("typedPosition", PanelValue::Text(text.into()));
    for (text, middle) in [("0 0 0", 0.0), ("1 cm, 10, 10 mm", 1.0)] {
        part.panel(
            Kind::SurfacePrimitive,
            &[("shape", chosen("Cube")), typed_at(text)],
        );
        let cube = body(&part);
        assert_eq!(cube.faces.len(), 6);
        assert!(nets(&cube).iter().all(|net| net.len() == 16));
        assert_box(&cube, middle - 0.05, middle + 0.05);
    }
    for wrong in ["0 0", "1,2,3,4", "here"] {
        let values = [typed_at(wrong)];
        part.assert_panel_refused(Kind::SurfacePrimitive, &values, "typedPosition");
    }
    let two = [typed_at("0 0 0"), ("position", selected(["1,1,1"]))];
    part.assert_panel_refused(Kind::SurfacePrimitive, &two, "not the two");
}

#[test]
fn a_sphere_without_poles_has_six_sides_and_shows_its_type() {
    let mut part = fixture();
    let sphere = [
        ("shape", chosen("Sphere")),
        ("sphereType", chosen("Shell No-Pole")),
    ];
    part.panel(Kind::SurfacePrimitive, &sphere);
    assert_eq!(body(&part).faces.len(), 6);
    let base = json!({ "shape": "sphere", "sphereType": "shellNoPole", "radius": "4 mm" });
    part.assert_refused("surfacePrimitive", &base, "sweep", json!("90 deg"));
    part.assert_refused("surfacePrimitive", &base, "sphereType", json!("egg"));
}

/// A parameter of a cone, a torus, or a plane had no effect on the surface.
#[test]
fn the_sizes_of_each_shape_follow_their_parameters() {
    let sizes = [
        ("plane", ["width", "depth"]),
        ("cone", ["radius", "secondRadius"]),
        ("torus", ["majorRadius", "minorRadius"]),
    ];
    for (shape, [first, second]) in sizes {
        let mut part = fixture();
        let mut args = json!({ "shape": shape, first: "4 mm", second: "1 mm" });
        if shape == "cone" {
            args["height"] = json!("5 mm");
        }
        part.add("surfacePrimitive", args);
        let links = surface(&part).parameter_links().clone();
        let before = nets(&body(&part));
        for (key, size) in [(first, "6 mm"), (second, "2 mm")] {
            let name = part.doc.parameters().get(links[key]).unwrap().name.clone();
            part.doc.set_parameter_expression(&name, size).unwrap();
            assert_ne!(nets(&body(&part)), before, "{shape} {key}");
        }
    }
}
