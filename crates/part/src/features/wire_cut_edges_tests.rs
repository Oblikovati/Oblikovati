// SPDX-License-Identifier: GPL-2.0-only
//! The cut edges of one section make one contour in the sketch (#4405).
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    features::test_args_fixture::Fixture,
    kernel::body_queries::hex_key,
    sketch::{Sketch2D, SketchPlane},
};
use oblikovati_api::wire::{
    METHOD_FEATURES_DELETE, METHOD_FREEFORM_CONVERT_TO_NURBS, METHOD_SKETCH_PROJECT_CUT_EDGES,
};
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{PlacedSketch, SketchKernelService};
use serde_json::json;
use std::collections::BTreeSet;

fn empty_part() -> Fixture {
    Fixture {
        doc: PartDocument::new(DocumentId::new(1).unwrap(), "Sections"),
        eval: PartEvaluationService::new(),
    }
}

/// Project the section on the XY plane into a new sketch, which is the only one.
fn project(part: &mut Fixture) {
    project_on(part, SketchPlane::xy());
}

fn project_on(part: &mut Fixture, plane: SketchPlane) {
    let added = part.doc.add_sketch("Section", plane, Sketch2D::default());
    added.unwrap();
    let args = json!({ "sketchIndex": 0 });
    let made = part.request(METHOD_SKETCH_PROJECT_CUT_EDGES, &args);
    made.unwrap();
}

fn section(part: &Fixture) -> &PlacedSketch {
    &part.doc.sketches().sketches()[0]
}

/// Before the correction each line had its own two points, and no profile was possible.
#[test]
fn the_section_of_a_box_is_a_profile() {
    let mut part = empty_part();
    part.add_primitive(&json!({ "kind": "block", "min": [0., 0., -1.], "max": [2., 3., 1.] }));
    project(&mut part);
    let sketch = section(&part);
    let lines = sketch.cut_edge_projection_count();
    let owned: BTreeSet<_> = sketch.cut_edge_owned_entities().into_iter().collect();
    assert_eq!((lines, owned.len()), (4, 8), "four lines and four points");
    let before = part.volume();
    let args = json!({ "sketchIndex": 0, "distance": "10 mm", "operation": "newSolid" });
    part.add("extrude", args);
    part.assert_volume(before + 6.0);
}

/// The surface is curved, and its section is straight.
#[test]
fn a_straight_section_of_a_spline_surface_is_one_line() {
    let mut part = empty_part();
    let row = |x: f64, z: f64| json!([[x, 0.0, z], [x, 2.0, z], [x, 5.0, z]]);
    let rows = [row(0.0, -2.0), row(1.0, -1.0), row(1.5, 1.0), row(0.5, 2.0)];
    part.add("networkSurface", json!({ "uCurves": rows }));
    project(&mut part);
    assert_eq!(section(&part).cut_edge_projection_count(), 1);
}

/// A solid that starts on the sketch plane gave its own profile to the sketch.
#[test]
fn a_solid_from_the_sketch_is_not_in_its_section() {
    let mut part = empty_part();
    part.add_primitive(&json!({ "kind": "block", "min": [0., 0., -1.], "max": [2., 3., 1.] }));
    project(&mut part);
    let args = json!({ "sketchIndex": 0, "distance": "10 mm", "operation": "newSolid" });
    part.add("extrude", args);
    let changed = super::sync_cut_edge_projections(&mut part.doc, &mut part.eval);
    assert!(!changed.unwrap(), "the section did not change");
    assert_eq!(section(&part).cut_edge_projection_count(), 4);
}

/// The cut changes the body that the section comes from, and the section must not see the cut: it
/// is the state of the model before the sketch (#4405).
#[test]
fn a_cut_from_the_sketch_does_not_change_its_section() {
    let mut part = empty_part();
    part.add_primitive(&json!({ "kind": "block", "min": [0., 0., -1.], "max": [2., 3., 1.] }));
    project(&mut part);
    let args = json!({ "sketchIndex": 0, "distance": "10 mm", "operation": "cut" });
    part.add("extrude", args);
    part.assert_volume(6.0);
    let changed = super::sync_cut_edge_projections(&mut part.doc, &mut part.eval);
    assert!(!changed.unwrap(), "the section did not change");
    assert_eq!(section(&part).cut_edge_projection_count(), 4);
}

/// The record of a deleted line stays, and the old lines then stayed beside the new ones.
#[test]
fn the_update_after_a_deleted_line_keeps_no_old_line() {
    let mut part = empty_part();
    part.add_primitive(&json!({ "kind": "block", "min": [0., 0., -1.], "max": [2., 3., 1.] }));
    project(&mut part);
    let placed = section(&part).clone();
    let mut geometry = placed.geometry().clone();
    let line = geometry.lines()[0].id;
    geometry.delete_entities(&[line]).unwrap();
    let replaced = part.doc.replace_sketch_geometry(placed.id(), geometry);
    replaced.unwrap();
    super::sync_cut_edge_projections(&mut part.doc, &mut part.eval).unwrap();
    assert_eq!(section(&part).geometry().lines().len(), 4);
}

