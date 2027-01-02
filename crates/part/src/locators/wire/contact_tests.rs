// SPDX-License-Identifier: GPL-2.0-only
use crate::{kernel::body_queries::hex_key, locators::tests::Model};
use oblikovati_api::wire::METHOD_ANALYSIS_CONTACT as CONTACT;
use serde_json::{Value, json};
use std::f64::consts::PI;

/// The results do not depend on the angle, and a small one needs much time.
fn request(targets: &Value) -> Value {
    json!({
        "targets": targets, "sphereRadius": "82.5 mm", "radius": "3.2 mm",
        "angleTolerance": "5 deg"
    })
}

fn cylinder() -> Model {
    let args = json!({
        "shape": "cylinder", "radius": "50 mm", "height": "40 mm", "capped": true
    });
    Model::with("surfacePrimitive", &args)
}

fn faces(model: &mut Model) -> Vec<String> {
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let body = evaluated.evaluation().ordered_bodies().next().unwrap();
    let keys = body.face_reference_keys(evaluated.scope(), evaluated.document_guid());
    keys.unwrap().iter().map(|key| hex_key(key)).collect()
}

fn number(found: &Value, field: &str) -> f64 {
    found[field].as_f64().unwrap()
}

fn total(found: &Value) -> f64 {
    let parts = ["compliantArea", "nonCompliantArea", "unreachableArea"];
    parts.iter().map(|part| number(found, part)).sum()
}

#[test]
fn the_areas_of_the_states_are_the_area_of_the_surfaces() {
    let mut model = cylinder();
    let key = model.body_key(0);
    let found = model
        .ask(CONTACT, &request(&json!([{"bodyKey": key}])))
        .unwrap();
    let area = 2.0 * PI * 5.0 * 4.0 + 2.0 * PI * 25.0;
    assert!((total(&found) / area - 1.0).abs() < 0.01, "{found}");
    assert!(
        number(&found, "nonCompliantArea") > 1.0,
        "a strip beside each sharp edge"
    );
    assert_eq!(found.get("worst"), None, "no place is hollow");
    assert_eq!(found.get("samples"), None);
}

/// The same surfaces give the same areas, as a body and as its faces.
#[test]
fn faces_of_one_body_have_their_sharp_edges() {
    let mut model = cylinder();
    let key = model.body_key(0);
    let full = model
        .ask(CONTACT, &request(&json!([{"bodyKey": key}])))
        .unwrap();
    let mut targets: Vec<Value> = faces(&mut model)
        .iter()
        .map(|face| json!({"referenceKey": face}))
        .collect();
    let single = model.ask(CONTACT, &request(&json!(targets))).unwrap();
    let gap = number(&full, "nonCompliantArea") - number(&single, "nonCompliantArea");
    assert!(gap.abs() < 1e-6, "{full} {single}");
    targets.push(json!({"bodyKey": key}));
    let double = model.ask(CONTACT, &request(&json!(targets))).unwrap();
    assert!((total(&double) - total(&full)).abs() < 1e-6);
}

#[test]
fn the_worst_place_is_the_bottom_of_the_hollow() {
    let radius = 20.0;
    let row = |y: f64| [[4.0, y, 0.0], [5.0, y, -1.0 / radius], [6.0, y, 0.0]];
    let args = json!({"uCurves": [row(0.0), row(5.0), row(10.0)]});
    let mut model = Model::with("networkSurface", &args);
    let feature = model.doc.features().features()[0].id().0;
    let mut asked = request(&json!([{"featureId": feature}]));
    asked["includeSamples"] = json!(true);
    let found = model.ask(CONTACT, &asked).unwrap();
    let worst = &found["worst"];
    assert!((number(worst, "radius") - radius).abs() < 0.2, "{worst}");
    assert!(
        (worst["at"][0].as_f64().unwrap() - 5.0).abs() < 0.2,
        "{worst}"
    );
    let samples = found["samples"].as_array().unwrap();
    assert!(samples.iter().any(|it| it["state"] == "compliant"));
}

#[test]
fn a_refusal_names_the_option_and_its_value() {
    let mut model = cylinder();
    let key = model.body_key(0);
    let face = faces(&mut model).remove(0);
    let cases = [
        (json!([]), "targets []"),
        (json!([{"sketchIndex": 2}]), "targets.sketchIndex 2"),
        (json!([{"entityId": 4}]), "targets.entityId 4"),
        (json!([{"featureId": 99}]), "targets.featureId 99"),
        (
            json!([{"featureId": 99, "bodyKey": key}]),
            "targets.featureId 99",
        ),
        (
            json!([{"referenceKey": "0a"}]),
            "targets.referenceKey \"0a\"",
        ),
        (
            json!([{"referenceKey": face, "bodyKey": "0b"}]),
            "targets.bodyKey \"0b\"",
        ),
    ];
    for (targets, text) in cases {
        let cause = model.ask(CONTACT, &request(&targets)).unwrap_err();
        assert!(cause.contains(text), "{targets}: {cause}");
    }
    let mut large = request(&json!([{"bodyKey": key}]));
    large["sphereRadius"] = json!("50 deg");
    let cause = model.ask(CONTACT, &large).unwrap_err();
    assert!(cause.contains("sphereRadius \"50 deg\""), "{cause}");
}
