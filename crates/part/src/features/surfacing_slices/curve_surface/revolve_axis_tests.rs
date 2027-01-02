// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    features::{
        PartFeatureKind as Kind,
        surfacing_slices::panel_parts::operation,
        test_args_fixture::{Fixture, ON, fixture, identity_in, selected, typed},
    },
    kernel::face_outline::free_edges,
};
use oblikovati_api::{
    types::WORK_AXIS_LINE,
    wire::{METHOD_FEATURES_DELETE, METHOD_FEATURES_EDIT, METHOD_WORK_AXES_CREATE},
};
use std::f64::consts::TAU;

const KIND: &str = "surfaceRevolve";

/// A line of 4 cm along X, 3 cm above the X axis, and a work axis along X at a height of 1 cm.
fn part_with_axis() -> (Fixture, Value, u64) {
    let mut part = fixture();
    let line = json!({ "shape": "line", "points": [[0, 0, 3], [4, 0, 3]] });
    let line = part.add("keypointCurve", line);
    let axis = json!({
        "kind": WORK_AXIS_LINE.0,
        "origin": [0.0, 0.0, 1.0],
        "direction": [1.0, 0.0, 0.0],
    });
    let axis = identity_in(&part.request(METHOD_WORK_AXES_CREATE, &axis).unwrap());
    (part, json!({ "featureId": line["id"] }), axis)
}

fn add_followed(part: &mut Fixture, profile: &Value, axis: u64) {
    let args = json!({ "profile": profile, "axisRef": format!("axis/{axis}") });
    part.add(KIND, args);
}

/// The area of all surfaces of the part as it is now.
fn area(part: &mut Fixture) -> f64 {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let place = (evaluated.scope(), evaluated.document_guid());
    let mut areas = Vec::new();
    for (_, body) in evaluated.evaluation().ordered_body_slots() {
        let faces = body.face_reference_keys(place.0, place.1).unwrap();
        let area = |key: &Vec<u8>| body.face_area(place.0, place.1, key).unwrap();
        areas.extend(faces.iter().map(area));
    }
    areas.into_iter().sum()
}

fn assert_area(part: &mut Fixture, expected: f64) {
    let area = area(part);
    assert!((area - expected).abs() < 1e-3, "{area} cm2, not {expected}");
}

#[test]
fn the_surface_follows_its_work_axis() {
    let (mut part, line, axis) = part_with_axis();
    add_followed(&mut part, &line, axis);
    assert_area(&mut part, TAU * 2.0 * 4.0);
    let height = json!({ "index": 2, "value": "20 mm" });
    let change = json!({ "id": axis, "scalars": [height] });
    part.request(METHOD_FEATURES_EDIT, &change).unwrap();
    assert_area(&mut part, TAU * 1.0 * 4.0);
}

#[test]
fn the_panel_selects_a_work_axis_and_shows_it_again() {
    let (mut part, _, axis) = part_with_axis();
    let axis = format!("axis/{axis}");
    let edges = part.edges();
    let edge = format!("edge:{}", edges[0].0);
    let values = [
        ("profile", selected([&edge])),
        ("axis", selected([&axis])),
        ("angle", typed("360 deg")),
        ("periodic", ON),
    ];
    part.panel(Kind::RevolvedSurface, &values);
    assert_eq!(part.shown("axis"), selected([&axis]));
    assert_eq!(part.shown("periodic"), ON);
    assert_area(&mut part, TAU * 2.0 * 4.0);
}

#[test]
fn an_axis_of_the_part_is_a_fixed_line() {
    let (mut part, line, _) = part_with_axis();
    let args = json!({ "profile": line, "axisRef": "origin/axis/x" });
    let made = part.add(KIND, args);
    let Some(SurfacingOperation::Revolve {
        axis_dir,
        axis_feature: None,
        ..
    }) = operation(part.last())
    else {
        panic!("expected a fixed line, got {:?}", operation(part.last()));
    };
    assert_eq!(*axis_dir, [1.0, 0.0, 0.0]);
    assert_eq!(part.shown("axis"), selected(["origin/axis/x"]));
    let change = json!({ "id": made["id"], "args": { "axisOrigin": [0.0, 0.0, 2.0] } });
    part.request(METHOD_FEATURES_EDIT, &change).unwrap();
    assert_area(&mut part, TAU * 1.0 * 4.0);
}

#[test]
fn a_work_axis_and_a_line_together_are_refused() {
    let (mut part, line, axis) = part_with_axis();
    let base = json!({ "profile": line, "axisRef": format!("axis/{axis}") });
    part.assert_refused(KIND, &base, "axisOrigin", json!([0.0, 0.0, 1.0]));
    part.assert_refused(KIND, &base, "axisDirection", json!([0.0, 0.0, 1.0]));
    part.assert_refused(KIND, &base, "axisRef", json!("axis/999"));
    part.assert_refused(KIND, &base, "axisRef", json!("not an axis"));
}

#[test]
fn an_axis_with_a_surface_cannot_be_deleted() {
    let (mut part, line, axis) = part_with_axis();
    add_followed(&mut part, &line, axis);
    let gone = part.request(METHOD_FEATURES_DELETE, &json!({ "id": axis }));
    assert!(gone.unwrap_err().contains("has readers"));
}

#[test]
fn a_periodic_surface_has_two_free_circles_and_survives_a_reopen() {
    let (mut part, line, axis) = part_with_axis();
    let args = json!({
        "profile": line,
        "axisRef": format!("axis/{axis}"),
        "degree": 5,
        "periodic": true,
    });
    part.add(KIND, args.clone());
    assert_area(&mut part, TAU * 2.0 * 4.0);
    part.assert_panel_shows_all_inputs();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let place = (evaluated.scope(), evaluated.document_guid());
    let bodies = evaluated.evaluation().ordered_body_slots();
    let body = bodies.last().unwrap().1;
    let shape = body.native_shape(place.0, place.1).unwrap();
    assert_eq!(free_edges(shape).unwrap().len(), 2);
    let half = json!({ "angle": "180 deg" });
    let change =
        json!({ "id": part.doc.features().features().last().unwrap().id().0, "args": half });
    let error = part.request(METHOD_FEATURES_EDIT, &change).unwrap_err();
    assert!(error.contains("periodic turn of 180"), "{error}");
}
