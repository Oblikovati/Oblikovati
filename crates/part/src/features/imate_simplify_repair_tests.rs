// SPDX-License-Identifier: GPL-2.0-only
//! iMate, Simplify, and Repair Bodies from the API and from their panels (#4424).
use super::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, ON, chosen, selected, typed},
    test_modify_fixture::{TOP, UP, block},
};
use crate::{
    feature::{
        imate::{IMateCategory, IMateRecipe, IMateSolution},
        part::PartFeatureDefinition,
    },
    kernel::body_queries::hex_key,
};
use oblikovati_command_core::PanelValue;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::{Value, json};

fn imate(part: &Fixture) -> IMateRecipe {
    match part.last() {
        PartFeatureDefinition::IMate(imate) => imate.recipe(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn an_imate_has_the_first_solution_of_its_type() {
    for (kind, size, solution) in [
        ("Mate", "offset", IMateSolution::Mate),
        ("Insert", "offset", IMateSolution::Opposed),
        ("Angle", "angle", IMateSolution::DirectedAngle),
        ("Rotation", "ratio", IMateSolution::Forward),
    ] {
        let (mut part, top) = block();
        let value = match size {
            "angle" => "30 deg",
            "ratio" => "2",
            _ => "3 mm",
        };
        let args = json!({ "faceRef": top, "type": kind, size: value, "maximum": value });
        assert_eq!(part.add("iMate", args)["name"], "iMate:1");
        let imate = imate(&part);
        assert_eq!(
            (imate.solution, imate.max_limit.as_str()),
            (solution, value)
        );
        assert_eq!(imate.category == IMateCategory::Motion, kind == "Rotation");
        part.assert_volume(2.0);
    }
}

#[test]
fn an_imate_suppress_flag_round_trips_through_panel_and_edit() {
    let (mut part, top) = block();
    let args = json!({ "faceRef": top, "type": "Mate", "suppress": true });
    let added = part.add("iMate", args);
    assert!(imate(&part).suppressed);
    let id = added["id"].as_u64().expect("feature id");
    let edit_args = json!({
        "id": id,
        "args": { "faceRef": top, "type": "Mate", "suppress": true, "matchingList": ["CaptureMate"] }
    });
    part.request("features.edit", &edit_args).unwrap();
    assert!(imate(&part).suppressed);
    let detail = part.request("features.get", &json!({ "id": id })).unwrap();
    assert_eq!(detail["feature"]["suppressed"], json!(true));
}

#[test]
fn an_imate_names_the_argument_that_is_wrong() {
    let (mut part, top) = block();
    let base = json!({ "faceRef": top, "type": "Mate" });
    for (key, value) in [
        ("faceRef", json!("00ff")),
        ("type", json!("Glue")),
        ("solution", json!("Inside")),
        ("offset", json!("30 deg")),
        ("angle", json!("30 deg")),
        ("maximum", json!("much")),
        ("matchingList", json!([" "])),
    ] {
        part.assert_refused("iMate", &base, key, value);
    }
}

#[test]
fn the_imate_panel_makes_and_edits_the_feature() {
    let (mut part, top) = block();
    let text = |value: &str| PanelValue::Text(value.into());
    let values = [
        ("face", selected([&format!("face:{top}")])),
        ("solution", chosen("Flush")),
        ("offset", text("2 mm")),
        ("minimum", text("1 mm")),
        ("matching", text("iMate:1, iMate:2")),
    ];
    part.panel(Kind::IMate, &values);
    assert_eq!(imate(&part).matching_list, ["iMate:1", "iMate:2"]);
    part.edit_last(json!({ "args": { "offset": "4 mm" } }))
        .unwrap();
    let imate = imate(&part);
    assert_eq!(
        (imate.offset.as_str(), imate.min_limit.as_str()),
        ("4 mm", "1 mm")
    );
}

/// The box of 10 x 10 x 20 mm, and a small box of 2 x 2 x 2 mm far from it; gives their keys.
fn two_bodies() -> (Fixture, [String; 2]) {
    small_box_at([5.0, 0.0, 0.0])
}

fn small_box_at(corner: [f64; 3]) -> (Fixture, [String; 2]) {
    let (mut part, _) = block();
    let mut square = Sketch2D::default();
    let corners = [[0.0, 0.0], [0.2, 0.0], [0.2, 0.2], [0.0, 0.2]];
    for (id, corner) in (700..).zip(corners) {
        square.add_point(SketchEntityId(id), corner).unwrap();
    }
    for side in 0..4 {
        let ends = [side, (side + 1) % 4].map(|end| SketchEntityId(700 + end));
        square.add_line(SketchEntityId(750 + side), ends).unwrap();
    }
    let options = oblikovati_sketch::SketchPlaneOptions::default();
    let plane = SketchPlane::new(corner, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], options).unwrap();
    let sketch = part.doc.add_sketch("Small", plane, square);
    let sketch = sketch.unwrap().0;
    part.add(
        "extrude",
        json!({ "sketchIndex": part.position(sketch), "distance": "2 mm" }),
    );
    let [big, small] = body_keys(&mut part).try_into().unwrap();
    (part, [big, small])
}

fn body_keys(part: &mut Fixture) -> Vec<String> {
    let shape = part.eval.evaluate(&mut part.doc).unwrap();
    let bodies = shape.evaluation().ordered_bodies();
    let (scope, guid) = (shape.scope(), shape.document_guid());
    bodies
        .map(|body| hex_key(body.body_reference_key(scope, guid).unwrap()))
        .collect()
}

const BIG: f64 = 2.0;
const SMALL: f64 = 0.008;

#[test]
fn a_simplify_removes_bodies_and_makes_envelopes() {
    let (part, [_, small]) = two_bodies();
    for (args, volume) in [
        (json!({ "bodyKeys": [small] }), BIG),
        (json!({ "bodyKeys": [small], "bodyMode": "include" }), SMALL),
        (json!({ "maxDiagonal": "5 mm" }), BIG),
        (json!({ "envelope": "each" }), BIG + SMALL),
        (json!({ "envelope": "allInOne" }), 4.2 * 1.0 * 2.0),
    ] {
        let mut part = part.clone_of();
        part.add("simplify", args);
        part.assert_volume(volume);
    }
}

/// The bodies that are not in the selection stay as they are.
#[test]
fn one_envelope_goes_around_the_selected_bodies() {
    let (mut part, [_, small]) = two_bodies();
    let args = json!({ "envelope": "allInOne", "envelopeBodyKeys": [small] });
    part.add("simplify", args);
    part.assert_volume(BIG + SMALL);
    assert_eq!(body_keys(&mut part).len(), 2);
}

#[test]
fn a_simplify_removes_a_body_that_another_one_hides() {
    let hidden = json!({ "removeInternal": true });
    let (mut part, _) = small_box_at([1.4, 0.4, 0.5]);
    part.assert_volume(BIG + SMALL);
    part.add("simplify", hidden.clone());
    part.assert_volume(BIG);
    let (mut part, _) = two_bodies();
    part.add("simplify", hidden);
    part.assert_volume(BIG + SMALL);
}

/// A block with a closed cube in it, and the key of the top face of the block.
fn hollow_block() -> (Fixture, String) {
    let (mut part, [big, small]) = small_box_at([1.4, 0.4, 0.5]);
    let cut = json!({ "targetBody": big, "toolBodies": [small], "operation": "cut" });
    part.add("combine", cut);
    part.assert_volume(BIG - SMALL);
    let top = part.face(TOP, UP);
    (part, top)
}

/// Scenario "Cancel changes to advanced properties": the option was refused (#4432).
#[test]
fn a_simplify_fills_a_void_and_keeps_the_names_of_the_faces() {
    let (mut part, top) = hollow_block();
    let body = body_keys(&mut part);
    part.panel(Kind::Simplify, &[("fill", ON)]);
    part.assert_volume(BIG);
    assert_eq!(part.face(TOP, UP), top);
    assert_eq!(body_keys(&mut part), body);
    part.edit_last(json!({ "args": { "fillVoids": false, "preset": "noSimplification" } }))
        .unwrap();
    part.assert_volume(BIG - SMALL);
}

/// An envelope and a filled body are two results of one feature.
#[test]
fn a_simplify_fills_a_void_next_to_an_envelope() {
    let (mut part, [big, small]) = small_box_at([1.4, 0.4, 0.5]);
    let kept = json!({ "targetBody": big, "toolBodies": [small], "operation": "cut", "keepToolBodies": true });
    part.add("combine", kept);
    part.assert_volume(BIG);
    let fill = json!({ "fillVoids": true, "envelope": "selected", "envelopeBodyKeys": [small] });
    part.add("simplify", fill);
    part.assert_volume(BIG + SMALL);
    assert_eq!(body_keys(&mut part).len(), 2);
}

#[test]
fn a_simplify_has_an_envelope_type() {
    let (mut part, [_, small]) = two_bodies();
    // The smallest cylinder around a cube of 2 mm.
    let cylinder = std::f64::consts::PI * 0.02 * 0.2;
    part.add(
        "simplify",
        json!({
            "envelope": "selected",
            "envelopeBodyKeys": [small],
            "envelopeType": "orientedCylinder",
        }),
    );
    part.assert_volume(BIG + cylinder);
}

#[test]
fn a_simplify_names_what_it_cannot_do() {
    let (mut part, [_, small]) = two_bodies();
    let base = json!({ "bodyKeys": [small] });
    for (key, value) in [
        ("faceRefs", json!(["00ff"])),
        ("fillVoids", json!("yes")),
        ("bodyKeys", json!(["00ff"])),
        ("envelopeBodyKeys", json!([small])),
        ("maxDiagonal", json!("0 mm")),
        ("envelope", json!("sphere")),
        ("envelopeType", json!("sphere")),
        ("removeInternal", json!("yes")),
    ] {
        part.assert_refused("simplify", &base, key, value);
    }
}

#[test]
fn a_simplify_that_changes_nothing_is_refused() {
    let (mut part, _) = block();
    let refused = part.try_add("simplify", json!({}));
    let message = refused.unwrap_err().to_string();
    assert!(message.contains("an envelope"), "{message}");
}

/// The scenario "Confirm with size exclusion disabled" accepts the panel with all controls off.
#[test]
fn the_simplify_panel_can_keep_the_part_as_it_is() {
    let (mut part, _) = two_bodies();
    part.panel(Kind::Simplify, &[]);
    part.assert_volume(BIG + SMALL);
    assert_eq!(body_keys(&mut part).len(), 2);
}

#[test]
fn the_simplify_panel_has_the_envelope_type_of_the_feature() {
    let (mut part, [_, small]) = two_bodies();
    let values = [
        ("envelope", chosen("Selected Bodies")),
        (
            "envelope_type",
            chosen("Oriented Minimum Bounding Cylinder"),
        ),
        ("envelope_bodies", selected([&small])),
        ("internal", ON),
    ];
    part.panel(Kind::Simplify, &values);
    let cylinder = BIG + std::f64::consts::PI * 0.02 * 0.2;
    part.assert_volume(cylinder);
    // An edit reads all other arguments from the values that the panel shows.
    part.edit_last(json!({ "args": { "bodyMode": "exclude" } }))
        .unwrap();
    part.assert_volume(cylinder);
    match part.last() {
        PartFeatureDefinition::Simplify(it) => assert!(it.recipe().remove_internal_bodies),
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_simplify_panel_shows_a_field_only_when_it_has_an_effect() {
    use super::simplify::is_shown;
    for (field, envelope, by_size, expected) in [
        ("diagonal", "None", false, false),
        ("diagonal", "None", true, true),
        ("envelope_type", "None", false, false),
        ("envelope_type", "Each Top-Level Component", false, true),
        ("envelope_bodies", "Each Top-Level Component", false, false),
        ("envelope_bodies", "Selected Bodies", false, true),
    ] {
        assert_eq!(
            is_shown(field, envelope, by_size),
            expected,
            "{field} {envelope}"
        );
    }
}

#[test]
fn the_simplify_panel_makes_and_edits_the_feature() {
    let (mut part, [_, small]) = two_bodies();
    let values = [
        ("bodies", selected([&small])),
        ("by_size", ON),
        ("diagonal", typed("1 mm")),
    ];
    part.panel(Kind::Simplify, &values);
    part.assert_volume(BIG);
    part.edit_last(json!({ "args": { "bodyKeys": null } }))
        .unwrap();
    part.assert_volume(BIG + SMALL);
}

#[test]
fn a_repair_keeps_a_good_body_and_turns_a_body_when_asked() {
    for args in [
        json!({}),
        json!({ "operation": "stitch", "tolerance": "0.01 mm" }),
    ] {
        let (mut part, _) = block();
        part.add("repairBodies", args);
        part.assert_volume(2.0);
        part.face(TOP, UP);
    }
    let (mut part, _) = block();
    let base = json!({});
    for (key, value) in [
        ("bodyKey", json!("00ff")),
        ("tolerance", json!("1 mm")),
        ("operation", json!("paint")),
        ("faceRefs", json!(["00ff"])),
    ] {
        part.assert_refused("repairBodies", &base, key, value);
    }
}

#[test]
fn the_repair_panel_makes_and_edits_the_feature() {
    let (mut part, _) = block();
    let values = [
        ("body", selected(["body/0"])),
        ("operation", chosen("Stitch")),
        ("tolerance", typed("0.02 mm")),
    ];
    part.panel(Kind::RepairBodies, &values);
    let heal: Value = json!({ "args": { "operation": "heal", "tolerance": null } });
    part.edit_last(heal).unwrap();
    part.assert_panel_shows_all_inputs();
}

#[test]
fn a_copy_object_makes_a_surface_or_joins_one() {
    let (mut part, _) = block();
    let body = body_keys(&mut part).remove(0);
    part.add(
        "copyObject",
        json!({ "bodyKeys": [body], "deleteOriginal": true }),
    );
    let shape = part.eval.evaluate(&mut part.doc).unwrap();
    let bodies: Vec<_> = shape.evaluation().ordered_bodies().collect();
    assert!(bodies.len() == 1 && bodies[0].is_surface());

    let (mut part, _) = block();
    let body = body_keys(&mut part).remove(0);
    let solid = json!({ "bodyKeys": [body], "output": "join", "targetBodyKey": body });
    let error = part.try_add("copyObject", solid).unwrap_err();
    assert!(error.contains("a surface body, not a solid"), "{error}");
    let base = json!({ "bodyKeys": [body] });
    for (key, value) in [
        ("bodyKeys", json!([])),
        ("bodyKeys", json!(["00ff"])),
        ("output", json!("repaired")),
        ("targetBodyKey", json!(body)),
    ] {
        part.assert_refused("copyObject", &base, key, value);
    }
}

#[test]
fn the_copy_object_panel_makes_and_edits_the_feature() {
    let (mut part, _) = block();
    let values = [("bodies", selected(["body/0"]))];
    part.panel(Kind::CopyObject, &values);
    part.assert_panel_shows_all_inputs();
    part.edit_last(json!({ "args": { "output": "composite" } }))
        .unwrap();
    let id = part.doc.features().features().last().unwrap().id();
    let (_, shown) = crate::features::panel_edit::shown_values(&part.doc, id).unwrap();
    assert_eq!(
        shown.get("bodies"),
        Some(&PanelValue::Selection(Vec::new()))
    );
    assert_eq!(shown.get("delete"), Some(&PanelValue::Toggle(true)));
}

#[test]
fn the_derive_panel_makes_and_edits_the_feature() {
    let (source, _) = block();
    let mut part = super::test_args_fixture::fixture();
    part.doc.register_derived_source("/base.opd", &source.doc);
    let values = [
        ("source", PanelValue::Text("/base.opd".into())),
        ("scale", typed("2")),
        ("mirror", ON),
        ("plane", selected(["origin/plane/yz"])),
    ];
    part.panel(Kind::DerivedPart, &values);
    part.assert_volume(16.0);
    part.edit_last(json!({ "args": { "scale": 1.0 } })).unwrap();
    part.assert_volume(2.0);
}
