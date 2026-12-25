// SPDX-License-Identifier: GPL-2.0-only
//! Change a feature from its panel (#4308).
use super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    args_fixture::{Fixture, ON, chosen, fixture, selected, typed},
    panel_edit::{same_definition, shown_values},
};
use crate::feature::{
    FeatureId, part::PartFeatureDefinition as Definition, work_geometry::DatumLength,
};
use oblikovati_command_core::PanelValue;
use serde_json::json;

fn edit(part: &mut Fixture, id: FeatureId, values: &[(&str, PanelValue)]) -> Result<bool, String> {
    let values = values.iter().map(|(id, v)| ((*id).to_owned(), v.clone()));
    let (doc, eval) = (&mut part.doc, &mut part.eval);
    let edited = PartFeatureSlice::edit_from_panel(doc, eval, id, &values.collect());
    edited.map_err(|cause| cause.to_string())
}

fn newest(part: &Fixture) -> FeatureId {
    part.doc.features().features().last().unwrap().id()
}

fn box_part() -> (Fixture, FeatureId) {
    let mut part = fixture();
    part.add_box();
    let id = newest(&part);
    (part, id)
}

#[test]
fn an_edit_changes_only_the_edited_input_of_an_earlier_feature() {
    let (mut part, base) = box_part();
    part.panel(Kind::Extrude, &[("boolean", chosen("NewBody"))]);
    part.assert_volume(3.0);
    assert_eq!(
        edit(&mut part, base, &[("distance", typed("30 mm"))]),
        Ok(true)
    );
    part.assert_volume(4.0);
    assert_eq!(part.doc.features().features().len(), 2);
    assert_eq!(
        edit(&mut part, base, &[("direction", chosen("Symmetric"))]),
        Ok(true)
    );
    part.assert_volume(4.0);
    part.face([1.5, 0.5, -1.5], [0.0, 0.0, -1.0]);
}

#[test]
fn values_that_did_not_change_keep_the_feature() {
    let (mut part, id) = box_part();
    let before = part.last().clone();
    let (_, shown) = shown_values(&part.doc, id).unwrap();
    let shown: Vec<_> = shown
        .iter()
        .map(|(id, v)| (id.as_str(), v.clone()))
        .collect();
    assert_eq!(edit(&mut part, id, &shown), Ok(false));
    assert_eq!(part.last(), &before);
}

#[test]
fn an_edit_that_would_lose_an_input_is_refused() {
    let mut part = fixture();
    let start = "origin/plane/xy";
    let from_plane = json!({
        "sketchIndex": 0, "distance": "20 mm", "extent": "distance-from-face", "fromFace": start,
    });
    part.add("extrude", from_plane);
    let (id, before) = (newest(&part), part.last().clone());
    let error = edit(&mut part, id, &[("distance", typed("30 mm"))]).unwrap_err();
    assert!(error.contains("use the API"), "{error}");
    assert_eq!(part.last(), &before);
}

#[test]
fn an_edit_that_the_kernel_cannot_make_changes_nothing() {
    let (mut part, _) = box_part();
    let opening = part.face([1.5, 0.5, 2.0], [0.0, 0.0, 1.0]);
    let open = [
        ("remove_faces", selected([&opening])),
        ("thickness", typed("1 mm")),
    ];
    part.panel(Kind::Shell, &open);
    let (id, before) = (newest(&part), part.last().clone());
    edit(&mut part, id, &[("thickness", typed("9 mm"))]).unwrap_err();
    assert_eq!(part.last(), &before);
    assert_eq!(
        edit(&mut part, id, &[("thickness", typed("2 mm"))]),
        Ok(true)
    );
}

#[test]
fn a_panel_shows_the_name_of_the_parameter_that_drives_a_length() {
    let mut part = fixture();
    let (_, depth, _) = part.doc.add_model_parameter("20 mm").unwrap();
    part.panel(Kind::Extrude, &[("distance", typed(&depth))]);
    let id = newest(&part);
    let (_, shown) = shown_values(&part.doc, id).unwrap();
    assert_eq!(shown.get("distance"), Some(&typed(&depth)));
    let new_body = [("boolean", chosen("NewBody")), ("taper", typed("1 deg"))];
    assert_eq!(edit(&mut part, id, &new_body), Ok(true));
    let Definition::SketchPrism(prism) = part.last() else {
        panic!("{}", part.last().kind());
    };
    assert!(matches!(
        prism.recipe().displacement[2],
        DatumLength::Parameter(_)
    ));
}

#[test]
fn a_comparison_accepts_only_the_last_digits() {
    let plane = |offset: f64| Definition::Point([offset, 0.0, 0.0].map(DatumLength::Constant));
    assert!(same_definition(&plane(0.3), &plane(0.1 + 0.2)));
    assert!(!same_definition(&plane(0.3), &plane(0.300_001)));
    assert!(!same_definition(&plane(0.3), &plane(-0.3)));
}

#[test]
fn a_feature_that_is_not_in_the_part_is_refused() {
    let (mut part, _) = box_part();
    let error = edit(&mut part, FeatureId(99), &[("surface", ON)]).unwrap_err();
    assert!(error.contains("99"), "{error}");
}

/// A panel that was made with "20 mm" showed "2 cm" when the user opened it again.
#[test]
fn an_edit_panel_shows_lengths_in_the_unit_of_the_part() {
    let (part, id) = box_part();
    let (_, shown) = shown_values(&part.doc, id).unwrap();
    assert_eq!(shown["distance"], typed("20 mm"));
}
