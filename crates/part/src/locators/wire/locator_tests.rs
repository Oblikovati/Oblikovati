// SPDX-License-Identifier: GPL-2.0-only

use super::option_table::ROWS;
use crate::locators::tests::{Model, flat_surface, line};
use oblikovati_api::wire::{
    LocatorOptions, METHOD_LOCATORS_ADD as ADD, METHOD_LOCATORS_DELETE as DELETE,
    METHOD_LOCATORS_EDIT as EDIT, METHOD_LOCATORS_LIST as LIST,
};
use serde_json::{Value, json};
use std::collections::BTreeSet;

const CENTER: &str = "origin/point/center";

fn bow() -> Value {
    json!({ "shape": "arc", "points": [[5, 0, 0], [0, 5, 0], [-5, 0, 0]] })
}

fn edges(model: &mut Model, body: usize) -> Vec<String> {
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let solid = evaluated.evaluation().ordered_bodies().nth(body).unwrap();
    evaluated.edge_keys(solid).unwrap()
}

fn add(model: &mut Model, request: &Value) -> Value {
    model.ask(ADD, request).unwrap()["locator"].clone()
}

fn refusal(model: &mut Model, method: &str, request: &Value) -> String {
    model.ask(method, request).unwrap_err()
}

/// A line of 5 cm with a distance from its start to its middle.
fn measured_line() -> (Model, String, Value) {
    let mut model = Model::with("keypointCurve", &line([5.0, 0.0, 0.0]));
    let edge = edges(&mut model, 0).remove(0);
    let anchors = json!([CENTER, format!("edge:{edge}@0.5")]);
    let locator = add(&mut model, &json!({"kind": "distance", "anchors": anchors}));
    (model, edge, locator)
}

#[test]
fn a_new_distance_has_its_two_places() {
    let (mut model, _, locator) = measured_line();
    assert_eq!(locator["name"], "Distance1");
    assert_eq!(locator["healthy"], true);
    assert_eq!(locator["visible"], true);
    assert_eq!(locator["options"], json!({}));
    let value = &locator["reading"]["values"][0];
    assert_eq!(value["label"], "distance");
    assert_eq!(value["unit"], "cm");
    assert!((value["value"].as_f64().unwrap() - 2.5).abs() < 1e-9);
    assert_eq!(value["at"], json!([0.0, 0.0, 0.0]));
    assert_eq!(value["foot"], json!([2.5, 0.0, 0.0]));
    let all = model.ask(LIST, &json!({})).unwrap();
    assert_eq!(all, json!({ "locators": [locator] }));
}

#[test]
fn an_edit_keeps_what_it_does_not_name() {
    let (mut model, edge, _) = measured_line();
    let change = json!({
        "id": 1, "name": "reach", "visible": false,
        "options": {"showPrefix": true, "projectedAlong": [0, 2, 0]},
        "labelOffsets": {"distance": [0, 1, 0]},
    });
    let changed = model.ask(EDIT, &change).unwrap()["locator"].clone();
    assert_eq!(changed["name"], "reach");
    assert_eq!(changed["visible"], false);
    assert_eq!(
        changed["options"],
        json!({"showPrefix": true, "projectedAlong": [0.0, 1.0, 0.0]})
    );
    let anchors = json!([CENTER, format!("edge:{edge}@1")]);
    let moved = model.ask(EDIT, &json!({"id": 1, "anchors": anchors}));
    let moved = moved.unwrap()["locator"].clone();
    assert_eq!(moved["options"], changed["options"]);
    assert_eq!(moved["labelOffsets"], json!({"distance": [0.0, 1.0, 0.0]}));
    assert_eq!(moved["reading"]["values"][0]["value"], 5.0);
    model.reopen();
    let all = model.ask(LIST, &json!({})).unwrap();
    assert_eq!(all["locators"][0], moved);
}

