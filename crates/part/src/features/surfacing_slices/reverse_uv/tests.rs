// SPDX-License-Identifier: GPL-2.0-only
//! Reverse Surface UV through its panel and its `features.add` arguments (#4405).
use crate::{
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, chosen, fixture, selected},
    },
    identity::ReferenceEnvelope,
    kernel::body_queries::{decode_hex_key, hex_key},
};
use serde_json::{Value, json};

const CHANGES: [&str; 3] = ["Reverse U", "Reverse V", "Swap UV"];

/// The part of each edge name that does not tell the feature, and the middle of the edge in um.
fn named_edges(part: &mut Fixture) -> Vec<(Vec<u8>, [i64; 3])> {
    let edges = part.edges().into_iter();
    let named = edges.map(|(key, at)| {
        let bytes = decode_hex_key(&key).unwrap();
        let name = ReferenceEnvelope::decode(&bytes).unwrap();
        (name.payload.to_vec(), at.map(|x| (x * 1e4).round() as i64))
    });
    named.collect()
}

fn area(part: &mut Fixture) -> f64 {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let bodies = evaluated.evaluation().ordered_bodies();
    let areas = bodies.flat_map(|body| {
        let faces = body.face_reference_keys(scope, guid).unwrap().into_iter();
        faces.map(|face| body.face_area_cm2(scope, guid, &hex_key(&face)).unwrap())
    });
    areas.sum()
}

/// A flat patch of 6 x 6 cm with a trim that keeps the part after x = 2 cm.
fn trimmed_part() -> (Fixture, String) {
    let mut part = fixture();
    part.add_surface(0.0, 0.0);
    let cut = json!({ "origin": [2.0, 0.0, 0.0], "normal": [1.0, 0.0, 0.0] });
    let made = part.add("trim", cut);
    let trimmed = format!("body:{}", made["id"]);
    (part, trimmed)
}

fn change(part: &mut Fixture, target: &str, operation: &str) -> Value {
    let values = [
        ("target", selected([target])),
        ("operation", chosen(operation)),
    ];
    let made = part.panel(Kind::ReverseSurfaceUv, &values);
    assert_eq!(part.shown("operation"), chosen(operation));
    made
}

#[test]
fn each_change_keeps_the_edges_their_names_and_the_area() {
    let mut full = fixture();
    let patch = full.add_surface(0.0, 0.0);
    for (first, target) in [(full, patch), trimmed_part()] {
        let mut source = first.clone_of();
        let (edges, expected) = (named_edges(&mut source), area(&mut source));
        for operation in CHANGES {
            let mut part = first.clone_of();
            change(&mut part, &target, operation);
            assert_eq!(named_edges(&mut part), edges, "{operation}");
            let area = area(&mut part);
            assert!((area - expected).abs() < 1e-9, "{operation}: {area} cm2"); // tol:display
        }
    }
}

#[test]
fn the_report_has_the_new_directions() {
    let mut part = fixture();
    let patch = part.add_surface(0.0, 0.0);
    // The curves of the source are along X, and that is its direction U.
    for (operation, u, v) in [
        ("Reverse U", [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ("Reverse V", [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
        ("Swap UV", [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
    ] {
        let mut part = part.clone_of();
        let made = change(&mut part, &patch, operation);
        let found = &made["outputs"]["surfaceReport"]["uvDirections"];
        for (key, expected) in [("u", u), ("v", v)] {
            let at: [f64; 3] = serde_json::from_value(found[key].clone()).unwrap();
            let gap = crate::vec3::dist(at, expected);
            assert!(gap < 1e-12, "{operation} {key}: {at:?}"); // tol:display
        }
        assert_eq!(part.body_count(), 1);
    }
}

#[test]
fn an_unknown_operation_and_no_surface_are_refused() {
    let mut part = fixture();
    let patch = part.add_surface(0.0, 0.0);
    let feature: u64 = patch.strip_prefix("body:").unwrap().parse().unwrap();
    let base = json!({ "target": { "featureId": feature }, "operation": "reverseU" });
    part.add("reverseSurfaceUv", base.clone());
    part.assert_refused("reverseSurfaceUv", &base, "operation", json!("turn"));
    part.assert_refused("reverseSurfaceUv", &base, "target", json!({}));
}
