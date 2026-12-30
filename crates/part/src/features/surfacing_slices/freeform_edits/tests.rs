// SPDX-License-Identifier: GPL-2.0-only
//! The freeform tools that change a cage, through their panels and `freeform.getCage` (#4405).
use super::{divide_faces, insert_edge, make_uniform, weld_vertices};
use crate::features::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, chosen, fixture, selected, typed},
};
use oblikovati_api::wire::{FreeformGetCageResult, METHOD_FREEFORM_GET_CAGE};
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

/// The numbers of vertices and faces of the last form.
fn counts(part: &mut Fixture) -> [usize; 2] {
    let cage = cage(part);
    [cage.vertices.unwrap().len(), cage.faces.unwrap().len()]
}

fn cage(part: &mut Fixture) -> FreeformGetCageResult {
    let reply = part.request(METHOD_FREEFORM_GET_CAGE, &json!({ "id": last_id(part) }));
    serde_json::from_value(reply.unwrap()).unwrap()
}

fn body(id: u64) -> Value {
    json!({ "body": format!("#{id}") })
}

fn with(mut base: Value, more: Value) -> Value {
    base.as_object_mut()
        .unwrap()
        .extend(more.as_object().unwrap().clone());
    base
}

#[test]
fn an_inserted_edge_replaces_the_body_and_shows_its_values() {
    let (mut part, id) = with_box();
    let before = counts(&mut part);
    let edge = format!("freeform/{id}/edge/0");
    let values = [
        ("edges", selected([&edge])),
        ("location", typed("0.3")),
        ("side", chosen("Both")),
        ("mode", chosen("Exact")),
    ];
    part.panel(Kind::FreeformInsertEdge, &values);
    let after = counts(&mut part);
    assert!(
        after[0] > before[0] && after[1] > before[1],
        "{before:?} {after:?}"
    );
    for (field, value) in values {
        assert_eq!(part.shown(field), value);
    }
    let bodies = part.eval.evaluate(&mut part.doc).unwrap();
    assert_eq!(bodies.evaluation().ordered_bodies().count(), 1);
}

#[test]
fn a_subdivided_face_has_the_faces_that_the_panel_tells() {
    let (mut part, id) = with_box();
    let before = counts(&mut part);
    let values = [
        ("faces", selected([&format!("freeform/{id}/face/0")])),
        ("mode", chosen("Simple")),
        ("width", typed("3")),
        ("length", typed("2")),
    ];
    part.panel(Kind::FreeformSubdivide, &values);
    assert_eq!(counts(&mut part)[1], before[1] + 5);
    for (field, value) in values {
        assert_eq!(part.shown(field), value);
    }
}

#[test]
fn welded_vertices_become_one() {
    let (mut part, id) = with_box();
    let before = counts(&mut part);
    let [first, second] = [0, 1].map(|vertex| format!("freeform/{id}/vertex/{vertex}"));
    let values = [
        ("vertices", selected([&first, &second])),
        ("mode", chosen("Vertex to Midpoint")),
    ];
    part.panel(Kind::FreeformWeldVertices, &values);
    assert_eq!(counts(&mut part), [before[0] - 1, before[1]]);
    assert_eq!(part.shown("mode"), chosen("Vertex to Midpoint"));
}

#[test]
fn the_tolerance_of_a_weld_shows_again() {
    let (mut part, id) = with_box();
    let args = json!({ "vertices": [0, 1], "mode": "tolerance", "tolerance": "5 cm" });
    part.add(weld_vertices::KIND, with(body(id), args));
    assert_eq!(part.shown("tolerance"), typed("50 mm"));
}

#[test]
fn a_uniform_form_has_equal_intervals() {
    let (mut part, id) = with_box();
    let reason = part.try_add(make_uniform::KIND, body(id)).unwrap_err();
    assert!(reason.contains("all intervals are equal"), "{reason}");
    let args = json!({ "edges": [0], "location": 0.3 });
    part.add(insert_edge::KIND, with(body(id), args));
    let before = cage(&mut part);
    let made = last_id(&part);
    let values = [("surfaces", selected([&format!("feature:{made}")]))];
    part.panel(Kind::FreeformMakeUniform, &values);
    let after = cage(&mut part);
    assert_eq!(before.faces, after.faces);
    assert_ne!(before.vertices, after.vertices);
}

#[test]
fn wrong_arguments_are_refused() {
    let (mut part, id) = with_box();
    let insert = with(body(id), json!({ "edges": [0] }));
    part.assert_refused(insert_edge::KIND, &insert, "location", json!(1.0));
    part.assert_refused(insert_edge::KIND, &insert, "edges", json!("all"));
    let missing = with(body(id), json!({ "edges": [999] }));
    let reason = part.try_add(insert_edge::KIND, missing).unwrap_err();
    assert!(reason.contains("edge 999"), "{reason}");
    let weld = with(body(id), json!({ "vertices": [0, 1] }));
    part.assert_refused(weld_vertices::KIND, &weld, "tolerance", json!("1 mm"));
    part.assert_refused(weld_vertices::KIND, &weld, "mode", json!("near"));
    let mut divide = with(body(id), json!({ "faces": [0], "width": 1, "length": 1 }));
    let reason = part
        .try_add(divide_faces::KIND, divide.clone())
        .unwrap_err();
    assert!(reason.contains("1 x 1 faces"), "{reason}");
    divide["width"] = json!(2);
    part.add(divide_faces::KIND, divide);
}

#[test]
fn only_the_forms_in_the_part_are_shown() {
    let (mut part, id) = with_box();
    assert_eq!(part.doc.shown_forms(), [id]);
    part.add(insert_edge::KIND, with(body(id), json!({ "edges": [0] })));
    let made = last_id(&part);
    assert_eq!(part.doc.shown_forms(), [made]);
    part.add("freeformBox", json!({}));
    assert_eq!(part.doc.shown_forms(), [made, last_id(&part)]);
}
