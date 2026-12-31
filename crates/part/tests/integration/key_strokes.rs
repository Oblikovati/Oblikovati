// SPDX-License-Identifier: GPL-2.0-only
//! The sources of a linked projection: the planes of the sketches, and the curves of an edge and a
//! face that a key names (#4430).

use crate::support::{PICK_TOL, part_doc, rect_sketch, xy_at_z};
use oblikovati_part::{EvaluatedPart, PartDocument, PartEvaluationService, PartFeatureDefinition};

fn hex(key: &[u8]) -> String {
    key.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A box of 4 x 2 x 1 cm, and one more sketch at a height of 3 cm.
fn boxed() -> (PartDocument, EvaluatedPart) {
    let mut part = part_doc(77, "Box");
    let (sketch, profile) = rect_sketch(0.0, 0.0, 4.0, 2.0);
    let base = part.add_sketch("Base", xy_at_z(0.0), sketch).unwrap();
    let extrusion = PartFeatureDefinition::extrude_new_body(base, profile, 1.0, 0.0).unwrap();
    part.append_feature("Box", extrusion).unwrap();
    let (high, _) = rect_sketch(0.0, 0.0, 1.0, 1.0);
    part.add_sketch("High", xy_at_z(3.0), high).unwrap();
    let shape = PartEvaluationService::new().evaluate(&mut part).unwrap();
    (part, shape)
}

#[test]
fn one_call_gives_the_plane_of_each_sketch() {
    let (part, shape) = boxed();
    let planes = shape.sketch_planes(&part);
    let sketches = part.sketches().sketches();
    assert_eq!(planes.len(), sketches.len());
    for sketch in sketches {
        let alone = shape.sketch_plane(&part, sketch.id()).unwrap();
        assert_eq!(planes[&sketch.id()].recipe(), alone.recipe());
    }
    let heights: Vec<f64> = planes
        .values()
        .map(|plane| plane.recipe().origin[2])
        .collect();
    assert_eq!(heights, [0.0, 3.0]);
}

#[test]
fn a_key_gives_the_points_of_its_edge_only() {
    let (_, shape) = boxed();
    let hit = shape.pick_edge([4.0, 1.0, 10.0], [0.0, 0.0, -1.0], PICK_TOL);
    let key = hex(&hit.unwrap().expect("the edge at x = 4").key);
    let points = shape.edge_points(&key).expect("points");
    assert_eq!(points.len(), 17);
    assert!(points.iter().all(|at| (at[0] - 4.0).abs() < 1.0e-9)); // tol:approx
    let ends = [points[0][1], points[16][1]];
    assert!((ends[0] - ends[1]).abs() > 1.999, "{ends:?}");
    assert!(shape.face_strokes(&key, 0.02).is_none());
}

#[test]
fn a_key_gives_the_border_of_its_face_only() {
    let (_, shape) = boxed();
    let hit = shape.pick_face([2.0, 1.0, 10.0], [0.0, 0.0, -1.0]);
    let key = hex(&hit.unwrap().expect("the top face").face_key);
    let border = shape.face_strokes(&key, 0.02).expect("border");
    assert_eq!(border.polyline_lengths.expect("lengths").len(), 4);
    let places = border.vertex_coordinates.expect("coordinates");
    let heights = places.as_chunks::<3>().0.iter().map(|at| at[2]);
    let is_top = |height: f64| (height - 1.0).abs() < 1.0e-9; // tol:approx
    assert!(heights.into_iter().all(is_top));
    assert_eq!(shape.edge_points(&key), None);
}