/// The same sketch with a pattern that has the first projected line as its seed.
fn with_pattern(geometry: &Sketch2D) -> Sketch2D {
    let mut recipe = serde_json::to_value(geometry.recipe()).unwrap();
    recipe["version"] = json!(27);
    let splines = ["ellipses", "splines", "offset_splines", "defining_points"];
    let settings = [
        "dimension_placements",
        "reference_dimensions",
        "dimension_limits",
    ];
    for list in splines
        .iter()
        .chain(&settings)
        .chain(&["centerlines", "construction_curves"])
    {
        if recipe[*list].is_null() {
            recipe[*list] = json!([]);
        }
    }
    recipe["rectangular_patterns"] = json!([{
        "id": 9000, "members": [],
        "definition": {
            "seed": [geometry.lines()[0].id], "fitted": false, "suppressed": [],
            "directions": [{ "vector": [1.0, 0.0], "count": 1.0, "spacing": 1.0 }],
        },
    }]);
    Sketch2D::from_recipe(&serde_json::from_value(recipe).unwrap()).unwrap()
}

/// Before the correction the old lines stayed beside the new ones, and nothing told the user.
#[test]
fn a_section_that_a_pattern_holds_is_a_failed_sketch_until_the_model_agrees() {
    let mut part = empty_part();
    part.add_primitive(&json!({ "kind": "block", "min": [0., 0., -1.], "max": [2., 3., 1.] }));
    project(&mut part);
    let placed = section(&part).clone();
    let held = with_pattern(placed.geometry());
    part.doc.replace_sketch_geometry(placed.id(), held).unwrap();
    part.add_primitive(&json!({ "kind": "block", "min": [5., 0., -1.], "max": [7., 3., 1.] }));
    let second = part.doc.features().features().last().unwrap().id();
    assert!(super::sync_cut_edge_projections(&mut part.doc, &mut part.eval).unwrap());
    let cause = part.doc.failed_sketch_solve(placed.id()).expect("a cause");
    assert!(cause.contains("pattern"), "{cause}");
    assert_eq!(
        section(&part).geometry().lines().len(),
        4,
        "the old lines stay"
    );
    let args = json!({ "sketchIndex": 0, "distance": "10 mm", "operation": "newSolid" });
    let refusal = part.try_add("extrude", args).unwrap_err();
    assert!(refusal.contains("pattern"), "{refusal}");
    part.request(METHOD_FEATURES_DELETE, &json!({ "id": second.0 }))
        .unwrap();
    assert!(super::sync_cut_edge_projections(&mut part.doc, &mut part.eval).unwrap());
    assert_eq!(part.doc.failed_sketch_solve(placed.id()), None);
}

/// A box of a subdivision cage with one moved corner and one crease, as a body of spline faces.
fn shaped_nurbs_body() -> Fixture {
    let mut part = empty_part();
    let size = json!({ "sizeX": "10 cm", "sizeY": "10 cm", "sizeZ": "10 cm" });
    let id = part.add("freeformBox", size)["id"].as_u64().unwrap();
    let moved = json!({ "id": id, "vertices": [0], "translation": [-1.0, 0.0, 0.0] });
    let creased = json!({ "id": id, "edges": [[0, 1]], "sharpness": 1.0 });
    let converted = json!({ "id": id, "replace": true, "name": "Nurbs" });
    for (method, args) in [
        ("freeform.moveVertices", moved),
        ("freeform.creaseEdges", creased),
        ("freeform.convertToNurbs", converted),
    ] {
        part.request(method, &args).unwrap();
    }
    part
}

/// The largest distance (cm) from the curves of the section on `plane` to the body.
fn section_gap(part: &mut Fixture, plane: SketchPlane) -> f64 {
    let geometry = section(part).geometry().clone();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let (history, document) = (evaluated.scope(), evaluated.document_guid());
    let (_, body) = evaluated.evaluation().ordered_body_slots().next().unwrap();
    let curves = SketchKernelService::sample_curves(&geometry, 1e-3).unwrap();
    let places = curves.into_iter().flatten();
    let places: Vec<_> = places.map(|at| plane.to_model(at).unwrap()).collect();
    let mut gaps = vec![f64::INFINITY; places.len()];
    for key in body.face_reference_keys(history, document).unwrap() {
        let key = hex_key(&key);
        let inputs = places.concat();
        let hit = body.body_face_evaluate(history, document, &key, "closestPoint", &inputs);
        let near = hit.unwrap().points.unwrap();
        for ((gap, at), near) in gaps.iter_mut().zip(&places).zip(near.chunks(3)) {
            *gap = gap.min(crate::vec3::dist(*at, [near[0], near[1], near[2]]));
        }
    }
    gaps.into_iter().fold(0.0, f64::max)
}

