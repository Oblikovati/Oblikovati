// SPDX-License-Identifier: GPL-2.0-only
//! The sizes of a feature are model parameters, and an edit changes them (#4432).
use super::super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    test_args_fixture::{Fixture, chosen, fixture, typed},
};
use crate::feature::FeatureId;
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

fn newest(part: &Fixture) -> FeatureId {
    part.doc.features().features().last().unwrap().id()
}

fn source(part: &Fixture, name: &str) -> Option<String> {
    let id = part.doc.parameters().find(name)?;
    Some(part.doc.parameters().get(id)?.source.clone())
}

/// The names `d0`, `d1`, ... that the part has.
fn names(part: &Fixture) -> Vec<String> {
    let names = (0..20).map(|number| format!("d{number}"));
    names.filter(|name| source(part, name).is_some()).collect()
}

fn extruded(distance: &str) -> (Fixture, String, String) {
    let mut part = fixture();
    let before = names(&part);
    part.panel(Kind::Extrude, &[("distance", typed(distance))]);
    let made: Vec<_> = names(&part);
    let mut made = made.into_iter().filter(|name| !before.contains(name));
    let (depth, taper) = (made.next().unwrap(), made.next().unwrap());
    assert_eq!(made.next(), None);
    (part, depth, taper)
}

fn edit(part: &mut Fixture, values: &[(&str, PanelValue)]) -> Result<bool, String> {
    let values = values.iter().map(|(id, v)| ((*id).to_owned(), v.clone()));
    let (id, values) = (newest(part), values.collect());
    let edited = PartFeatureSlice::edit_from_panel(&mut part.doc, &mut part.eval, id, &values);
    edited.map_err(|cause| cause.to_string())
}

fn edit_wire(part: &mut Fixture, change: &Value) -> Result<Value, String> {
    let mut request = json!({ "id": newest(part).0 });
    let fields = change.as_object().unwrap().clone();
    request.as_object_mut().unwrap().extend(fields);
    part.request("features.edit", &request)
}

#[test]
fn a_new_extrusion_makes_a_parameter_for_its_distance_and_its_taper() {
    let (mut part, depth, taper) = extruded("1 cm");
    assert_eq!(source(&part, &depth).unwrap(), "1 cm");
    assert_eq!(source(&part, &taper).unwrap(), "0 deg");
    part.assert_volume(1.0);
    part.doc.set_parameter_expression(&depth, "3 cm").unwrap();
    part.assert_volume(3.0);
    part.doc.set_parameter_expression(&taper, "5 deg").unwrap();
    assert!(part.volume() < 2.99 || part.volume() > 3.01);
}

#[test]
fn the_api_makes_the_same_parameters_as_the_panel() {
    let mut part = fixture();
    let before = names(&part).len();
    part.add("extrude", json!({ "sketchIndex": 0, "distance": "1 cm" }));
    assert_eq!(names(&part).len(), before + 2);
    part.assert_volume(1.0);
}

/// A plain number of the API is not an expression.
#[test]
fn a_plain_number_makes_no_parameter() {
    let mut part = fixture();
    let before = names(&part);
    part.add("extrude", json!({ "sketchIndex": 0, "distance": 1.0 }));
    assert_eq!(names(&part), before);
}

#[test]
fn a_number_in_a_panel_gets_the_unit_of_the_document() {
    let (mut part, depth, _) = extruded("10");
    assert_eq!(source(&part, &depth).unwrap(), "10 mm");
    part.assert_volume(1.0);
}

#[test]
fn each_side_of_a_new_extrusion_has_its_own_taper_parameter() {
    let mut part = fixture();
    let before = names(&part).len();
    let sides = [
        ("direction", chosen("Asymmetric")),
        ("distance", typed("1 cm")),
        ("distance2", typed("2 cm")),
    ];
    part.panel(Kind::Extrude, &sides);
    part.assert_volume(3.0);
    assert_eq!(names(&part).len(), before + 4);
}

#[test]
fn an_edit_of_a_size_changes_its_parameter() {
    let (mut part, depth, taper) = extruded("1 cm");
    let before = names(&part);
    assert_eq!(part.shown("distance"), typed("1 cm"));
    assert_eq!(
        edit(&mut part, &[("distance", typed("1 cm + 5 mm"))]),
        Ok(true)
    );
    assert_eq!(source(&part, &depth).unwrap(), "1 cm + 5 mm");
    assert_eq!(source(&part, &taper).unwrap(), "0 deg");
    assert_eq!(part.shown("distance"), typed("1 cm + 5 mm"));
    assert_eq!(names(&part), before);
    part.assert_volume(1.5);
}

#[test]
fn an_edit_keeps_the_name_that_the_user_gave() {
    let (mut part, depth, _) = extruded("1 cm");
    let mut sheet = part.doc.parameters().clone();
    sheet.rename(sheet.find(&depth).unwrap(), "Height").unwrap();
    part.doc.replace_parameters(sheet).unwrap();
    assert_eq!(edit(&mut part, &[("distance", typed("2 cm"))]), Ok(true));
    assert_eq!(source(&part, "Height").unwrap(), "2 cm");
    assert_eq!(source(&part, &depth), None);
    part.assert_volume(2.0);
}

