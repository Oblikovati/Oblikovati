// SPDX-License-Identifier: GPL-2.0-only
//! The sizes, the stations, and the curvature sides of a surface fillet (#4405).
use super::COMMAND;
use crate::{
    feature::{part::PartFeatureDefinition as Definition, surfacing_feature::SurfacingOperation},
    features::{
        PartFeatureKind as Kind,
        shown_fields::is_shown,
        spec::InitialPanelValues,
        test_args_fixture::{Fixture, ON, chosen, fixture, selected, typed},
    },
    surfacing::fillets_blends::{FilletCurvatureSide, FilletSize, SurfaceFilletSpec},
};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

/// A part with a fillet between a floor and a wall, which has these panel values too.
fn fillet(values: &[(&str, PanelValue)]) -> (Fixture, Value) {
    let mut part = fixture();
    let floor = part.add_surface(0.0, 0.0);
    let wall = part.add_wall();
    let mut all = vec![("surfaces", selected([&floor, &wall])), ("flipNormalB", ON)];
    all.extend(values.iter().cloned());
    let reply = part.panel(Kind::SurfaceFillet, &all);
    (part, reply)
}

fn spec(part: &Fixture) -> &SurfaceFilletSpec {
    match part.last() {
        Definition::Surfacing(surface) => match surface.operation() {
            SurfacingOperation::SurfaceFillet { spec } => spec,
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

fn rows(cells: &[[&str; 2]]) -> PanelValue {
    PanelValue::Text(json!(cells).to_string())
}

fn assert_radii(reply: &Value, expected: &[[f64; 2]]) {
    let report = &reply["outputs"]["surfaceReport"]["radiusStations"];
    let found = report.as_array().unwrap_or_else(|| panic!("{reply}"));
    assert_eq!(found.len(), expected.len(), "{report}");
    for (station, [position, radius]) in found.iter().zip(expected) {
        assert_eq!(station["position"].as_f64(), Some(*position));
        let measured = station["radius"].as_f64().unwrap();
        assert!((measured - radius).abs() < 1e-5, "{report}");
    }
}

#[test]
fn a_variable_fillet_has_the_radius_of_each_station() {
    let radii = rows(&[["0", "8 mm"], ["1", "8 mm"], ["0.4", "3 mm"]]);
    let (_, reply) = fillet(&[("variableFillets", ON), ("radiusStations", radii)]);
    assert_radii(&reply, &[[0.0, 0.8], [0.4, 0.3], [1.0, 0.8]]);
}

#[test]
fn the_radius_of_a_station_follows_its_parameter() {
    let radii = rows(&[["0", "8 mm"], ["1", "5 mm"]]);
    let (mut part, _) = fillet(&[("variableFillets", ON), ("radiusStations", radii)]);
    let id = part.doc.features().features().last().unwrap().id().0;
    let get = |part: &mut Fixture| part.request("features.get", &json!({ "id": id })).unwrap();
    let scalars = get(&mut part)["feature"]["scalars"].clone();
    let parameter = scalars[1]["parameterId"].as_u64().expect("a parameter");
    let name = part.doc.parameters().get(parameter).unwrap().name.clone();
    part.doc.set_parameter_expression(&name, "4 mm").unwrap();
    let read = get(&mut part);
    assert_radii(&read["feature"], &[[0.0, 0.8], [1.0, 0.4]]);
}

#[test]
fn each_construction_keeps_its_own_size() {
    let chord = ("constructionType", chosen("Arc (Chord)"));
    let theoretical = ("constructionType", chosen("Existing Theoretical"));
    let width = || ("chordalWidth", typed("8 mm"));
    let root = 0.8 / std::f64::consts::SQRT_2;
    let tangent = ("chordMode", chosen("Tangent Length"));
    let contact = ("contactWidth", typed("5 mm"));
    // At a right angle, the tangent length and the contact width are equal to the radius.
    let cases = [
        (
            vec![chord.clone(), width()],
            FilletSize::ChordalDistance,
            root,
        ),
        (
            vec![chord, width(), tangent],
            FilletSize::TangentLength,
            0.8,
        ),
        (vec![theoretical, contact], FilletSize::ContactWidth, 0.5),
    ];
    for (values, size, radius) in cases {
        let (part, reply) = fillet(&values);
        assert_eq!(spec(&part).size, size);
        assert_radii(&reply, &[[0.0, radius], [1.0, radius]]);
    }
}

#[test]
fn the_curvature_can_be_on_one_side() {
    let cases = [
        ("Both Sides", FilletCurvatureSide::Both),
        ("Side 1 Only", FilletCurvatureSide::First),
        ("Side 2 Only", FilletCurvatureSide::Second),
    ];
    for (side, expected) in cases {
        let values = [
            ("sectionMode", chosen("G2Curvature")),
            ("curvatureSide", chosen(side)),
        ];
        let (part, _) = fillet(&values);
        assert_eq!(spec(&part).curvature_side, expected);
    }
}

#[test]
fn a_size_that_has_no_effect_is_refused() {
    let base = |key: &str, value: Value| {
        let mut args = json!({ "radius": "8 mm", "sectionMode": "circular" });
        args[key] = value;
        args
    };
    let stations = json!([{ "position": 0.0, "radius": "8 mm" }]);
    let cases = [
        ("contactWidth", json!("5 mm"), "theoretical"),
        ("chordalWidth", json!("5 mm"), "chord"),
        ("chordMode", json!("tangentLength"), "chord"),
        (
            "constructionType",
            json!("width"),
            "radius|chord|theoretical",
        ),
        ("curvatureSide", json!("side1"), "g2Curvature"),
        ("radiusStations", stations, "at least 2"),
    ];
    let mut part = fixture();
    let ids = [(0.0, 0.0), (0.0, 2.0)].map(|(x, z)| part.add_surface(x, z));
    let set = |body: &str| json!([{ "featureId": body[5..].parse::<u64>().unwrap() }]);
    for (key, value, expected) in cases {
        let mut args = base(key, value);
        (args["setA"], args["setB"]) = (set(&ids[0]), set(&ids[1]));
        let error = part.try_add("surfaceFillet", args).unwrap_err();
        assert!(
            error.contains(key) && error.contains(expected),
            "{key}: {error}"
        );
    }
}

#[test]
fn the_panel_shows_only_the_size_of_the_construction() {
    let shown = |values: &[(&str, PanelValue)]| {
        let values: InitialPanelValues = values
            .iter()
            .map(|(id, value)| ((*id).to_owned(), value.clone()))
            .collect();
        ["radius", "chordalWidth", "contactWidth", "radiusStations"]
            .map(|field| is_shown(COMMAND, field, &values))
    };
    assert_eq!(shown(&[]), [true, false, false, false]);
    assert_eq!(
        shown(&[("variableFillets", ON)]),
        [false, false, false, true]
    );
    let chord = ("constructionType", chosen("Arc (Chord)"));
    assert_eq!(
        shown(std::slice::from_ref(&chord)),
        [false, true, false, false]
    );
    assert_eq!(
        shown(&[chord, ("sectionMode", chosen("Chordal"))]),
        [true, false, false, false]
    );
}
