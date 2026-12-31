// SPDX-License-Identifier: GPL-2.0-only
//! Zero Transforms and the stored transforms of bodies (#4405).
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, fixture, selected},
    },
};
use oblikovati_api::wire::METHOD_FEATURES_SET_SUPPRESSED;
use oblikovati_storage::DocumentPackageCodec;
use serde_json::{Value, json};

const GET: &str = "objectTransforms.get";
const ZERO: &str = "zeroTransforms";

/// A box from (1, 0, 0) to (2, 1, 2) cm.
fn part_with_box() -> Fixture {
    let mut part = fixture();
    part.add_box();
    part
}

fn turn(axis: [f64; 3], degrees: f64) -> Value {
    let angle = format!("{degrees} deg");
    json!({ "type": "rotateAboutLine", "point": [0, 0, 0], "dir": axis, "angle": angle })
}

fn shift(x: f64) -> Value {
    json!({ "type": "freeDrag", "x": format!("{x} cm"), "y": "0 cm", "z": "0 cm" })
}

fn move_box(part: &mut Fixture, steps: &[Value]) -> u64 {
    let args = json!({ "bodyIndex": 0, "operations": steps });
    part.add("moveBody", args)["id"].as_u64().expect("an id")
}

fn transforms(part: &mut Fixture) -> Vec<Value> {
    let reply = part.request(GET, &json!({})).unwrap();
    reply["transforms"].as_array().expect("a list").clone()
}

fn assert_vector(found: &Value, expected: [f64; 3]) {
    let found: [f64; 3] = serde_json::from_value(found.clone()).unwrap();
    let is_same = |at: usize| (found[at] - expected[at]).abs() < 1.0e-6;
    assert!((0..3).all(is_same), "{found:?}, not {expected:?}");
}

fn assert_transform(part: &mut Fixture, translation: [f64; 3], rotation: [f64; 3]) {
    let all = transforms(part);
    assert_eq!(all.len(), 1, "{all:?}");
    assert_vector(&all[0]["translation"], translation);
    assert_vector(&all[0]["rotationDeg"], rotation);
    assert_vector(&all[0]["scale"], [1.0; 3]);
}

fn zero(part: &mut Fixture) -> Value {
    let key = transforms(part)[0]["bodyKey"].clone();
    part.add(ZERO, json!({ "targets": [{ "bodyKey": key }] }))
}

#[test]
fn the_motions_of_a_body_add_up_and_zero_forgets_them() {
    let mut part = part_with_box();
    assert_transform(&mut part, [0.0; 3], [0.0; 3]);
    move_box(&mut part, &[shift(3.0)]);
    move_box(&mut part, &[turn([0.0, 0.0, 1.0], 90.0)]);
    assert_transform(&mut part, [0.0, 3.0, 0.0], [0.0, 0.0, 90.0]);
    let before = part.edges();
    let made = zero(&mut part);
    assert_vector(
        &made["outputs"]["surfaceReport"]["objectTransforms"][0]["translation"],
        [0.0; 3],
    );
    assert_transform(&mut part, [0.0; 3], [0.0; 3]);
    assert_eq!(part.edges(), before, "the names and the geometry stay");
    move_box(&mut part, &[shift(1.0)]);
    assert_transform(&mut part, [1.0, 0.0, 0.0], [0.0; 3]);
}

/// A file from before this feature has only the inputs of its Move Bodies.
#[test]
fn an_old_file_tells_the_sum_of_its_motions() {
    let mut part = part_with_box();
    move_box(&mut part, &[shift(3.0)]);
    move_box(&mut part, &[turn([0.0, 0.0, 1.0], 90.0)]);
    let old = part.doc.features().part_recipe().unwrap();
    assert!(old.version < 102, "{}", old.version);
    let mut opened = reopened(&part);
    assert_transform(&mut opened, [0.0, 3.0, 0.0], [0.0, 0.0, 90.0]);
    zero(&mut opened);
    assert_eq!(opened.doc.features().part_recipe().unwrap().version, 102);
    assert_transform(&mut reopened(&opened), [0.0; 3], [0.0; 3]);
}

fn reopened(part: &Fixture) -> Fixture {
    let saved = part.doc.encode_package().unwrap();
    Fixture {
        doc: PartDocument::decode_package(&saved).unwrap(),
        eval: PartEvaluationService::new(),
    }
}

#[test]
fn a_right_angle_about_y_has_no_turn_about_z() {
    let mut part = part_with_box();
    move_box(
        &mut part,
        &[turn([1.0, 0.0, 0.0], 20.0), turn([0.0, 1.0, 0.0], 90.0)],
    );
    assert_transform(&mut part, [0.0; 3], [20.0, 90.0, 0.0]);
}

#[test]
fn a_suppressed_feature_gives_the_motion_back() {
    let mut part = part_with_box();
    let moved = move_box(&mut part, &[shift(3.0)]);
    let zeroed = zero(&mut part)["id"].as_u64().unwrap();
    move_box(&mut part, &[shift(1.0)]);
    let suppress = |part: &mut Fixture, id: u64, on: bool| {
        let args = json!({ "id": id, "suppressed": on });
        part.request(METHOD_FEATURES_SET_SUPPRESSED, &args).unwrap();
    };
    suppress(&mut part, zeroed, true);
    assert_transform(&mut part, [4.0, 0.0, 0.0], [0.0; 3]);
    suppress(&mut part, moved, true);
    assert_transform(&mut part, [1.0, 0.0, 0.0], [0.0; 3]);
    suppress(&mut part, moved, false);
    suppress(&mut part, zeroed, false);
    assert_transform(&mut part, [1.0, 0.0, 0.0], [0.0; 3]);
}

#[test]
fn the_panel_shows_the_bodies_again() {
    let mut part = part_with_box();
    let id = move_box(&mut part, &[shift(3.0)]);
    let body = format!("body:{id}");
    part.panel(Kind::ZeroTransforms, &[("targets", selected([&body]))]);
    assert_transform(&mut part, [0.0; 3], [0.0; 3]);
}

#[test]
fn only_the_named_bodies_answer() {
    let mut part = part_with_box();
    part.add_surface(0.0, 5.0);
    let all = transforms(&mut part);
    assert_eq!(all.len(), 2);
    let one = json!({ "bodyKeys": [all[1]["bodyKey"]] });
    let reply = part.request(GET, &one).unwrap();
    assert_eq!(reply["transforms"], json!([all[1]]));
    let error = part.request(GET, &json!({ "bodyKeys": ["00ff"] }));
    let error = error.unwrap_err();
    assert!(error.contains("bodyKeys[0]"), "{error}");
}

#[test]
fn a_curve_and_an_absent_body_are_refused() {
    let mut part = part_with_box();
    let points = json!([[0, 0, 0], [1, 1, 0], [2, 1, 0], [3, 0, 0]]);
    let curve = part.add("cvCurve", json!({ "points": points }));
    for (targets, cause) in [
        (json!([]), "0 bodies"),
        (json!([{ "sketchIndex": 0, "entityId": 5 }]), "a curve"),
        (json!([{ "featureId": curve["id"] }]), "a curve"),
        (json!([{ "featureId": 999 }]), "999"),
        (json!([{ "bodyKey": "00ff" }]), "targets[0]"),
    ] {
        let error = part.try_add(ZERO, json!({ "targets": targets }));
        let error = error.expect_err(cause);
        assert!(error.contains(cause), "{cause}: {error}");
    }
}