#[test]
fn a_locator_without_a_value_is_listed_with_its_reason() {
    let (mut model, _, _) = measured_line();
    model.doc.extras.locators[0].anchors[1] = "edge:0a@0.5".parse().unwrap();
    let all = model.ask(LIST, &json!({})).unwrap();
    let lost = &all["locators"][0];
    assert_eq!(lost["healthy"], false);
    assert!(
        lost["reason"]
            .as_str()
            .unwrap()
            .contains("not in the model")
    );
    assert_eq!(lost.get("reading"), None);
    let renamed = model.ask(EDIT, &json!({"id": 1, "name": "lost"})).unwrap();
    assert_eq!(renamed["locator"]["name"], "lost");
}

#[test]
fn a_wrong_request_tells_what_is_wrong() {
    let (mut model, _, _) = measured_line();
    for (method, request, text) in [
        (ADD, json!({"kind": "size", "anchors": []}), "kind \"size\""),
        (
            ADD,
            json!({"kind": "distance", "anchors": [CENTER]}),
            "1 selected items",
        ),
        (
            ADD,
            json!({"kind": "distance", "anchors": [CENTER, "edge:0a@0.5"]}),
            "not in the model",
        ),
        (
            ADD,
            json!({"kind": "radius", "anchors": [CENTER]}),
            "a \"radius\" on",
        ),
        (EDIT, json!({"id": 9}), "locator 9"),
        (
            EDIT,
            json!({"id": 1, "options": {"combScale": 2.0}}),
            "options.combScale 2.0",
        ),
        (
            EDIT,
            json!({"id": 1, "options": {"projectedAlong": [0, 0, 0]}}),
            "a direction",
        ),
        (
            EDIT,
            json!({"id": 1, "options": {"projectedAlong": [0, 1]}}),
            "3 numbers",
        ),
        (
            EDIT,
            json!({"id": 1, "labelOffsets": {"angle": [0, 0, 1]}}),
            "labelOffsets \"angle\"",
        ),
        (DELETE, json!({}), "one or more ids"),
        (DELETE, json!({"ids": [1], "all": true}), "no ids with all"),
        (DELETE, json!({"ids": [1, 9]}), "locator 9"),
    ] {
        let cause = refusal(&mut model, method, &request);
        assert!(cause.contains(text), "{request}: {cause}");
    }
    let all = model.ask(LIST, &json!({})).unwrap();
    assert_eq!(all["locators"][0]["options"], json!({}));
}

#[test]
fn a_delete_tells_what_went() {
    let (mut model, _, _) = measured_line();
    add(
        &mut model,
        &json!({"kind": "annotation", "anchors": [CENTER], "options": {"text": "here"}}),
    );
    assert_eq!(
        model.ask(DELETE, &json!({"ids": [2, 2]})).unwrap(),
        json!({"deleted": [2]})
    );
    assert_eq!(
        model.ask(DELETE, &json!({"all": true})).unwrap(),
        json!({"deleted": [1]})
    );
    assert!(model.doc.extras.locators.is_empty());
}

/// The document keeps the marker as a part of the length, and a request names a part of the range.
#[test]
fn the_marker_of_an_arc_length_is_a_part_of_the_range() {
    let mut model = Model::with("keypointCurve", &bow());
    let edge = edges(&mut model, 0).remove(0);
    let anchor = format!("edge:{edge}@0.3");
    let found = add(
        &mut model,
        &json!({"kind": "arcLength", "anchors": [anchor]}),
    );
    let text = found["anchors"][0].as_str().unwrap();
    let part: f64 = text.rsplit('@').next().unwrap().parse().unwrap();
    assert!((part - 0.3).abs() < 1e-6, "{text}");
    let labels = found["reading"]["values"].as_array().unwrap();
    let labels: Vec<_> = labels
        .iter()
        .map(|it| it["label"].as_str().unwrap())
        .collect();
    assert_eq!(labels, ["partialLength", "length"]);
}

