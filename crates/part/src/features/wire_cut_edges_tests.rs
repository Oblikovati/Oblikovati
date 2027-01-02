// SPDX-License-Identifier: GPL-2.0-only
//! The cut edges of one section make one contour in the sketch (#4405).
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    features::test_args_fixture::Fixture,
    sketch::{Sketch2D, SketchPlane},
};
use oblikovati_api::wire::{
    METHOD_FEATURES_DELETE, METHOD_FREEFORM_CONVERT_TO_NURBS, METHOD_SKETCH_PROJECT_CUT_EDGES,
};
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{PlacedSketch, SketchPlaneOptions};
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

/// The kernel gives some thousand points for this section. As many lines made the projection longer
/// than the time limit of an add-in call (#4405).
#[test]
fn the_section_of_a_rounded_body_has_few_lines() {
    let mut part = empty_part();
    let size = json!({ "sizeX": "10 cm", "sizeY": "10 cm", "sizeZ": "10 cm" });
    part.add("freeformBox", size);
    let id = part.doc.features().features().last().unwrap().id().0;
    let convert = json!({ "id": id, "replace": true, "name": "Nurbs1" });
    part.request(METHOD_FREEFORM_CONVERT_TO_NURBS, &convert)
        .unwrap();
    let mut recipe = SketchPlane::xy().recipe();
    recipe.origin[2] = 2.5;
    project_on(
        &mut part,
        SketchPlane::from_recipe(recipe, SketchPlaneOptions::default()).unwrap(),
    );
    let lines = section(&part).cut_edge_projection_count();
    assert!((40..1000).contains(&lines), "{lines} lines");
}
