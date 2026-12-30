// SPDX-License-Identifier: GPL-2.0-only
//! An expression of parameters drives the feature that it makes (#4425).
use super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    test_args_fixture::{Fixture, fixture, selected, typed},
};
use crate::feature::FeatureId;
use serde_json::json;

fn part_with_width() -> Fixture {
    let mut part = fixture();
    part.doc.add_user_parameter("width", "20 mm").unwrap();
    part
}

fn newest(part: &Fixture) -> FeatureId {
    part.doc.features().features().last().unwrap().id()
}

fn parameter_count(part: &Fixture) -> usize {
    let names = (0..20).map(|number| format!("d{number}"));
    names
        .filter(|name| part.doc.parameters().find(name).is_some())
        .count()
}

#[test]
fn a_new_feature_follows_the_parameter_in_its_expression() {
    for from_panel in [true, false] {
        let mut part = part_with_width();
        let made = parameter_count(&part);
        match from_panel {
            true => part.panel(Kind::Extrude, &[("distance", typed("width / 2"))]),
            false => part.add(
                "extrude",
                json!({ "sketchIndex": 0, "distance": "width / 2" }),
            ),
        };
        part.assert_volume(1.0);
        assert_eq!(parameter_count(&part), made + 2);
        part.doc.set_parameter_expression("width", "40 mm").unwrap();
        part.assert_volume(2.0);
    }
}

#[test]
fn an_edited_feature_follows_the_parameter_in_its_expression() {
    let mut part = part_with_width();
    part.add_box();
    let (id, made) = (newest(&part), parameter_count(&part));
    let values = [("distance".to_owned(), typed("width / 2"))].into();
    let edited = PartFeatureSlice::edit_from_panel(&mut part.doc, &mut part.eval, id, &values);
    assert_eq!(edited, Ok(true));
    // The box has a parameter for its distance, and the edit gives it the expression.
    assert_eq!(parameter_count(&part), made);
    part.doc.set_parameter_expression("width", "60 mm").unwrap();
    part.assert_volume(3.0);
}

#[test]
fn an_edit_that_fails_leaves_no_parameter() {
    let mut part = part_with_width();
    part.add_box();
    let top = part.face([1.5, 0.5, 2.0], [0.0, 0.0, 1.0]);
    let open = [
        ("remove_faces", selected([&top])),
        ("thickness", typed("1 mm")),
    ];
    part.panel(Kind::Shell, &open);
    let (id, made) = (newest(&part), parameter_count(&part));
    let values = [("thickness".to_owned(), typed("width / 2.1"))].into();
    let edited = PartFeatureSlice::edit_from_panel(&mut part.doc, &mut part.eval, id, &values);
    edited.unwrap_err();
    assert_eq!(parameter_count(&part), made);
}

/// The name of a feature is not a size, and a request that fails makes no parameter.
#[test]
fn a_feature_name_makes_no_parameter() {
    let mut part = part_with_width();
    let made = parameter_count(&part);
    let args = json!({ "sketchIndex": 0, "distance": "10 mm + 1 cm", "name": "width-width" });
    let reply = part.add("extrude", args);
    assert_eq!(reply["name"], "width-width");
    part.assert_volume(2.0);
    let made = made + 2;
    assert_eq!(parameter_count(&part), made);
    let refused = part.try_add(
        "extrude",
        json!({ "sketchIndex": 9, "distance": "width / 2" }),
    );
    refused.unwrap_err();
    assert_eq!(parameter_count(&part), made);
}

/// The radius of a set is in a row of a list, not in the request itself.
#[test]
fn an_expression_in_a_list_drives_its_feature() {
    let mut part = part_with_width();
    part.add_box();
    let edge = part.edge([1.0, 0.0, 1.0]);
    let made = parameter_count(&part);
    let sets = json!([{ "edgeRefs": [edge], "radius": "width / 20" }]);
    part.add("fillet", json!({ "edgeSets": sets }));
    assert_eq!(parameter_count(&part), made + 1);
    let removed = |part: &mut Fixture| 2.0 - part.volume();
    let small = removed(&mut part);
    part.doc.set_parameter_expression("width", "40 mm").unwrap();
    let ratio = removed(&mut part) / small;
    assert!((ratio - 4.0).abs() < 1.0e-6, "{ratio}"); // tol:test
}

/// The text of the refusal had the name of the new parameter, for example `d1`.
#[test]
fn a_refused_size_is_named_as_the_user_typed_it() {
    let mut part = fixture();
    let args = json!({ "sketchIndex": 0, "distance": "10 mm", "thinThickness": "-2 mm" });
    let before = parameter_count(&part);
    let added = crate::features::add_registry::add_feature_definition(
        &mut part.doc,
        &mut part.eval,
        "extrude",
        &args,
        super::linked_args::SizeLinks::Make,
    );
    let refused = added.map(drop).unwrap_err().to_string();
    assert!(refused.contains("-2 mm"), "{refused}");
    assert_eq!(parameter_count(&part), before);
}
