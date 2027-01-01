// SPDX-License-Identifier: GPL-2.0-only
//! The first material of a part is a new solid, and a panel does not ask for a join (#4405).
use crate::{
    eval::EvaluatedPart,
    features::{
        PartFeatureKind, PartFeatureSlice,
        test_args_fixture::{Fixture, chosen, fixture, selected, typed},
    },
};
use serde_json::json;

fn evaluated(part: &mut Fixture) -> EvaluatedPart {
    part.eval.evaluate(&mut part.doc).unwrap()
}

/// Only a surface is in the part; gives the selection of its face.
fn flat_face(part: &mut Fixture) -> String {
    part.add_surface(0.0, 0.0);
    part.face([3.0, 3.0, 0.0], [0.0, 0.0, 1.0])
}

#[test]
fn the_first_solid_changes_the_first_operation() {
    let mut part = fixture();
    flat_face(&mut part);
    let before = evaluated(&mut part);
    let extrude = super::super::extrude::COMMAND;
    let first = PartFeatureSlice::first_operation(extrude, &before);
    assert_eq!(first, Some("New Solid"), "a surface is not a solid");
    assert_eq!(PartFeatureSlice::next_operation(extrude, &before), None);
    part.add("extrude", json!({ "sketchIndex": 0, "distance": "10 mm" }));
    let one = evaluated(&mut part);
    assert_eq!(
        PartFeatureSlice::first_operation(extrude, &one),
        Some("Join")
    );
    assert_eq!(
        PartFeatureSlice::next_operation(extrude, &one),
        Some("Join")
    );
    assert_eq!(
        PartFeatureSlice::first_operation("Modify.Shell", &one),
        None
    );
}

#[test]
fn a_thickened_surface_is_a_solid_in_a_part_without_one() {
    let mut part = fixture();
    let face = flat_face(&mut part);
    let values = [
        ("faces", selected([face.as_str()])),
        ("distance", typed("2 mm")),
        ("boolean", chosen("Join")),
    ];
    let reply = part.panel(PartFeatureKind::ThickenOffset, &values);
    assert_eq!(reply["healthy"], true, "{reply}");
    assert_eq!(part.shown("boolean"), chosen("New Solid"));
    part.assert_volume(7.2);
}

#[test]
fn a_thicken_request_without_an_operation_makes_the_first_solid() {
    let mut part = fixture();
    let face = flat_face(&mut part);
    let key = face.trim_start_matches("face:");
    part.add("thicken", json!({ "faceRefs": [key], "thickness": "2 mm" }));
    assert_eq!(part.shown("boolean"), chosen("New Solid"));
}