#[test]
fn a_comb_has_its_needles_and_keeps_its_options() {
    let mut model = Model::with("keypointCurve", &bow());
    let edge = edges(&mut model, 0).remove(0);
    let options = json!({
        "combSamples": 7, "autoScale": false, "combScale": 2.5, "invert": true,
        "combDisplay": "comb", "range": [0.5, 0.75], "enableCombCutoff": true,
        "combCutoff": "4 cm",
    });
    let request = json!({
        "kind": "curveCurvature", "anchors": [format!("edge:{edge}")], "options": options
    });
    let found = add(&mut model, &request);
    assert_eq!(found["options"], options);
    let needles = found["reading"]["stations"].as_array().unwrap();
    assert!(needles.len() >= 7, "{needles:?}");
    for needle in needles {
        assert!(
            (needle["value"].as_f64().unwrap() - 0.2).abs() < 1e-6,
            "{needle}"
        );
        let radius = |end: &str| {
            let at = |axis: usize| needle[end][axis].as_f64().unwrap();
            at(0).hypot(at(1))
        };
        assert!(
            (radius("at") - radius("end") - 0.5).abs() < 1e-6,
            "inside: {needle}"
        );
    }
    let back = json!({"id": 1, "options": {"invert": false}});
    let back = model.ask(EDIT, &back).unwrap();
    assert_eq!(back["locator"]["options"].get("invert"), None);
}

/// A scale that is automatic has no effect, thus it is refused with its name.
#[test]
fn an_option_that_waits_is_refused() {
    let mut model = Model::with("keypointCurve", &bow());
    let edge = edges(&mut model, 0).remove(0);
    let request = json!({
        "kind": "curveCurvature", "anchors": [format!("edge:{edge}")],
        "options": {"combScale": 2.5},
    });
    let cause = refusal(&mut model, ADD, &request);
    assert!(cause.contains("options.combScale 2.5"), "{cause}");
}

#[test]
fn a_curve_continuity_tells_the_level_that_it_has() {
    let mut model = Model::with("keypointCurve", &line([5.0, 0.0, 0.0]));
    let corner = json!({ "shape": "line", "points": [[5, 0, 0], [5, 5, 0]] });
    model.add("keypointCurve", &corner);
    let sides = [(0, 0.9), (1, 0.1)]
        .map(|(body, part)| format!("edge:{}@{part}", edges(&mut model, body).remove(0)));
    let request = json!({
        "kind": "curveContinuity", "anchors": sides, "options": {"gapTolerance": "0.02 mm"}
    });
    let found = add(&mut model, &request);
    assert_eq!(found["options"], json!({"gapTolerance": "0.002 cm"}));
    let check = &found["reading"]["checks"][0];
    assert_eq!(check["level"], "g0");
    assert_eq!(check["passes"], false);
    assert_eq!(check["miss"], "90.00 deg");
    assert_eq!(check["at"], json!([5.0, 0.0, 0.0]));
    assert_eq!(found["reading"]["stations"][0]["passes"], false);
}

#[test]
fn a_deviation_has_its_comb_between_the_thresholds() {
    let mut model = Model::with("keypointCurve", &line([5.0, 0.0, 0.0]));
    let other = json!({ "shape": "line", "points": [[0, 1, 0], [5, 2, 0]] });
    model.add("keypointCurve", &other);
    let sides = [0, 1].map(|body| format!("edge:{}", edges(&mut model, body).remove(0)));
    let request = json!({"kind": "curveDeviation", "anchors": sides});
    let full = add(&mut model, &request)["reading"].clone();
    assert_eq!(full["values"][0]["label"], "min");
    assert!(full["values"][0]["foot"].is_array());
    let options = json!({"minThreshold": "15 mm"});
    let less = model
        .ask(EDIT, &json!({"id": 1, "options": options}))
        .unwrap();
    let count = |reading: &Value| reading["stations"].as_array().unwrap().len();
    let less = &less["locator"]["reading"];
    assert!(0 < count(less) && count(less) < count(&full));
    let off = json!({"id": 1, "options": {"showComb": false}});
    let off = model.ask(EDIT, &off).unwrap();
    assert_eq!(off["locator"]["reading"].get("stations"), None);
    assert_eq!(off["locator"]["options"], json!({"showComb": false}));
}

