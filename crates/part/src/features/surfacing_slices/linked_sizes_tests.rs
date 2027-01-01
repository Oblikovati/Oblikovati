// SPDX-License-Identifier: GPL-2.0-only
//! A surface tool follows the parameter in its expression, also after an edit (#4405).
use crate::surfacing::primary_surfaces::SkinCrownMode;
use crate::{
    feature::{part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, fixture, selected, typed},
    },
};
use oblikovati_api::wire::METHOD_FEATURES_EDIT;
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

/// An offset of `distance` in a part with the parameter `gap` of 2 mm.
fn offset_by(distance: &str) -> Fixture {
    let mut part = fixture();
    part.doc.add_user_parameter("gap", "2 mm").unwrap();
    let surface = part.add_surface(0.0, 0.0);
    let values = [
        ("surfaces", selected([&surface])),
        ("distance", typed(distance)),
    ];
    part.panel(Kind::SurfaceOffset, &values);
    part
}

fn distance_cm(part: &Fixture) -> f64 {
    let PartFeatureDefinition::Surfacing(surface) = part.last() else {
        panic!("expected a surface, got {:?}", part.last());
    };
    let snapshot = part.doc.to_eval_snapshot();
    match surface.resolve_with_snapshot(&snapshot, None).unwrap() {
        SurfacingOperation::SurfaceOffset { distance, .. } => distance,
        other => panic!("expected an offset, got {other:?}"),
    }
}

fn assert_distance(part: &Fixture, expected: f64) {
    let distance = distance_cm(part);
    assert!((distance - expected).abs() < 1e-9, "{distance} cm");
}

fn edit_distance(part: &mut Fixture, value: &str) -> Value {
    let id = part.doc.features().features().last().unwrap().id().0;
    let request = json!({ "id": id, "scalars": [{ "index": 0, "value": value }] });
    part.request(METHOD_FEATURES_EDIT, &request).unwrap()
}

#[test]
fn an_offset_follows_the_parameter_in_its_expression() {
    for (distance, factor) in [("gap * 2", 2.0), ("gap", 1.0)] {
        let mut part = offset_by(distance);
        assert_distance(&part, 0.2 * factor);
        assert_eq!(
            part.shown("distance"),
            PanelValue::Expression(distance.into())
        );
        part.doc.set_parameter_expression("gap", "5 mm").unwrap();
        assert_distance(&part, 0.5 * factor);
    }
}

#[test]
fn an_offset_follows_a_parameter_with_a_new_name() {
    let mut part = offset_by("gap");
    let mut parameters = part.doc.parameters().clone();
    let gap = parameters.find("gap").unwrap();
    parameters.rename(gap, "space").unwrap();
    part.doc.replace_parameters(parameters).unwrap();
    part.doc.set_parameter_expression("space", "5 mm").unwrap();
    assert_distance(&part, 0.5);
    assert_eq!(
        part.shown("distance"),
        PanelValue::Expression("space".into())
    );
}

#[test]
fn a_number_replaces_the_parameter_of_the_user() {
    let mut part = offset_by("gap");
    edit_distance(&mut part, "0.7");
    part.doc.set_parameter_expression("gap", "5 mm").unwrap();
    assert_distance(&part, 0.7);
}

#[test]
fn the_details_give_the_expression_of_the_size() {
    let mut part = offset_by("gap * 2");
    let details = edit_distance(&mut part, "gap * 3");
    let size = &details["feature"]["scalars"][0];
    assert_eq!(size["expression"], "gap * 3");
    assert!(
        (size["value"].as_f64().unwrap() - 0.6).abs() < 1e-9,
        "{size}"
    );
}

fn skin_crown(part: &Fixture) -> SkinCrownMode {
    let PartFeatureDefinition::Surfacing(surface) = part.last() else {
        panic!("expected a surface, got {:?}", part.last());
    };
    let snapshot = part.doc.to_eval_snapshot();
    match surface.resolve_with_snapshot(&snapshot, None).unwrap() {
        SurfacingOperation::Skin { options, .. } => options.expect("options").crown,
        other => panic!("expected a skin, got {other:?}"),
    }
}

/// Before the correction the height of the crown stayed at the value of the first evaluation.
#[test]
fn the_crown_of_a_skin_follows_the_parameter_in_its_expression() {
    let mut part = fixture();
    part.doc.add_user_parameter("width", "400 mm").unwrap();
    let line = |y: f64| json!([[0.0, y, 0.0], [5.0, y, 0.0], [10.0, y, 0.0]]);
    let args = json!({
        "uCurves": [line(0.0), line(10.0)], "crownMode": "absolute", "crownValue": "0.05 * width"
    });
    part.add("networkSurface", args);
    assert_eq!(skin_crown(&part), SkinCrownMode::Absolute(2.0));
    let text = PanelValue::Expression("0.05 * width".into());
    assert_eq!(part.shown("crownHeight"), text);
    part.doc
        .set_parameter_expression("width", "500 mm")
        .unwrap();
    assert_eq!(skin_crown(&part), SkinCrownMode::Absolute(2.5));
}
