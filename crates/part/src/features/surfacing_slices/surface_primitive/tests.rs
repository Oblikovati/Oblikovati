// SPDX-License-Identifier: GPL-2.0-only
//! The default sizes, the typed position, and the sphere types of Surface Primitive (#4405).
use crate::{
    feature::{
        non_parametric_base::BrepBodyModel, part::PartFeatureDefinition,
        surfacing_feature::SurfacingFeatureDefinition,
    },
    features::{
        PartFeatureKind as Kind, PartFeatureSlice, shown_fields,
        test_args_fixture::{Fixture, chosen, fixture, selected, typed},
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
    let PartFeatureDefinition::NonParametricBase(base) = part.last() else {
        let current = surface(part).with_current_sizes(part.doc.parameters());
        return current.operation().build_body_model().unwrap();
    };
    base.body_definition().clone()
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
        let mut args = json!({ "shape": shape, first: "4 mm", second: "1 mm", "history": true });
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

const ALWAYS: [&str; 4] = ["shape", "position", "typedPosition", "history"];

/// The panel shows only the inputs of the chosen shape, and a value in a field that it does not
/// show does not change the surface.
#[test]
fn each_shape_shows_only_its_own_fields() {
    let round = ["axis", "radius", "sweep", "height", "capped"].as_slice();
    let shapes: [(&str, &str, &[&str]); 7] = [
        ("Plane", "Surface", &["axis", "width", "depth"]),
        ("Cube", "Surface", &["width", "depth", "height"]),
        ("Cylinder", "Surface", round),
        ("Sphere", "Surface", &["sphereType", "radius", "sweep"]),
        ("Sphere", "Shell No-Pole", &["sphereType", "radius"]),
        ("Cone", "Surface", &[round, &["secondRadius"]].concat()),
        (
            "Torus",
            "Surface",
            &["axis", "majorRadius", "minorRadius", "sweep"],
        ),
    ];
    for (shape, sphere_type, expected) in shapes {
        let chosen = [
            ("shape", chosen(shape)),
            ("sphereType", chosen(sphere_type)),
        ];
        let hidden = hidden_fields(&chosen, expected);
        assert_no_effect(&chosen, &hidden);
    }
}

fn hidden_fields(chosen: &[(&'static str, PanelValue)], expected: &[&str]) -> Vec<&'static str> {
    let fields = super::panel::SECTIONS[0]
        .fields
        .iter()
        .map(|field| field.id());
    let values = chosen
        .iter()
        .map(|(id, value)| ((*id).to_owned(), value.clone()))
        .collect();
    let is_shown = |id: &&str| shown_fields::is_shown("Surface.Primitive", id, &values);
    let (shown, hidden): (Vec<_>, Vec<_>) = fields.partition(is_shown);
    let mut expected = [&ALWAYS, expected].concat();
    let mut found = shown;
    expected.sort_unstable();
    found.sort_unstable();
    assert_eq!(found, expected, "{chosen:?}");
    hidden
}

fn assert_no_effect(chosen: &[(&'static str, PanelValue)], hidden: &[&'static str]) {
    let other = |id: &&'static str| match *id {
        "axis" => ("axis", selected(["origin/axis/x"])),
        "capped" => ("capped", PanelValue::Toggle(true)),
        "sphereType" => ("sphereType", PanelValue::Choice("Shell No-Pole".into())),
        "sweep" => ("sweep", typed("90 deg")),
        size => (size, typed("7 mm")),
    };
    let changed = hidden
        .iter()
        .filter(|id| chosen.iter().all(|(key, _)| key != *id));
    let mut part = fixture();
    part.panel(Kind::SurfacePrimitive, chosen);
    let plain = nets(&body(&part));
    let all = [chosen.to_vec(), changed.map(other).collect()].concat();
    part.panel(Kind::SurfacePrimitive, &all);
    assert_eq!(nets(&body(&part)), plain, "{hidden:?}");
}

/// A primitive keeps no sizes, and its panel makes no parameters, unless the user asks for them.
#[test]
fn only_a_primitive_with_history_keeps_its_sizes() {
    for with_history in [false, true] {
        let mut part = fixture();
        let values = [
            ("shape", chosen("Cylinder")),
            ("history", PanelValue::Toggle(with_history)),
        ];
        part.panel(Kind::SurfacePrimitive, &values);
        let base = matches!(part.last(), PartFeatureDefinition::NonParametricBase(_));
        assert_eq!(base, !with_history);
        assert_eq!(part.doc.parameters().find("d0").is_some(), with_history);
    }
}

/// The kernel refused a thick tube only after OK, thus the panel permitted OK (#4405).
#[test]
fn a_tube_as_thick_as_its_ring_stops_ok() {
    let mut part = fixture();
    for (minor, is_refused) in [("0.5", true), ("0.4", true), ("0.3", false)] {
        let sizes = [
            ("majorRadius", "0.4 mm".to_owned()),
            ("minorRadius", format!("{minor} mm")),
        ];
        let sizes = sizes.map(|(id, size)| (id.to_owned(), PanelValue::Expression(size)));
        let mut values = std::collections::BTreeMap::from(sizes);
        values.insert("shape".to_owned(), chosen("Torus"));
        let slice = PartFeatureSlice::new(Kind::SurfacePrimitive);
        let refusal = slice.panel_refusal(&mut part.doc, &mut part.eval, &values);
        assert_eq!(refusal.is_some(), is_refused, "{minor} mm: {refusal:?}");
    }
}
