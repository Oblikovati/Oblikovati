// SPDX-License-Identifier: GPL-2.0-only
//! Finish and Mark from the API, from their panels, and through an edit (#4424).
use super::{
    PartFeatureKind as Kind,
    args_fixture::{Fixture, chosen, selected},
    finish::APPEARANCES,
    modify_fixture::{TOP, UP, add_lines, block, rod},
};
use crate::{
    feature::{finish::FinishType, mark::MarkMethod, part::PartFeatureDefinition},
    kernel::finish_appearance_rgba,
};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn text(value: &str) -> PanelValue {
    PanelValue::Text(value.into())
}

#[test]
fn a_finish_keeps_all_of_its_properties() {
    let (mut part, top) = block();
    let args = json!({
        "faceRefs": [top], "type": "Heat Treatment", "process": "Nitriding",
        "appearance": "Black", "hardness": "65 HRC", "depth": "0.3 mm",
        "description": "Gas nitriding", "shortDescription": "Nitride", "comment": "Two hours",
    });
    assert_eq!(part.add("finish", args)["name"], "Finish1");
    let PartFeatureDefinition::Finish(finish) = part.last() else {
        panic!("{:?}", part.last());
    };
    let finish = finish.recipe();
    assert_eq!(finish.finish_type, FinishType::HeatTreatment);
    let texts = [
        &finish.process,
        &finish.hardness,
        &finish.depth,
        &finish.short_description,
    ];
    assert_eq!(texts, ["Nitriding", "65 HRC", "0.3 mm", "Nitride"]);
    part.assert_volume(2.0);
}

#[test]
fn a_finish_names_the_argument_that_is_wrong() {
    let (mut part, top) = block();
    let base = json!({ "faceRefs": [top] });
    for (key, value) in [
        ("faceRefs", json!([])),
        ("faceRefs", json!(["00ff"])),
        ("appearance", json!("Plaid")),
        ("type", json!("Varnish")),
        ("process", json!(7)),
    ] {
        part.assert_refused("finish", &base, key, value);
    }
    let nothing = json!({ "faceRefs": [top], "excludedFaceRefs": [top] });
    let error = part.try_add("finish", nothing).unwrap_err();
    assert!(error.contains("after exclusion"), "{error}");
}

/// A name without a color of its own would show the gray of an unknown name.
#[test]
fn each_appearance_of_the_panel_has_a_color() {
    let unknown = finish_appearance_rgba("no such name");
    for name in APPEARANCES {
        assert_ne!(finish_appearance_rgba(name), unknown, "{name}");
    }
    assert_eq!(
        APPEARANCES.iter().collect::<BTreeSet<_>>().len(),
        APPEARANCES.len()
    );
}

#[test]
fn the_finish_panel_makes_and_edits_the_feature() {
    let (mut part, top) = block();
    let bottom = part.face([TOP[0], TOP[1], 0.0], UP.map(|axis| -axis));
    let faces = selected([&format!("face:{top}"), &bottom]);
    let values = [
        ("faces", faces),
        ("excluded", selected([&bottom])),
        ("type", chosen("Material Coating")),
        ("process", text("Ni/Cr")),
    ];
    part.panel(Kind::Finish, &values);
    part.edit_last(json!({ "args": { "appearance": "Teal" } }))
        .unwrap();
    let PartFeatureDefinition::Finish(finish) = part.last() else {
        panic!("{:?}", part.last());
    };
    let finish = finish.recipe();
    assert_eq!(
        (finish.appearance, finish.process),
        ("Teal".into(), "Ni/Cr".into())
    );
    assert_eq!(
        (finish.included_faces.len(), finish.excluded_faces.len()),
        (2, 1)
    );
}

const CROSS: [[[f64; 2]; 2]; 2] = [[[1.2, 0.2], [1.8, 0.8]], [[1.2, 0.8], [1.8, 0.2]]];

/// The number of display triangles of the mark on the only body.
fn mark_triangles(part: &mut Fixture) -> usize {
    let part = part.eval.evaluate(&mut part.doc).unwrap();
    let mut bodies = part.evaluation().ordered_bodies();
    bodies.next().unwrap().mark_overlay_triangles().len()
}

fn marked(args: Value) -> Fixture {
    let (mut part, _) = block();
    let mut args = args;
    args["sketchIndex"] = json!(add_lines(&mut part, 100, 2.5, &CROSS));
    assert_eq!(part.add("mark", args)["name"], "Mark1");
    part.assert_volume(2.0);
    part
}

#[test]
fn a_mark_shows_its_curves_and_goes_through_the_body() {
    let one = mark_triangles(&mut marked(json!({ "entities": [150] })));
    assert!(one > 0);
    assert_eq!(mark_triangles(&mut marked(json!({}))), 2 * one);
    let through = json!({ "entities": [150], "type": "through" });
    assert_eq!(mark_triangles(&mut marked(through)), 2 * one);
}

#[test]
fn a_mark_names_the_arguments_that_it_cannot_do() {
    let (mut part, top) = block();
    let sketch = add_lines(&mut part, 100, 2.5, &CROSS);
    let base = json!({ "sketchIndex": sketch });
    for (key, value) in [
        ("entities", json!([])),
        ("entities", json!([100])),
        ("faceRefs", json!([top])),
        ("bodyKey", json!("00ff")),
        ("method", json!("paint")),
        ("type", json!("deep")),
    ] {
        part.assert_refused("mark", &base, key, value);
    }
}

#[test]
fn a_mark_does_not_wrap_on_a_round_face() {
    let mut part = rod();
    let sketch = add_lines(&mut part, 200, 1.0, &[[[0.6, 0.0], [0.7, 0.1]]]);
    let args = json!({
        "sketchIndex": sketch, "method": "wrap", "faceRefs": [part.round_face()],
    });
    let error = part.try_add("mark", args).unwrap_err();
    assert!(
        error.contains("a wrap on a curved face is not available"),
        "{error}"
    );
}

#[test]
fn the_mark_panel_makes_and_edits_the_feature() {
    let (mut part, top) = block();
    let sketch = add_lines(&mut part, 100, 2.5, &CROSS);
    let values = [
        ("curves", selected([&format!("sketch:{sketch}")])),
        ("method", chosen("Wrap to Face")),
        ("faces", selected([&format!("face:{top}")])),
    ];
    part.panel(Kind::Mark, &values);
    let both = mark_triangles(&mut part);
    part.edit_last(json!({ "args": { "entities": [151] } }))
        .unwrap();
    assert_eq!(2 * mark_triangles(&mut part), both);
    let PartFeatureDefinition::Mark(mark) = part.last() else {
        panic!("{:?}", part.last());
    };
    assert_eq!(mark.method(), MarkMethod::WrapToFace);
}
