// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Mirror through its panel and the `freeform.getCage` method (#4405).
use super::{KIND_FREEFORM_MIRROR, TOLERANCE};
use crate::features::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, OFF, fixture, selected},
};
use oblikovati_api::wire::{
    FreeformGetCageResult, METHOD_FREEFORM_GET_CAGE, METHOD_FREEFORM_MOVE_VERTICES,
};
use oblikovati_command_core::PanelValue;
use serde_json::json;

fn last_id(part: &Fixture) -> u64 {
    part.doc.features().features().last().unwrap().id().0
}

/// A part with a sheet of 4 x 4 cm that is `x` cm from its first place, and its number.
fn with_sheet(x: f64) -> (Fixture, u64) {
    let mut part = fixture();
    let args = json!({ "sizeX": "4 cm", "sizeY": "4 cm" });
    part.add("freeformPlane", args);
    let id = last_id(&part);
    move_sheet(&mut part, id, x);
    (part, id)
}

fn move_sheet(part: &mut Fixture, id: u64, x: f64) {
    let all: Vec<usize> = (0..cage(part, id).vertices.unwrap().len()).collect();
    let shift = json!({ "id": id, "vertices": all, "translation": [x, 0, 0] });
    part.request(METHOD_FREEFORM_MOVE_VERTICES, &shift).unwrap();
}

fn cage(part: &mut Fixture, id: u64) -> FreeformGetCageResult {
    let reply = part.request(METHOD_FREEFORM_GET_CAGE, &json!({ "id": id }));
    serde_json::from_value(reply.unwrap()).unwrap()
}

/// Lowest and highest X in cm of the last feature.
fn width(part: &mut Fixture) -> [f64; 2] {
    let vertices = cage(part, last_id(part)).vertices.unwrap();
    let wider = |[low, high]: [f64; 2], at: &[f64; 3]| [low.min(at[0]), high.max(at[0])];
    vertices.iter().fold([f64::MAX, f64::MIN], wider)
}

fn bodies(part: &mut Fixture) -> usize {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    evaluated.evaluation().ordered_bodies().count()
}

#[test]
fn a_weld_at_the_plane_makes_one_body() {
    let (mut part, id) = with_sheet(2.0);
    let vertices = cage(&mut part, id).vertices.unwrap().len();
    let args = json!({ "body": format!("#{id}"), "plane": "origin/plane/yz" });
    part.add(KIND_FREEFORM_MIRROR, args);
    assert_eq!(bodies(&mut part), 1);
    assert_eq!(width(&mut part), [-4.0, 4.0]);
    let last = last_id(&part);
    assert!(cage(&mut part, last).vertices.unwrap().len() < 2 * vertices);
    let tolerance = part.shown(TOLERANCE);
    assert_eq!(tolerance, PanelValue::Expression("0.01 mm".into()));
}

#[test]
fn an_image_without_a_common_border_is_a_second_body() {
    for (x, weld) in [(2.0, false), (3.0, true)] {
        let (mut part, id) = with_sheet(x);
        let args = json!({ "body": format!("#{id}"), "plane": "origin/plane/yz", "weld": weld });
        part.add(KIND_FREEFORM_MIRROR, args);
        assert_eq!(bodies(&mut part), 2);
        assert_eq!(width(&mut part), [-x - 2.0, 2.0 - x]);
    }
}

#[test]
fn the_panel_makes_an_image_that_follows_its_body() {
    let (mut part, id) = with_sheet(3.0);
    let values = [
        ("surfaces", selected([&format!("feature:{id}")])),
        ("plane", selected(["origin/plane/yz"])),
        ("weld", OFF),
    ];
    part.panel(Kind::FreeformMirror, &values);
    assert_eq!(part.shown("weld"), OFF);
    assert_eq!(part.shown("plane"), selected(["origin/plane/yz"]));
    move_sheet(&mut part, id, 1.0);
    assert_eq!(width(&mut part), [-6.0, -2.0]);
}

#[test]
fn a_wrong_tolerance_and_plane_are_refused() {
    let (mut part, id) = with_sheet(2.0);
    let base = json!({ "body": format!("#{id}"), "plane": "origin/plane/yz" });
    part.assert_refused(KIND_FREEFORM_MIRROR, &base, TOLERANCE, json!("-1 mm"));
    part.assert_refused(KIND_FREEFORM_MIRROR, &base, "plane", json!("plane/999"));
    let open = json!({ "body": format!("#{id}"), "plane": "origin/plane/yz", "weld": false });
    part.assert_refused(KIND_FREEFORM_MIRROR, &open, TOLERANCE, json!("1 mm"));
}
