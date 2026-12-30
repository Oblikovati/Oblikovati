// SPDX-License-Identifier: GPL-2.0-only
//! The panel of a plane tells its direction (#4432).
use super::{show, store, without_sign};
use crate::features::{
    PartFeatureKind as Kind, PartFeatureSlice,
    spec::panel_map,
    test_args_fixture::{Fixture, chosen, fixture, selected, typed},
};
use oblikovati_api::wire::{METHOD_FEATURES_EDIT, METHOD_WORK_PLANES_LIST};
use oblikovati_command_core::PanelValue;
use serde_json::json;

#[test]
fn only_a_sign_around_the_complete_size_is_a_direction() {
    assert_eq!(without_sign("-(10 mm)"), Some("10 mm"));
    assert_eq!(without_sign("-((a + b) * 2)"), Some("(a + b) * 2"));
    for size in ["10 mm", "-10 mm", "-(a) + (b)"] {
        assert_eq!(without_sign(size), None, "{size}");
    }
}

#[test]
fn the_stored_values_come_back_after_the_panel_shows_them() {
    let kind = Kind::WorkPlaneOffset;
    let stored = panel_map([
        ("distance", typed("-(10 mm)")),
        ("direction", chosen("Positive")),
    ]);
    let mut values = stored.clone();
    show(kind, &mut values);
    assert_eq!(values["distance"], typed("10 mm"));
    assert_eq!(values["direction"], chosen("Flip"));
    store(kind, &mut values);
    assert_eq!(values, stored);
}

fn normal_and_origin(part: &mut Fixture) -> [[f64; 3]; 2] {
    let list = part.request(METHOD_WORK_PLANES_LIST, &json!({})).unwrap();
    let plane = list["planes"].as_array().unwrap().last().unwrap().clone();
    ["normal", "origin"].map(|key| serde_json::from_value(plane[key].clone()).unwrap())
}

fn change(part: &mut Fixture, values: [(&str, PanelValue); 1]) {
    let id = part.doc.features().features().last().unwrap().id();
    let values = panel_map(values);
    PartFeatureSlice::edit_from_panel(&mut part.doc, &mut part.eval, id, &values).unwrap();
}

#[test]
fn the_panel_of_a_flipped_offset_shows_flip_and_can_turn_it_back() {
    let mut part = fixture();
    let values = [
        ("base_plane", selected(["origin/plane/xy"])),
        ("distance", typed("10 mm")),
        ("direction", chosen("Flip")),
    ];
    part.panel(Kind::WorkPlaneOffset, &values);
    assert_eq!(part.shown("direction"), chosen("Flip"));
    assert_eq!(part.shown("distance"), typed("10 mm"));
    part.assert_panel_shows_all_inputs();
    change(&mut part, [("distance", typed("5 mm"))]);
    assert_eq!(normal_and_origin(&mut part)[1], [0.0, 0.0, -0.5]);
    change(&mut part, [("direction", chosen("Positive"))]);
    assert_eq!(normal_and_origin(&mut part)[1], [0.0, 0.0, 0.5]);
    assert_eq!(part.shown("direction"), chosen("Positive"));
}

/// Before, the edit of the direction asked for new references.
#[test]
fn a_plane_around_a_body_edge_can_turn_to_the_other_side() {
    let mut part = fixture();
    part.add_box();
    let edge = part.edge([1.5, 0.0, 0.0]);
    let values = [
        ("edge", selected([&edge])),
        ("base_plane", selected(["origin/plane/xy"])),
        ("angle", typed("30 deg")),
    ];
    part.panel(Kind::WorkPlaneAtAngleAboutAxis, &values);
    let [before, _] = normal_and_origin(&mut part);
    change(&mut part, [("direction", chosen("Clockwise"))]);
    let [turned, _] = normal_and_origin(&mut part);
    let is_mirrored = (before[1] + turned[1]).abs() < 1.0e-9; // tol:unit_normal
    assert!(
        is_mirrored && before[1].abs() > 0.4,
        "{before:?} {turned:?}"
    );
    assert_eq!(part.shown("direction"), chosen("Clockwise"));
    let id = part.doc.features().features().last().unwrap().id().0;
    let request = json!({ "id": id, "args": { "direction": "Clockwise" } });
    part.request(METHOD_FEATURES_EDIT, &request).unwrap();
    let [again, _] = normal_and_origin(&mut part);
    assert!((again[1] - before[1]).abs() < 1.0e-9, "{again:?}"); // tol:unit_normal
}