/// The section had about ten thousand short lines, and the command did not come to an end.
#[test]
fn a_section_of_a_free_surface_has_one_smooth_curve_for_each_face() {
    let mut part = shaped_nurbs_body();
    let [at, up] = [[0.0, 0.0, 2.5], [0.0, 0.0, 1.0]];
    let plane = SketchPlane::from_origin_normal(at, up, Default::default()).unwrap();
    project_on(&mut part, plane);
    let placed = section(&part);
    let splines = placed.geometry().splines();
    assert_eq!(
        (placed.cut_edge_projection_count(), splines.len()),
        (16, 16)
    );
    let most = splines.iter().map(|spline| spline.points().len()).max();
    assert!(most <= Some(16), "points of a spline: {most:?}");
    let gap = section_gap(&mut part, plane);
    assert!(gap < 1e-2, "{gap} cm from the body");
    let changed = super::sync_cut_edge_projections(&mut part.doc, &mut part.eval);
    assert!(!changed.unwrap(), "the section did not change");
    let args = json!({ "sketchIndex": 0, "distance": "10 mm", "operation": "newSolid" });
    part.add("extrude", args);
}

fn block(min: [f64; 3], max: [f64; 3]) -> serde_json::Value {
    json!({ "kind": "block", "min": min, "max": max })
}

/// The volume of an extrusion of 1 cm from the first region of the section of these bodies.
fn extruded_section(bodies: &[serde_json::Value]) -> f64 {
    let mut part = empty_part();
    bodies.iter().for_each(|body| part.add_primitive(body));
    project(&mut part);
    extrude_section(&mut part)
}

fn extrude_section(part: &mut Fixture) -> f64 {
    let before = part.volume();
    let args = json!({ "sketchIndex": 0, "distance": "10 mm", "operation": "newSolid" });
    part.add("extrude", args);
    part.volume() - before
}

/// The curves of the two sections lie on each other, fully or with a part of their length. The
/// extrusion was refused with "join pair unavailable" (#4405).
#[test]
fn sections_with_common_curves_are_profiles() {
    let first = block([0., 0., -1.], [2., 3., 1.]);
    let others = [
        (block([0., 0., -1.], [2., 3., 1.]), 6.0),
        (block([2., 0., -1.], [4., 3., 1.]), 6.0),
        (block([2., 1., -1.], [4., 2., 1.]), 6.0),
        (block([1., 0., -1.], [4., 3., 1.]), 3.0),
    ];
    for (other, volume) in others {
        let made = extruded_section(&[first.clone(), other.clone()]);
        assert!((made - volume).abs() < 1e-9, "{other}: {made} cm3");
    }
    let rod = json!({ "kind": "cylinderCone", "bottom": [0, 0, -1], "top": [0, 0, 1],
        "bottomRadius": 1.0, "topRadius": 1.0 });
    let made = extruded_section(&[rod.clone(), rod]);
    assert!((made - std::f64::consts::PI).abs() < 1e-9, "{made} cm3");
}

/// A plane through the middle of a box of 10 cm.
fn middle_plane() -> SketchPlane {
    let points = [[0., 0., 5.], [1., 0., 5.], [0., 1., 5.]];
    let [origin, x, y] = points;
    SketchPlane::through_points(origin, x, y, Default::default()).unwrap()
}

/// The freeform body and its NURBS copy have the same contour of splines.
#[test]
fn the_section_of_a_form_and_its_nurbs_copy_is_one_profile() {
    let size = json!({ "sizeX": "10 cm", "sizeY": "10 cm", "sizeZ": "10 cm" });
    let mut part = empty_part();
    let form = part.add("freeformBox", size);
    let mut alone = part.clone_of();
    project_on(&mut alone, middle_plane());
    let one_body = extrude_section(&mut alone);
    let args = json!({ "id": form["id"], "replace": false, "name": "Copy" });
    part.request(METHOD_FREEFORM_CONVERT_TO_NURBS, &args)
        .unwrap();
    project_on(&mut part, middle_plane());
    let two_bodies = extrude_section(&mut part);
    assert!(
        (one_body - two_bodies).abs() < 1e-9,
        "{one_body} {two_bodies}"
    );
}

/// The arrangement ignored a spline. The plane x = 0 divides the contour in two equal parts.
#[test]
fn a_contour_of_splines_that_lines_cross_gives_its_parts() {
    let size = json!({ "sizeX": "10 cm", "sizeY": "10 cm", "sizeZ": "10 cm" });
    let mut part = empty_part();
    part.add("freeformBox", size);
    let mut alone = part.clone_of();
    project_on(&mut alone, middle_plane());
    let full = extrude_section(&mut alone);
    part.add_primitive(&block([0., -9., 4.], [9., 9., 6.]));
    project_on(&mut part, middle_plane());
    let half = extrude_section(&mut part);
    assert!((half - full / 2.0).abs() < 1e-5, "{half} of {full}");
}
