// SPDX-License-Identifier: GPL-2.0-only
use crate::locators::tests::Model;
use oblikovati_api::wire::{ModelCheckArgs, ModelCheckResult};
use serde_json::{Value, json};

/// A flat surface with two short edges of 0.05 mm.
fn narrow() -> Model {
    let row = |y: f64| [[0.0, y, 0.0], [0.005, y, 0.0]];
    Model::with("networkSurface", &json!({"uCurves": [row(0.0), row(5.0)]}))
}

fn ask(model: &mut Model, request: &Value, picked: &[String]) -> Result<ModelCheckResult, String> {
    let args: ModelCheckArgs = serde_json::from_value(request.clone()).unwrap();
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let found = evaluated.answer_model_check(&model.doc, &args, picked);
    found.map_err(|cause| cause.to_string())
}

#[test]
fn a_short_edge_has_its_numbers_and_its_keys() {
    let mut model = narrow();
    let found = ask(&mut model, &json!({}), &[]).unwrap();
    assert_eq!((found.checked_count, found.passed), (1, None));
    let findings = found.findings.unwrap();
    let first = &findings[0];
    assert_eq!((findings.len(), first.check.as_str()), (2, "shortEdges"));
    assert_eq!(
        (first.severity.as_str(), first.unit.as_str()),
        ("error", "cm")
    );
    assert!((**first.value.as_ref().unwrap() - 0.005).abs() < 1e-9);
    assert_eq!(first.limit, Some(Box::new(0.01)));
    assert_eq!(first.body_key, model.body_key(0));
    assert!(!first.entity_key.is_empty());
}

#[test]
fn a_list_of_checks_switches_the_other_ones_off() {
    let mut model = narrow();
    let request = json!({"checks": [{"check": "degree", "limit": "1"}], "report": "all"});
    let found = ask(&mut model, &request, &[]).unwrap();
    assert!(found.findings.unwrap().is_empty());
    assert_eq!(found.passed.unwrap()[0].body_key, model.body_key(0));
    let request = json!({"checks": [{"check": "shortEdges", "limit": "0.01 mm"}]});
    let found = ask(&mut model, &request, &[]).unwrap();
    assert!(found.findings.unwrap().is_empty());
}

#[test]
fn active_examines_only_the_given_bodies() {
    let mut model = narrow();
    let active = json!({"objects": "active"});
    assert_eq!(ask(&mut model, &active, &[]).unwrap().checked_count, 0);
    let key = model.body_key(0);
    let picked = [format!("body:{key}")];
    assert_eq!(ask(&mut model, &active, &picked).unwrap().checked_count, 1);
    let named = json!({"objects": "active", "bodyKeys": [key]});
    assert_eq!(ask(&mut model, &named, &[]).unwrap().checked_count, 1);
}

#[test]
fn a_refusal_names_the_option_and_its_value() {
    let mut model = narrow();
    let cases = [
        (json!({"objects": "some"}), "objects \"some\""),
        (json!({"bodyKeys": ["0a"]}), "bodyKeys with objects"),
        (json!({"checks": [{"check": "color"}]}), "check \"color\""),
        (
            json!({"checks": [{"check": "boundary", "limit": "1 mm"}]}),
            "limit of \"boundary\" \"1 mm\"",
        ),
        (
            json!({"checks": [{"check": "spans"}, {"check": "spans"}]}),
            "check \"spans\" two times",
        ),
        (
            json!({"checks": [{"check": "visualNormals"}, {"check": "shortEdges"}]}),
            "check \"visualNormals\" with \"shortEdges\"",
        ),
        (
            json!({"treatReversedAsDuplicates": false}),
            "treatReversedAsDuplicates false",
        ),
        (
            json!({"tolerances": {"curvatureRateRel": 0.2}}),
            "tolerances.curvatureRateRel 0.2",
        ),
        (
            json!({"tolerances": {"tangentDeg": 900.0}}),
            "tolerances.tangentDeg 900",
        ),
    ];
    for (request, text) in cases {
        let cause = ask(&mut model, &request, &[]).unwrap_err();
        assert!(cause.contains(text), "{request}: {cause}");
    }
}

/// Two surfaces with one space between them: the tolerance decides if it is a gap.
#[test]
fn the_tolerance_of_the_position_changes_the_boundary_check() {
    let side = |x: f64| {
        let row = |y: f64| [[x, y, 0.0], [x + 5.0, y, 0.0]];
        json!({"uCurves": [row(0.0), row(5.0)]})
    };
    let mut model = Model::with("networkSurface", &side(0.0));
    model.add("networkSurface", &side(5.002));
    let mut gaps = |tolerance: f64| {
        let request = json!({
            "checks": [{"check": "boundary"}], "tolerances": {"position": tolerance}
        });
        let found = ask(&mut model, &request, &[]).unwrap();
        found.findings.unwrap().into_iter().next()
    };
    let gap = gaps(0.0005).expect("a gap of 0.02 mm");
    assert_eq!((gap.check.as_str(), gap.unit.as_str()), ("boundary", "cm"));
    assert!((*gap.value.unwrap() - 0.002).abs() < 1e-9);
    assert_eq!(gaps(0.01), None);
}
