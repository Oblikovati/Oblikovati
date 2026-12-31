// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::document_sketch::DocumentSketchId;

fn front_face_boundary() -> Vec<[[f64; 3]; 2]> {
    let c0 = [-2.0, -1.25, 2.0];
    let c1 = [2.0, -1.25, 2.0];
    let c2 = [2.0, 1.25, 2.0];
    let c3 = [-2.0, 1.25, 2.0];
    vec![[c0, c1], [c1, c2], [c2, c3], [c3, c0]]
}

#[test]
fn parallel_separated_face_and_xy_plane_produce_no_intersection() {
    let segs = intersect_planar_face_with_plane(
        [0.0, 0.0, 2.0],
        [0.0, 0.0, 1.0],
        &front_face_boundary(),
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
    );
    assert!(segs.is_empty());
}

#[test]
fn centered_front_face_and_yz_plane_produce_vertical_segment() {
    let segs = intersect_planar_face_with_plane(
        [0.0, 0.0, 2.0],
        [0.0, 0.0, 1.0],
        &front_face_boundary(),
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
    );
    assert_eq!(segs.len(), 1);
    let [a, b] = segs[0];
    assert!(a[0].abs() < 1e-6 && b[0].abs() < 1e-6);
    assert!((a[2] - 2.0).abs() < 1e-6 && (b[2] - 2.0).abs() < 1e-6);
    assert!((a[1] - (-1.25)).abs() < 1e-6);
    assert!((b[1] - 1.25).abs() < 1e-6);
}

#[test]
fn plane_outside_face_bounds_produces_no_intersection() {
    let segs = intersect_planar_face_with_plane(
        [0.0, 0.0, 2.0],
        [0.0, 0.0, 1.0],
        &front_face_boundary(),
        [5.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
    );
    assert!(segs.is_empty());
}

/// An entity number names an intersection curve, and an entity number is never used again.
#[test]
fn an_intersection_curve_keeps_its_number_when_another_one_goes() {
    let point = |id, x| SpatialSketchPoint {
        id: SketchEntityId(id),
        position: [x, 0.0, 0.0],
    };
    let curve = |id, ends: [u64; 2]| SpatialSketchIntersectionCurve {
        id: SketchEntityId(id),
        endpoints: ends.map(SketchEntityId),
        path: Vec::new(),
        construction: false,
    };
    let points = (1..5).map(|id| point(id, id as f64)).collect();
    let sketch = SpatialSketch::new(DocumentSketchId(1), None, Vec::new(), Vec::new()).unwrap();
    let curves = vec![curve(5, [1, 2]), curve(6, [3, 4])];
    let sketch = sketch
        .with_points_and_intersection_curves(points, curves)
        .unwrap();
    let mut recipe = sketch.recipe();
    recipe.editing = true;
    let mut sketches = crate::DocumentSketches::default();
    let sketch = SpatialSketch::from_recipe(&recipe).unwrap();
    sketches.add_spatial(sketch).unwrap();
    sketches.delete_spatial_entities(&[5].into()).unwrap();
    let left = sketches.spatial_sketches()[0].intersection_curves();
    let left: Vec<_> = left.iter().map(|it| it.id).collect();
    assert_eq!(left, [SketchEntityId(6)]);
}

#[test]
fn persists_intersection_curve_in_recipe_round_trip() {
    let sketch = SpatialSketch::new(
        DocumentSketchId(1),
        Some("3D Sketch3".into()),
        vec![
            SpatialSketchPoint {
                id: SketchEntityId(1),
                position: [0.0, -1.25, 2.0],
            },
            SpatialSketchPoint {
                id: SketchEntityId(2),
                position: [0.0, 1.25, 2.0],
            },
        ],
        Vec::new(),
    )
    .expect("valid sketch");
    let curve = SpatialSketchIntersectionCurve {
        id: SketchEntityId(3),
        endpoints: [SketchEntityId(1), SketchEntityId(2)],
        path: Vec::new(),
        construction: false,
    };
    let pts = sketch.points().to_vec();
    let updated = sketch
        .with_points_and_intersection_curves(pts, vec![curve.clone()])
        .expect("updated");
    assert_eq!(updated.intersection_curves(), std::slice::from_ref(&curve));
    let restored = SpatialSketch::from_recipe(&updated.recipe()).expect("restored");
    assert_eq!(restored.intersection_curves(), &[curve]);
}