fn sphere_face() -> (Model, String) {
    let args = json!({"shape": "sphere", "radius": "50 mm"});
    let mut model = Model::with("surfacePrimitive", &args);
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let body = evaluated.evaluation().ordered_bodies().next().unwrap();
    let keys = body.face_reference_keys(evaluated.scope(), evaluated.document_guid());
    let face = crate::kernel::body_queries::hex_key(&keys.unwrap()[0]);
    (model, format!("face:{face}"))
}

#[test]
fn the_curvature_value_is_in_1_per_cm_for_each_type() {
    let (mut model, face) = sphere_face();
    let request = json!({
        "kind": "curvatureCurves", "anchors": [face],
        "options": {"curvatureType": "mean", "curvatureValue": -0.2, "subdivisions": 2},
    });
    let found = add(&mut model, &request);
    assert_eq!(found["reading"]["notes"][0], "Face has constant curvature");
    assert_eq!(found["reading"]["values"][0]["unit"], "1/cm");
    let options = json!({"curvatureType": "gaussian"});
    let changed = model
        .ask(EDIT, &json!({"id": 1, "options": options}))
        .unwrap();
    let value = &changed["locator"]["reading"]["values"][0];
    assert_eq!(value["unit"], "1/cm2");
    assert!(
        (value["value"].as_f64().unwrap() + 0.2).abs() < 1e-12,
        "{value}"
    );
}

#[test]
fn a_horizon_has_its_view_point_or_its_direction() {
    let (mut model, face) = sphere_face();
    let request = json!({
        "kind": "horizon", "anchors": [face], "options": {"viewPoint": [0, 0, 30]}
    });
    let found = add(&mut model, &request);
    assert_eq!(found["options"], json!({"viewPoint": [0.0, 0.0, 30.0]}));
    let options = json!({"horizonType": "orthogonal", "viewPoint": [0, 0, 9]});
    let cause = refusal(&mut model, EDIT, &json!({"id": 1, "options": options}));
    assert!(cause.contains("options.viewPoint"), "{cause}");
}

#[test]
fn a_surface_has_one_set_of_curves() {
    let mut model = Model::with("networkSurface", &flat_surface());
    let body = format!("body:{}", model.body_key(0));
    let request = json!({
        "kind": "patchPrecision", "anchors": [body], "options": {"isoparmsU": 3}
    });
    assert_eq!(
        add(&mut model, &request)["options"],
        json!({"isoparmsU": 3})
    );
    let cause = refusal(&mut model, ADD, &request);
    assert!(cause.contains("a change of locator 1"), "{cause}");
}

#[test]
fn a_request_cannot_make_a_locator_that_goes_with_its_tool() {
    let mut model = Model::with("keypointCurve", &line([5.0, 0.0, 0.0]));
    let edge = edges(&mut model, 0).remove(0);
    let end = format!("edge:{edge}@1");
    let request = json!({
        "kind": "curveContinuity", "anchors": [end, end], "options": {"persistent": false}
    });
    let cause = refusal(&mut model, ADD, &request);
    assert!(cause.contains("options.persistent false"), "{cause}");
}

/// A new option of the contract must not be without an effect.
#[test]
fn the_table_has_each_option_of_the_contract() {
    let source = format!("{:?}", LocatorOptions::default());
    let fields = source.matches(": ").count();
    let names: BTreeSet<_> = ROWS.iter().map(|(name, _)| *name).collect();
    assert_eq!(names.len(), fields, "{source}");
}
