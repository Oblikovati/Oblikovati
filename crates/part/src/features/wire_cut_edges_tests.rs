// SPDX-License-Identifier: GPL-2.0-only
//! The cut edges of one section make one contour in the sketch (#4405).
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    features::test_args_fixture::Fixture,
    sketch::{Sketch2D, SketchPlane},
};
use oblikovati_api::wire::METHOD_SKETCH_PROJECT_CUT_EDGES;
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::PlacedSketch;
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
    let plane = SketchPlane::xy();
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
