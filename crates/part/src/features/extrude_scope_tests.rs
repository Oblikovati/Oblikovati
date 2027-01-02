// SPDX-License-Identifier: GPL-2.0-only
//! The bodies and the side of the profile that an extrusion of the panel changes (#4432).
//! The profile is a square with a side of 1 cm from (1, 0) cm; the box above it is 2 cm high.
use super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    test_args_fixture::{Fixture, ON, chosen, fixture, selected, typed},
};
use crate::{
    feature::{part::PartFeatureDefinition, work_geometry::DatumLength},
    kernel::body_queries::hex_key,
};
use oblikovati_command_core::{CommandSlice, PanelValue, ToolLaunchMode};
use serde_json::json;

type Field = (&'static str, PanelValue);

/// A second box from z = 5 to z = 7 cm.
fn add_far_box(part: &mut Fixture) {
    let block = json!({ "kind": "block", "min": [1.0, 0.0, 5.0], "max": [2.0, 1.0, 7.0] });
    part.add_primitive(&block);
}

fn two_boxes() -> (Fixture, Vec<String>) {
    let mut part = fixture();
    part.add_box();
    add_far_box(&mut part);
    let keys = body_keys(&mut part);
    (part, keys)
}

fn body_keys(part: &mut Fixture) -> Vec<String> {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let place = (evaluated.scope(), evaluated.document_guid());
    let bodies = evaluated.evaluation().ordered_bodies();
    let keys = bodies.map(|body| hex_key(body.body_reference_key(place.0, place.1).unwrap()));
    keys.collect()
}

fn extrude(part: &mut Fixture, fields: &[Field]) {
    let mut values = vec![("profiles", selected(["sketch:2/profile/0"]))];
    values.extend(fields.iter().cloned());
    part.panel(Kind::Extrude, &values);
}

fn volumes(part: &mut Fixture) -> Vec<f64> {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let volumes = evaluated.all_body_volumes().unwrap();
    volumes.iter().map(|(_, _, volume)| *volume).collect()
}

fn assert_volumes(part: &mut Fixture, expected: [f64; 2]) {
    let volumes = volumes(part);
    let is_near = |(a, b): (&f64, &f64)| (a - b).abs() < 1e-6; // tol:metric
    let fits = volumes.len() == 2 && volumes.iter().zip(&expected).all(is_near);
    assert!(fits, "{volumes:?} != {expected:?}");
}

/// The gap below the far box is 5 cm high.
#[test]
fn an_extrusion_ends_at_the_selected_body() {
    let (mut part, keys) = two_boxes();
    let far = selected([&keys[1]]);
    let join = [
        ("boolean", chosen("Join")),
        ("solids", far.clone()),
        ("extent", chosen("To Body")),
        ("to_body", far),
    ];
    extrude(&mut part, &join);
    assert_volumes(&mut part, [2.0, 7.0]);
}

#[test]
fn the_second_side_ends_at_the_selected_body() {
    let mut part = fixture();
    let below = json!({ "kind": "block", "min": [1.0, 0.0, -4.0], "max": [2.0, 1.0, -3.0] });
    part.add_primitive(&below);
    let below = body_keys(&mut part);
    let both = [
        ("boolean", chosen("New Solid")),
        ("direction", chosen("Asymmetric")),
        ("distance", typed("1 mm")),
        ("extent2", chosen("To Body")),
        ("to_body2", selected([&below[0]])),
    ];
    extrude(&mut part, &both);
    assert_volumes(&mut part, [1.0, 3.1]);
}

/// Without a selected body, To Next takes the target body; here that is the near box.
#[test]
fn to_next_ends_at_the_selected_terminator() {
    let next = |body: &str, direction| {
        [
            ("boolean", chosen("New Solid")),
            ("extent", chosen("To Next")),
            ("direction", chosen(direction)),
            ("to_body", selected([body])),
        ]
    };
    let mut part = fixture();
    add_far_box(&mut part);
    let keys = body_keys(&mut part);
    extrude(&mut part, &next(&keys[0], "Default"));
    assert_volumes(&mut part, [2.0, 5.0]);
    let mut away = vec![("profiles", selected(["sketch:2/profile/0"]))];
    away.extend(next(&keys[0], "Flipped"));
    let mut part = part.clone_of();
    let refused = part.try_panel(Kind::Extrude, &away).unwrap_err();
    assert!(refused.contains("in the direction"), "{refused}");
}

/// The panel tells it before OK, and not only the evaluation after OK.
#[test]
fn a_terminator_behind_the_sketch_is_a_refusal_of_the_panel() {
    let mut part = fixture();
    add_far_box(&mut part);
    let keys = body_keys(&mut part);
    let values = |direction| {
        let values = [
            ("profiles", selected(["sketch:2/profile/0"])),
            ("boolean", chosen("New Solid")),
            ("extent", chosen("To Next")),
            ("direction", chosen(direction)),
            ("to_body", selected([&keys[0]])),
        ];
        values.map(|(id, value)| (id.to_owned(), value)).into()
    };
    let slice = PartFeatureSlice::new(Kind::Extrude);
    let mut refusal = |direction| {
        let refused = slice.panel_refusal(&mut part.doc, &mut part.eval, &values(direction));
        refused.map(|cause| cause.to_string())
    };
    assert_eq!(refusal("Default"), None);
    let behind = refusal("Flipped").expect("the body is behind the sketch");
    assert!(behind.contains("in the direction"), "{behind}");
}

#[test]
fn an_edit_of_only_the_taper_keeps_the_depth() {
    let mut part = fixture();
    let args = json!({ "sketchIndex": 0, "distance": 2.0, "taper": 0.1 });
    part.add("extrude", args);
    part.edit_last(json!({ "scalars": [{ "index": 1, "value": "5" }] }))
        .unwrap();
    let PartFeatureDefinition::SketchPrism(prism) = part.last() else {
        panic!("{:?}", part.last());
    };
    assert_eq!(prism.displacement()[2], DatumLength::Constant(2.0));
    let taper = prism.taper().unwrap().resolve(part.doc.parameters());
    assert!((taper.unwrap().to_degrees() - 5.0).abs() < 1e-9); // tol:angular
}

#[test]
fn an_end_at_a_body_waits_for_the_body() {
    let tool = PartFeatureSlice::new(Kind::Extrude).start_tool(ToolLaunchMode::Create);
    let mut tool = tool.into_option().expect("the tool of an extrude");
    tool.on_panel_edit("profiles", selected(["sketch:2/profile/0"]));
    tool.on_panel_edit("extent", chosen("To Body"));
    let refused = tool.panel_spec().refused_fields;
    assert!(refused.contains("to_body"), "{refused:?}");
}

#[test]
fn a_cut_changes_only_the_selected_solids() {
    let deep = [
        ("boolean", chosen("Cut")),
        ("distance", typed("60 mm")),
        ("taper", typed("-1 deg")),
    ];
    let (mut part, keys) = two_boxes();
    let mut one = deep.to_vec();
    one.push(("solids", selected([&keys[1]])));
    extrude(&mut part, &one);
    let cut = volumes(&mut part);
    assert!((cut[0] - 2.0).abs() < 1e-6, "{cut:?}"); // tol:metric
    assert!(cut[1] < 1.9, "{cut:?}");
}

#[test]
fn a_cut_of_all_bodies_opens_as_a_cut() {
    let (mut part, _) = two_boxes();
    let cut = [
        ("boolean", chosen("Cut")),
        ("distance", typed("60 mm")),
        ("taper", typed("-1 deg")),
    ];
    extrude(&mut part, &cut);
    assert!(volumes(&mut part).iter().all(|volume| *volume < 1.9));
    assert_eq!(part.shown("boolean"), chosen("Cut"));
    assert_eq!(part.shown("solids"), PanelValue::Selection(Vec::new()));
}

#[test]
fn a_flipped_cut_keeps_the_material_in_the_profile() {
    let mut part = fixture();
    let block = json!({ "kind": "block", "min": [0.0, -1.0, 0.0], "max": [3.0, 2.0, 2.0] });
    part.add_primitive(&block);
    let cut = [
        ("boolean", chosen("Cut")),
        ("distance", typed("10 mm")),
        ("flip_side", ON),
    ];
    extrude(&mut part, &cut);
    assert_eq!(part.shown("flip_side"), ON);
    part.assert_volume(9.0 + 1.0);
}
