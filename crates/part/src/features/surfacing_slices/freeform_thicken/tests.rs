// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Thicken through its panel and the `freeform.getCage` method (#4405).
use super::KIND_FREEFORM_THICKEN;
use crate::features::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, ON, chosen, fixture, selected, typed},
};
use oblikovati_api::wire::{
    FreeformGetCageResult, METHOD_FREEFORM_CREASE_EDGES, METHOD_FREEFORM_GET_CAGE,
    METHOD_FREEFORM_MOVE_VERTICES,
};
use oblikovati_command_core::PanelValue;
use serde_json::json;

fn last_id(part: &Fixture) -> u64 {
    part.doc.features().features().last().unwrap().id().0
}

/// A part with a sheet of 4 x 4 cm, and the number of its feature.
fn with_sheet() -> (Fixture, u64) {
    let mut part = fixture();
    let args = json!({ "sizeX": "4 cm", "sizeY": "4 cm", "level": 2 });
    part.add("freeformPlane", args);
    let id = last_id(&part);
    (part, id)
}

fn cage(part: &mut Fixture) -> FreeformGetCageResult {
    let id = last_id(part);
    let reply = part.request(METHOD_FREEFORM_GET_CAGE, &json!({ "id": id }));
    serde_json::from_value(reply.unwrap()).unwrap()
}

/// Lowest and highest Z in cm.
fn heights(part: &mut Fixture) -> [f64; 2] {
    let vertices = cage(part).vertices.unwrap();
    let wider = |[low, high]: [f64; 2], at: &[f64; 3]| [low.min(at[2]), high.max(at[2])];
    vertices.iter().fold([f64::MAX, f64::MIN], wider)
}

#[test]
fn a_thick_sheet_replaces_its_sheet_and_shows_its_values() {
    let (mut part, sheet) = with_sheet();
    let body = format!("#{sheet}");
    part.add(
        KIND_FREEFORM_THICKEN,
        json!({ "body": body, "thickness": "3 mm" }),
    );
    let [low, high] = heights(&mut part);
    assert!(low.abs() < 1e-12 && (high - 0.3).abs() < 1e-12);
    assert_eq!(
        part.shown("thickness"),
        PanelValue::Expression("3 mm".into())
    );
    let bodies = part.eval.evaluate(&mut part.doc).unwrap();
    assert_eq!(bodies.evaluation().ordered_bodies().count(), 1);
}

#[test]
fn the_panel_gives_the_type_the_axis_and_the_side() {
    let (mut part, sheet) = with_sheet();
    let body = ("surfaces", selected([&format!("feature:{sheet}")]));
    let values = [
        body,
        ("type", chosen("Soft")),
        ("thickness", typed("5 mm")),
        ("direction", chosen("Axis")),
        ("axis", selected(["origin/axis/z"])),
        ("flip", ON),
    ];
    part.panel(Kind::FreeformThicken, &values);
    assert_eq!(heights(&mut part), [-0.5, 0.0]);
    assert!(cage(&mut part).creased_edges.is_none());
}

/// The sheet had its edits only in its own body, and the next feature started from the first cage.
#[test]
fn the_thick_sheet_follows_the_edits_of_its_sheet() {
    let (mut part, sheet) = with_sheet();
    let body = format!("#{sheet}");
    let shift = |z: f64| json!({ "id": sheet, "vertices": [4], "translation": [0, 0, z] });
    part.request(METHOD_FREEFORM_MOVE_VERTICES, &shift(1.0))
        .unwrap();
    let crease = json!({ "id": sheet, "edges": [[1, 4]], "sharpness": 0.5 });
    part.request(METHOD_FREEFORM_CREASE_EDGES, &crease).unwrap();
    let args = json!({ "body": body, "thickness": "3 mm", "type": "soft" });
    part.add(KIND_FREEFORM_THICKEN, args);
    assert_eq!(cage(&mut part).creased_edges.unwrap().len(), 2);
    assert!((heights(&mut part)[1] - 1.3).abs() < 1e-9);
    part.request(METHOD_FREEFORM_MOVE_VERTICES, &shift(1.0))
        .unwrap();
    assert!((heights(&mut part)[1] - 2.3).abs() < 1e-9);
}

#[test]
fn a_solid_and_a_zero_thickness_are_refused() {
    let (mut part, sheet) = with_sheet();
    let base = json!({ "body": format!("#{sheet}"), "thickness": "3 mm" });
    part.assert_refused(KIND_FREEFORM_THICKEN, &base, "thickness", json!("0 mm"));
    part.assert_refused(KIND_FREEFORM_THICKEN, &base, "type", json!("round"));
}
