// SPDX-License-Identifier: GPL-2.0-only
//! Finish and Mark from the API, from their panels, and through an edit (#4424).
use super::{
    PartFeatureKind as Kind,
    finish::APPEARANCES,
    test_args_fixture::{Fixture, chosen, fixture, selected},
    test_modify_fixture::{TOP, UP, add_lines, block, rod},
};
use crate::{
    eval::body_display::{MARK_COLOR, THREAD_COLOR},
    feature::{finish::FinishType, mark::MarkMethod, part::PartFeatureDefinition},
    kernel::{NamedFaceMesh, PrismMeshOptions, finish_appearance_rgba},
};
use oblikovati_command_core::PanelValue;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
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
    let cross = add_lines(&mut part, 100, 2.5, &CROSS);
    args["sketchIndex"] = json!(part.position(cross));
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
fn a_mark_tells_why_it_has_no_body() {
    let mut part = fixture();
    part.add_surface(0.0, 1.0);
    let cross = add_lines(&mut part, 100, 2.5, &CROSS);
    let args = json!({ "sketchIndex": part.position(cross) });
    let error = part.try_add("mark", args.clone()).unwrap_err();
    let no_volume = "Mark failed. The selected component has no volume.";
    assert!(error.contains(no_volume), "{error}");
    let block = json!({ "sketchIndex": 0, "distance": "20 mm", "operation": "new" });
    for _ in 0..2 {
        part.add("extrude", block.clone());
    }
    let error = part.try_add("mark", args).unwrap_err();
    assert!(error.contains("multiple solid bodies"), "{error}");
}

#[test]
fn a_mark_names_the_arguments_that_it_cannot_do() {
    let (mut part, top) = block();
    let sketch = add_lines(&mut part, 100, 2.5, &CROSS);
    let base = json!({ "sketchIndex": part.position(sketch) });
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
        "sketchIndex": part.position(sketch), "method": "wrap", "faceRefs": [part.round_face()],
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
        ("automatic_face_chain", PanelValue::Toggle(true)),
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
    assert!(mark.automatic_face_chain());
}

/// Each cosmetic feature makes a new body, and it must not remove what the earlier ones show.
#[test]
fn a_body_keeps_its_threads_its_marks_and_its_colors() {
    let mut part = rod();
    let side = part.round_face();
    let top = part.face([0.0, 0.0, 3.0], UP);
    let top = top.trim_start_matches("face:");
    let line = add_lines(&mut part, 200, 3.0, &[[[-0.2, 0.0], [0.2, 0.0]]]);
    let thread = |offset: &str| {
        json!({
            "faceRef": side, "designation": "M10x1.5", "length": "5 mm", "offset": offset,
        })
    };
    part.add("finish", json!({ "faceRefs": [top], "appearance": "Gold" }));
    part.add("mark", json!({ "sketchIndex": part.position(line) }));
    part.add("thread", thread("0 mm"));
    let one = shown(&mut part);
    part.add("thread", thread("20 mm"));
    let two = shown(&mut part);
    assert!(one[1] > 0 && two[1] > one[1], "{one:?} {two:?}");
    assert!(one[2] > 0 && two[2] == one[2], "{one:?} {two:?}");
    assert_eq!((one[0], two[0]), (1, 1));
}

/// A feature that changes the shape keeps the color of a face that is still there.
#[test]
fn a_fillet_keeps_the_color_of_the_other_faces() {
    let (mut part, _) = block();
    let bottom = part.face([TOP[0], TOP[1], 0.0], UP.map(|axis| -axis));
    let bottom = bottom.trim_start_matches("face:");
    part.add(
        "finish",
        json!({ "faceRefs": [bottom], "appearance": "Gold" }),
    );
    let edge = part.edge([1.5, 0.0, 2.0]);
    let edge = edge.trim_start_matches("edge:");
    part.add("fillet", json!({ "edgeRefs": [edge], "radius": "1 mm" }));
    assert_eq!(shown(&mut part)[0], 1);
}

/// A feature that changes the shape keeps the lines, but not where it removed the face.
#[test]
fn a_later_cut_keeps_the_thread_and_the_mark_beside_it() {
    let mut part = rod();
    let side = part.round_face();
    let line = add_lines(&mut part, 200, 3.0, &[[[-0.2, 0.0], [0.2, 0.0]]]);
    part.add("mark", json!({ "sketchIndex": part.position(line) }));
    part.add(
        "thread",
        json!({ "faceRef": side, "designation": "M10x1.5", "length": "30 mm", "offset": "0 mm" }),
    );
    let before = shown(&mut part);
    let mut outline = Sketch2D::default();
    let center = SketchEntityId(301);
    outline.add_point(center, [0.0, 0.0]).unwrap();
    outline
        .add_circle(SketchEntityId(302), center, 1.0)
        .unwrap();
    let outline = part.doc.add_sketch("Cut", SketchPlane::xy(), outline);
    let cut = json!({
        "sketchIndex": part.position(outline.unwrap().0), "distance": "10 mm", "operation": "cut",
    });
    part.add("extrude", cut);
    let after = shown(&mut part);
    assert_eq!(after[2], before[2], "the mark is on the other end");
    let kept = after[1] as f64 / before[1] as f64;
    assert!((0.55..0.75).contains(&kept), "{before:?} {after:?}");
}

/// The number of colored faces, of thread triangles, and of mark triangles of the only body.
fn shown(part: &mut Fixture) -> [usize; 3] {
    let shape = part.eval.evaluate(&mut part.doc).unwrap();
    let body = shape.live_body_slots()[0];
    let options = PrismMeshOptions {
        chord_error: 0.05,
        angular_error: 0.25,
    };
    let meshes = shape.display_body(body, options).unwrap();
    let colored =
        |(mesh, color): &&(NamedFaceMesh, Option<_>)| !mesh.key.is_empty() && color.is_some();
    let lines = |wanted| {
        let mut lines = meshes.iter().filter(|(_, color)| *color == Some(wanted));
        lines.next().map_or(0, |(mesh, _)| mesh.triangles.len())
    };
    let colors = meshes.iter().filter(colored).count();
    [colors, lines(THREAD_COLOR), lines(MARK_COLOR)]
}
