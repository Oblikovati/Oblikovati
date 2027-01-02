// SPDX-License-Identifier: GPL-2.0-only
//! The search for the place of a key gives the same answer as the key lists of `body.list` (#4405).
use super::mesh_tools::tests::add_mesh;
use crate::{
    features::test_args_fixture::{Fixture, fixture},
    surfacing::mesh::test_sheets::sheet,
};
use oblikovati_api::wire::METHOD_BODY_LIST;
use oblikovati_command_core::GeometryKind;
use serde_json::{Value, json};

const KINDS: [(GeometryKind, &str); 2] = [
    (GeometryKind::Face, "faceKeys"),
    (GeometryKind::Edge, "edgeKeys"),
];

/// A mesh of equal triangles, a cylinder with a seam, a ball with edges without a length, and a
/// surface with one face.
fn part_with_many_keys() -> Fixture {
    let mut part = fixture();
    add_mesh(&mut part, &sheet(12, |_, _| 0.0));
    part.add_primitive(
        &json!({"kind": "cylinderCone", "bottom": [20, 0, 0], "top": [20, 0, 2],
            "bottomRadius": 1.0, "topRadius": 1.0}),
    );
    part.add_primitive(&json!({"kind": "sphere", "center": [30, 2, 3], "radius": 1.5}));
    part.add_surface(40.0, 0.0);
    part
}

fn texts<'a>(body: &'a Value, list: &str) -> Vec<&'a str> {
    let keys = body[list].as_array().into_iter().flatten();
    keys.map(|key| key.as_str().unwrap()).collect()
}

#[test]
fn each_key_has_the_place_that_the_body_list_gives() {
    let mut part = part_with_many_keys();
    let reply = part.request(METHOD_BODY_LIST, &json!({})).unwrap();
    let bodies = reply["bodies"].as_array().unwrap();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let place_of = evaluated.entity_places();
    let mut count = 0;
    for (index, body) in bodies.iter().enumerate() {
        for (kind, list) in KINDS {
            let keys = texts(body, list);
            for (at, key) in keys.iter().enumerate() {
                assert_eq!(place_of(kind, key), Some((index, at, keys.len())), "{key}");
                count += 1;
            }
        }
    }
    assert!(count > 288 + 432, "{count} keys");
}

#[test]
fn a_key_that_no_list_has_gives_no_place() {
    let mut part = part_with_many_keys();
    let reply = part.request(METHOD_BODY_LIST, &json!({})).unwrap();
    let face = texts(&reply["bodies"][0], "faceKeys")[0].to_owned();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let place_of = evaluated.entity_places();
    assert!(place_of(GeometryKind::Face, &face).is_some());
    // The kind is a part of the question, and the text of a key has one form.
    assert_eq!(place_of(GeometryKind::Edge, &face), None);
    assert_eq!(place_of(GeometryKind::Face, &format!(" {face}")), None);
    assert_eq!(place_of(GeometryKind::Face, &face.to_uppercase()), None);
    for unknown in ["", "0", "lost", "00ff"] {
        assert_eq!(place_of(GeometryKind::Face, unknown), None, "{unknown:?}");
    }
}
