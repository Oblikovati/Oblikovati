// SPDX-License-Identifier: GPL-2.0-only
//! Change a feature from its panel (#4308).
use super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    linked_args::SizeLinks,
    panel_edit::{same_definition, shown_values},
    test_args_fixture::{Fixture, ON, chosen, fixture, selected, typed},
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
    part.panel(Kind::Extrude, &[("boolean", chosen("New Solid"))]);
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
fn a_size_of_a_feature_reads_its_own_parameter() {
    let mut part = fixture();
    part.panel(Kind::Extrude, &[("distance", typed("8 mm"))]);
    let id = newest(&part);
    let read = |field| PartFeatureSlice::field_parameter(&part.doc, id, field);
    let size = read("distance").expect("the parameter of the distance");
    assert_eq!(part.doc.parameters().get(size).unwrap().source, "8 mm");
    assert_eq!(read("direction"), None);
}

/// The size of a feature in an old file is a number without a parameter.
#[test]
fn a_plain_size_gets_a_parameter_and_the_feature_stays() {
    let mut part = fixture();
    let values = [("distance".to_owned(), typed("8 mm"))].into();
    let slice = PartFeatureSlice::new(Kind::Extrude);
    let (doc, eval) = (&mut part.doc, &mut part.eval);
    slice
        .make_from_panel(doc, eval, &values, SizeLinks::Keep)
        .unwrap();
    let id = newest(&part);
    let read = |part: &Fixture| PartFeatureSlice::field_parameter(&part.doc, id, "distance");
    assert_eq!(read(&part), None);
    PartFeatureSlice::give_parameters(&mut part.doc, &mut part.eval, id).unwrap();
    let size = read(&part).expect("the parameter of the distance");
    assert_eq!(part.doc.parameters().get(size).unwrap().source, "8 mm");
    part.assert_volume(0.8);
}

/// The panel shows the reason before OK, and the part stays as it was (#4432).
#[test]
fn a_panel_tells_which_values_describe_no_feature() {
    let (mut part, id) = box_part();
    let before = part.last().clone();
    let mut refusal = |field: &str, value| {
        let values = [(field.to_owned(), value)].into();
        let refused = PartFeatureSlice::edit_refusal(&mut part.doc, &mut part.eval, id, &values);
        refused.map(|cause| cause.to_string())
    };
    assert_eq!(refusal("distance", typed("30 mm")), None);
    let cause = refusal("profiles", selected(["sketch:99/profile/0"]));
    let cause = cause.expect("the part has no sketch 99");
    assert!(cause.contains("sketch:99"), "{cause}");
    assert_eq!(part.last(), &before);
    let slice = PartFeatureSlice::new(Kind::Extrude);
    let empty = Default::default();
    let refusal = slice.panel_refusal(&mut part.doc, &mut part.eval, &empty);
    assert_eq!(
        refusal, None,
        "the only profile and the default sizes make a feature"
    );
    assert_eq!(part.doc.features().features().len(), 1);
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
    // The panel has no field for the thickness of a wall.
    let wall = json!({ "sketchIndex": 0, "distance": "20 mm", "thinThickness": "1 mm" });
    part.add("extrude", wall);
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
    let depth = "depth";
    part.doc.add_user_parameter(depth, "20 mm").unwrap();
    part.panel(Kind::Extrude, &[("distance", typed(depth))]);
    let id = newest(&part);
    let (_, shown) = shown_values(&part.doc, id).unwrap();
    assert_eq!(shown.get("distance"), Some(&typed(depth)));
    let new_body = [("boolean", chosen("New Solid")), ("taper", typed("1 deg"))];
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

/// 2.01 cm * 10 = 20.099999999999998 in IEEE 754; pattern spacing must display as "20.1 mm" (#4425).
#[test]
fn a_pattern_distance_shows_clean_millimeters_without_rounding_noise() {
    let (mut part, box_id) = box_part();
    let source = format!("feature:{}", box_id.0);
    let values = [
        ("sources", super::test_args_fixture::selected([&source])),
        ("count1", typed("4")),
        ("spacing1", typed("20.1 mm")),
        (
            "distribution1",
            super::test_args_fixture::chosen("Distance"),
        ),
    ];
    part.panel(super::PartFeatureKind::RectangularPattern, &values);
    let id = part.doc.features().features().last().unwrap().id();
    let (_, shown) = shown_values(&part.doc, id).unwrap();
    assert_eq!(shown["spacing1"], typed("20.1 mm"));
    assert_eq!(shown["count1"], typed("4"));
}
