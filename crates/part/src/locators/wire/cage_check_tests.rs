// SPDX-License-Identifier: GPL-2.0-only
use crate::locators::tests::Model;
use oblikovati_api::wire::{METHOD_BODY_SET_VISIBLE, METHOD_FREEFORM_CHECK_CAGES as CHECK};
use serde_json::json;

fn two_boxes() -> Model {
    let mut model = Model::with("freeformBox", &json!({}));
    model.add("freeformBox", &json!({}));
    model
}

/// Each corner of a box has three edges.
#[test]
fn the_corners_of_each_visible_box_are_star_points() {
    let mut model = two_boxes();
    let stars = json!({"checkStarPoints": true});
    let found = model.ask(CHECK, &stars).unwrap();
    assert_eq!(found["cages"], 2);
    assert_eq!(
        found["counts"],
        json!([{"check": "starPoints", "count": 16}, {"check": "triangles", "count": 0}])
    );
    let (first, second) = (model.body_key(0), model.body_key(1));
    assert_eq!(found["faults"][0]["bodyKey"], json!(first));
    assert_eq!(found["faults"][15]["bodyKey"], json!(second));
    let hide = json!({"bodyIndex": 0, "visible": false});
    model.call(METHOD_BODY_SET_VISIBLE, &hide);
    assert_eq!(model.ask(CHECK, &stars).unwrap()["cages"], 1);
    let named = json!({"checkStarPoints": true, "bodyKeys": [first]});
    assert_eq!(
        model.ask(CHECK, &named).unwrap()["faults"][7]["bodyKey"],
        json!(first)
    );
}

#[test]
fn a_limit_moves_what_the_check_finds() {
    let mut model = Model::with("freeformBox", &json!({}));
    let mut count = |request| {
        let found = model.ask(CHECK, &request).unwrap();
        found["faults"].as_array().unwrap().len()
    };
    let valence = json!({"checkStarPoints": true, "leastValence": 4});
    assert_eq!(count(valence), 0, "no vertex has five edges");
    let sides = json!({"checkFaceSides": true, "leastSides": 4});
    assert!(count(sides) > 0);
    let edges = json!({"checkCageEdges": true, "cageEdgeTolerance": "900 mm"});
    assert!(count(edges) > 0);
    assert_eq!(
        count(json!({"checkCageEdges": true, "cageEdgeTolerance": "1 um"})),
        0
    );
}

#[test]
fn a_refusal_names_the_option_and_its_value() {
    let mut model = Model::with("freeformBox", &json!({}));
    let refused = |model: &mut Model, request| model.ask(CHECK, &request).unwrap_err();
    let off = refused(&mut model, json!({"leastSides": 7}));
    assert!(
        off.contains("leastSides \"7\"") && off.contains("checkFaceSides true"),
        "{off}"
    );
    let large = refused(
        &mut model,
        json!({"checkStarPoints": true, "leastValence": 21}),
    );
    assert!(
        large.contains("leastValence \"21\"") && large.contains("2 to 20"),
        "{large}"
    );
    model.add(
        "surfacePrimitive",
        &json!({"shape": "sphere", "radius": "5 mm"}),
    );
    let sphere = model.body_key(1);
    let without = refused(&mut model, json!({"bodyKeys": [sphere]}));
    assert!(
        without.contains(&sphere) && without.contains("control cage"),
        "{without}"
    );
}
