// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Bridge through its panel and the `freeform.getCage` method (#4405).
use super::KIND_FREEFORM_BRIDGE;
use crate::features::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, fixture, selected, typed},
};
use oblikovati_api::wire::{
    FreeformGetCageResult, METHOD_FREEFORM_GET_CAGE, METHOD_FREEFORM_MOVE_VERTICES,
};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

fn last_id(part: &Fixture) -> u64 {
    part.doc.features().features().last().unwrap().id().0
}

/// A part with a box of 4 x 3 x 2 cm, and the number of its feature.
fn with_box() -> (Fixture, u64) {
    let mut part = fixture();
    let args = json!({ "sizeX": "4 cm", "sizeY": "3 cm", "sizeZ": "2 cm" });
    part.add("freeformBox", args);
    let id = last_id(&part);
    (part, id)
}

fn cage(part: &mut Fixture, id: u64) -> FreeformGetCageResult {
    let reply = part.request(METHOD_FREEFORM_GET_CAGE, &json!({ "id": id }));
    serde_json::from_value(reply.unwrap()).unwrap()
}

/// The arguments of a bridge between two top faces of the box that have a common edge.
fn hinge(id: u64) -> Value {
    json!({ "body": format!("#{id}"), "side1": [1], "side2": [3] })
}

#[test]
fn a_bridge_replaces_its_body_and_shows_its_values() {
    let (mut part, id) = with_box();
    let faces = cage(&mut part, id).faces.unwrap().len();
    let mut args = hinge(id);
    args["faces"] = json!(3);
    part.add(KIND_FREEFORM_BRIDGE, args);
    let made = last_id(&part);
    let count = cage(&mut part, made).faces.unwrap().len();
    // The common edge gives no faces, and the other three edges give three each.
    assert_eq!(count, faces - 2 + 3 * 3);
    assert_eq!(part.shown("faces"), PanelValue::Expression("3".into()));
    let bodies = part.eval.evaluate(&mut part.doc).unwrap();
    assert_eq!(bodies.evaluation().ordered_bodies().count(), 1);
}

#[test]
fn the_panel_takes_the_faces_of_both_sides() {
    let (mut part, id) = with_box();
    let named = |face: usize| format!("freeform/{id}/face/{face}");
    let values = [
        ("side1", selected([&named(1)])),
        ("side2", selected([&named(3)])),
        ("faces", typed("4")),
        ("twists", typed("0")),
    ];
    part.panel(Kind::FreeformBridge, &values);
    assert_eq!(part.shown("side2"), selected([&named(3)]));
}

#[test]
fn the_bridge_follows_the_vertices_of_its_body() {
    let (mut part, id) = with_box();
    let args = hinge(id);
    part.add(KIND_FREEFORM_BRIDGE, args);
    let made = last_id(&part);
    let highest = |part: &mut Fixture| {
        let vertices = cage(part, made).vertices.unwrap();
        vertices.iter().map(|at| at[2]).fold(f64::MIN, f64::max)
    };
    let before = highest(&mut part);
    let all: Vec<usize> = (0..cage(&mut part, id).vertices.unwrap().len()).collect();
    let shift = json!({ "id": id, "vertices": all, "translation": [0, 0, 1.5] });
    part.request(METHOD_FREEFORM_MOVE_VERTICES, &shift).unwrap();
    assert!((highest(&mut part) - before - 1.5).abs() < 1e-9);
}

#[test]
fn wrong_sides_and_counts_are_refused() {
    let (mut part, id) = with_box();
    let base = hinge(id);
    part.assert_refused(KIND_FREEFORM_BRIDGE, &base, "faces", json!(0));
    part.assert_refused(KIND_FREEFORM_BRIDGE, &base, "twists", json!(0.03));
    part.assert_refused(KIND_FREEFORM_BRIDGE, &base, "twists", json!("one"));
    let mut missing = base.clone();
    missing["side2"] = json!([999]);
    let reason = part.try_add(KIND_FREEFORM_BRIDGE, missing).unwrap_err();
    assert!(reason.contains("face 999"), "{reason}");
    part.assert_refused(KIND_FREEFORM_BRIDGE, &base, "side1", json!("top"));
}
