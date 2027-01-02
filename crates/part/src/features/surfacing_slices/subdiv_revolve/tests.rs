// SPDX-License-Identifier: GPL-2.0-only
//! Subdiv Revolve through its panel and the `freeform.getCage` method (#4405).
use super::KIND_SUBDIV_REVOLVE;
use crate::features::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, chosen, fixture, selected, typed},
};
use oblikovati_api::wire::{FreeformGetCageResult, METHOD_FREEFORM_GET_CAGE};
use oblikovati_command_core::PanelValue;
use serde_json::json;

fn last_id(part: &Fixture) -> u64 {
    part.doc.features().features().last().unwrap().id().0
}

/// A part with a line from `start` to `end`, and the selection of the line.
fn with_line(start: &str, end: &str) -> (Fixture, (&'static str, PanelValue)) {
    let mut part = fixture();
    part.panel(Kind::KeypointCurve, &[("points", selected([start, end]))]);
    let item = format!("feature:{}", last_id(&part));
    (part, ("curve", selected([&item])))
}

fn cage(part: &mut Fixture) -> (Vec<[f64; 3]>, usize) {
    let id = last_id(part);
    let reply = part.request(METHOD_FREEFORM_GET_CAGE, &json!({ "id": id }));
    let cage: FreeformGetCageResult = serde_json::from_value(reply.unwrap()).unwrap();
    (cage.vertices.unwrap(), cage.faces.unwrap().len())
}

#[test]
fn a_full_turn_has_no_seam() {
    let (mut part, profile) = with_line("4,0,0", "4,0,6");
    part.panel(Kind::SubdivRevolve, &[profile]);
    let (vertices, faces) = cage(&mut part);
    assert_eq!((vertices.len(), faces), (8 * 7, 8 * 6));
    let is_on_cylinder = |at: &[f64; 3]| (at[0].hypot(at[1]) - 4.0).abs() < 1e-9;
    assert!(vertices.iter().all(is_on_cylinder));
}

#[test]
fn a_part_of_a_turn_has_two_more_borders() {
    let (mut part, profile) = with_line("4,0,0", "4,0,6");
    let half = [
        profile,
        ("start", typed("90 deg")),
        ("end", typed("270 deg")),
        ("radial", typed("4")),
        ("profile", typed("2")),
    ];
    part.panel(Kind::SubdivRevolve, &half);
    let (vertices, faces) = cage(&mut part);
    assert_eq!((vertices.len(), faces), (5 * 3, 4 * 2));
    assert!(vertices.iter().all(|at| at[0] < 1e-9), "{vertices:?}");
    assert_eq!(part.shown("end"), PanelValue::Expression("270 deg".into()));
}

#[test]
fn a_profile_that_starts_on_the_axis_has_a_pole() {
    let (mut part, profile) = with_line("0,0,0", "0,4,3");
    part.panel(Kind::SubdivRevolve, &[profile, ("axis", chosen("Z"))]);
    assert_eq!(cage(&mut part).0.len(), 1 + 8 * 6);
}

#[test]
fn the_cage_follows_its_profile() {
    let (mut part, profile) = with_line("4,0,0", "4,0,6");
    let line = last_id(&part);
    part.panel(Kind::SubdivRevolve, &[profile]);
    let wider = json!({ "id": line, "args": { "points": [[5, 0, 0], [5, 0, 6]] } });
    part.request("features.edit", &wider).unwrap();
    let radius = |at: &[f64; 3]| (at[0].hypot(at[1]) - 5.0).abs() < 1e-9;
    assert!(cage(&mut part).0.iter().all(radius));
}

#[test]
fn a_profile_or_a_sweep_without_area_is_refused() {
    let (mut part, profile) = with_line("0,0,0", "0,0,6");
    let on_axis = [profile.clone()];
    part.assert_panel_refused(Kind::SubdivRevolve, &on_axis, "on the axis");
    let along_x = ("axis", chosen("X"));
    let no_turn = [profile, along_x, ("end", typed("0 deg"))];
    part.assert_panel_refused(Kind::SubdivRevolve, &no_turn, "sweep of 0 deg");
    let base = json!({ "curve": { "featureId": last_id(&part) }, "axis": "x" });
    part.assert_refused(KIND_SUBDIV_REVOLVE, &base, "radialSegments", json!(65));
    part.assert_refused(KIND_SUBDIV_REVOLVE, &base, "axis", json!("w"));
}