#[test]
fn an_edit_that_fails_restores_the_size() {
    let (mut part, depth, _) = extruded("1 cm");
    let before = names(&part);
    edit(&mut part, &[("distance", typed("0 cm"))]).unwrap_err();
    assert_eq!(source(&part, &depth).unwrap(), "1 cm");
    assert_eq!(names(&part), before);
    part.assert_volume(1.0);
}

/// The document of an earlier version has numbers, and an edit gives them parameters.
#[test]
fn an_extrusion_without_parameters_gets_them_from_an_edit() {
    let mut part = fixture();
    part.add("extrude", json!({ "sketchIndex": 0, "distance": 1.0 }));
    let before = names(&part).len();
    assert_eq!(edit(&mut part, &[("distance", typed("2 cm"))]), Ok(true));
    assert_eq!(names(&part).len(), before + 2);
    part.assert_volume(2.0);
}

#[test]
fn a_deleted_feature_takes_its_parameters_with_it() {
    let (mut part, depth, taper) = extruded("1 cm");
    let reader = format!("{taper} * 2");
    part.doc.add_user_parameter("lean", &reader).unwrap();
    let id = newest(&part);
    part.doc.delete_feature(id).unwrap();
    assert_eq!(source(&part, &depth), None);
    assert!(source(&part, &taper).is_some(), "an expression reads it");
}

/// The second feature follows the size of the first one; it does not own that size.
#[test]
fn a_size_belongs_to_the_feature_that_made_it() {
    let (mut part, depth, _) = extruded("1 cm");
    let args = [
        ("distance", typed(&depth)),
        ("boolean", chosen("New Solid")),
    ];
    part.panel(Kind::Extrude, &args);
    assert_eq!(part.shown("distance"), typed(&depth));
    edit(&mut part, &[("distance", typed("3 cm"))]).unwrap();
    assert_eq!(source(&part, &depth).unwrap(), "1 cm");
    let id = newest(&part);
    part.doc.delete_feature(id).unwrap();
    assert!(source(&part, &depth).is_some());
}

#[test]
fn a_scalar_edit_of_the_api_keeps_its_expression() {
    let (mut part, depth, taper) = extruded("1 cm");
    part.doc.add_user_parameter("width", "4 cm").unwrap();
    let scalar =
        |index: i64, value: &str| json!({ "scalars": [{ "index": index, "value": value }] });
    let reply = edit_wire(&mut part, &scalar(0, "width / 2")).unwrap();
    assert_eq!(source(&part, &depth).unwrap(), "width / 2");
    let shown = &reply["feature"]["scalars"][0];
    assert_eq!(shown["expression"], "width / 2", "{reply}");
    assert_eq!(
        shown["parameterId"],
        part.doc.parameters().find(&depth).unwrap()
    );
    part.assert_volume(2.0);
    edit_wire(&mut part, &scalar(1, "3")).unwrap();
    assert_eq!(source(&part, &taper).unwrap(), "3 deg");
    edit_wire(&mut part, &scalar(0, "30 deg")).unwrap_err();
    assert_eq!(source(&part, &depth).unwrap(), "width / 2");
}

/// Each row of a table has its own sizes.
#[test]
fn an_edit_of_a_list_changes_the_parameters_of_its_rows() {
    let mut part = fixture();
    part.add_box();
    let edge = part.edge([1.0, 0.0, 1.0]);
    let sets = json!([{ "edgeRefs": [edge], "radius": "1 mm" }]);
    let before = names(&part);
    part.add("fillet", json!({ "edgeSets": sets }));
    let made: Vec<_> = names(&part);
    let radius = made.iter().find(|name| !before.contains(name)).unwrap();
    assert_eq!(source(&part, radius).unwrap(), "1 mm");
    let small = 2.0 - part.volume();
    edit_wire(
        &mut part,
        &json!({ "scalars": [{ "index": 0, "value": "2 mm" }] }),
    )
    .unwrap();
    assert_eq!(source(&part, radius).unwrap(), "2 mm");
    let ratio = (2.0 - part.volume()) / small;
    assert!((ratio - 4.0).abs() < 1.0e-6, "{ratio}"); // tol:test
}

/// The sheet accepts each of these values, but the extrusion cannot use them.
#[test]
fn a_model_state_with_a_wrong_size_names_its_cell() {
    for (text, is_depth) in [("5 deg", true), ("0.5 * 2", true), ("5 mm", false)] {
        let (mut part, depth, taper) = extruded("1 cm");
        let name = if is_depth { depth } else { taper };
        let id = part.doc.parameters().find(&name).unwrap();
        let row = json!({ "memberId": 1 });
        let cell = json!({ "row": row, "expression": text });
        let base = source(&part, &name).unwrap();
        let request = json!({
            "rows": [{ "ref": row, "name": "Primary" }],
            "parameters": [{ "parameterId": id, "base": base, "cells": [cell] }],
        });
        let reply = part.request("modelStates.verifyTable", &request).unwrap();
        assert_eq!(reply["valid"], false, "{text}: {reply}");
        let found = &reply["diagnostics"][0];
        assert_eq!(found["parameterId"], id, "{text}: {reply}");
        assert_eq!(found["expression"], text, "{reply}");
    }
}
