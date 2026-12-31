// SPDX-License-Identifier: GPL-2.0-only
//! Contour through its panel and its `features.add` arguments (#4405).
use super::{COMMAND, CONTOUR_SPEC, is_shown, refusal};
use crate::{
    feature::{part::PartFeatureDefinition, surfacing_feature::SurfacingFeatureRecipe},
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, chosen, fixture, selected, typed},
    },
};
use oblikovati_api::wire::featureargs::KIND_CONTOUR_SECTIONS as KIND;
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

fn sections(reply: &Value) -> Vec<(f64, usize)> {
    let sections = reply["outputs"]["surfaceReport"]["sections"].as_array();
    let read = |section: &Value| {
        let keys = section["curveKeys"].as_array().map_or(0, Vec::len);
        (section["offset"].as_f64().unwrap(), keys)
    };
    sections.unwrap().iter().map(read).collect()
}

/// The middle X of each section curve, in rising order.
fn places(part: &mut Fixture, axis: usize) -> Vec<f64> {
    let on_top = part.edges().into_iter().map(|(_, middle)| middle[axis]);
    let mut places: Vec<f64> = on_top.collect();
    places.sort_by(f64::total_cmp);
    places
}

fn flat_source(part: &mut Fixture) -> Value {
    let body = part.add_surface(0.0, 0.0);
    json!({ "featureId": body.trim_start_matches("body:").parse::<u64>().unwrap() })
}

#[test]
fn a_range_gives_one_curve_for_each_plane_that_cuts() {
    let mut part = fixture();
    let surface = flat_source(&mut part);
    let edges = part.edges().len();
    let args = json!({ "surfaces": [surface], "normal": [1, 0, 0], "stepSize": "1 cm",
        "rangeStart": "-15 mm", "rangeEnd": "85 mm" });
    let reply = part.add(KIND, args);
    let found = sections(&reply);
    assert_eq!(found.len(), 11, "{found:?}");
    let cut: Vec<f64> = found
        .iter()
        .filter(|(_, keys)| *keys == 1)
        .map(|it| it.0)
        .collect();
    assert_eq!(cut, [0.5, 1.5, 2.5, 3.5, 4.5, 5.5]);
    assert_eq!(part.edges().len(), edges + 6);
    assert_eq!(part.body_count(), 2);
}

#[test]
fn the_panel_gives_the_values_back() {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 0.0);
    let values = [
        ("surfaces", selected([&surface])),
        ("direction", chosen("Vector")),
        ("normalX", typed("0")),
        ("normalY", typed("3")),
        ("originY", typed("5 mm")),
        ("normalZ", typed("0")),
        ("planeCount", typed("4")),
    ];
    let reply = part.panel(Kind::ContourSections, &values);
    assert_eq!(sections(&reply).iter().filter(|it| it.1 == 1).count(), 4);
    assert_eq!(part.shown("direction"), chosen("Vector"));
    assert_eq!(part.shown("extent"), chosen("Number of Planes"));
    part.assert_panel_shows_all_inputs();
}

#[test]
fn the_sections_follow_their_surface_and_their_step() {
    let mut part = fixture();
    let surface = flat_source(&mut part);
    let args = json!({ "surfaces": [surface], "origin": [1, 0, 0], "normal": [1, 0, 0],
        "planeCount": 2, "stepSize": "2 cm" });
    part.add(KIND, args);
    let PartFeatureDefinition::Surfacing(made) = part.last() else {
        panic!("expected a surfacing feature");
    };
    assert_eq!(made.parameter_links().len(), 1);
    let saved = serde_json::to_string(&made.recipe()).unwrap();
    let read: SurfacingFeatureRecipe = serde_json::from_str(&saved).unwrap();
    assert_eq!(read, made.recipe());
    assert!(
        places(&mut part, 0)
            .iter()
            .any(|x| (x - 3.0).abs() < 1e-6 && *x > 0.0)
    );
}

#[test]
fn a_flat_face_gives_the_plane() {
    let mut part = fixture();
    let surface = flat_source(&mut part);
    let wall = part.add_wall();
    let key = part.face([0.0, 3.0, 3.0], [1.0, 0.0, 0.0]);
    let args = json!({ "surfaces": [surface], "planeCount": 7,
        "planeRef": key.trim_start_matches("face:") });
    let found = sections(&part.add(KIND, args));
    assert!(
        found.iter().filter(|it| it.1 > 0).count() >= 1,
        "{wall} {found:?}"
    );
}

#[test]
fn wrong_arguments_are_refused_with_their_name() {
    let mut part = fixture();
    let base = json!({ "surfaces": [flat_source(&mut part)], "normal": [1, 0, 0] });
    for (key, value) in [
        ("surfaces", json!([])),
        ("normal", json!([0, 0, 0])),
        ("stepSize", json!("-1 mm")),
        ("planeCount", json!(0)),
        ("rangeStart", json!("1 mm")),
        ("planeRef", json!("origin/plane/xy")),
    ] {
        part.assert_refused(KIND, &base, key, value);
    }
    let above = json!({ "surfaces": base["surfaces"], "origin": [0, 0, 9] });
    let error = part.try_add(KIND, above).unwrap_err();
    assert!(error.contains("no plane cuts"), "{error}");
}

#[test]
fn the_panel_shows_the_fields_of_the_choice() {
    let values = [
        ("direction".to_owned(), chosen("Plane")),
        ("extent".to_owned(), chosen("Range")),
    ]
    .into();
    for (field, shown) in [
        ("plane", true),
        ("originX", false),
        ("normalX", false),
        ("rangeStart", true),
        ("planeCount", false),
    ] {
        assert_eq!(is_shown(field, &values), shown, "{field}");
    }
    assert!(refusal("plane", &values).is_some());
    assert!(refusal("plane", &[("direction".to_owned(), chosen("X"))].into()).is_none());
    assert!(matches!(chosen("X"), PanelValue::Choice(_)));
    assert_eq!(COMMAND, CONTOUR_SPEC.meta.command_id);
}
