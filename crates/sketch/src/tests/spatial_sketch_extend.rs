// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for 3D spatial sketch line extension.
use crate::tests::model_compat::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialLineExtendOutcome, SpatialSketch, SpatialSketchLine, SpatialSketchPoint,
        plan_line_extend, ray_segment_intersection_3d,
    },
};

fn id(raw: u64) -> SketchEntityId {
    SketchEntityId(raw)
}

fn sketch_id() -> DocumentSketchId {
    DocumentSketchId(1)
}

fn make_sketch(segments: &[([f64; 3], [f64; 3])]) -> (SpatialSketch, Vec<SketchEntityId>, u64) {
    let mut next = 1u64;
    let mut points = Vec::new();
    let mut lines = Vec::new();
    let mut line_ids = Vec::new();
    for &(a, b) in segments {
        let pa = id(next);
        next += 1;
        let pb = id(next);
        next += 1;
        let lid = id(next);
        next += 1;
        points.push(SpatialSketchPoint {
            id: pa,
            position: a,
        });
        points.push(SpatialSketchPoint {
            id: pb,
            position: b,
        });
        lines.push(SpatialSketchLine {
            id: lid,
            endpoints: [pa, pb],
            construction: false,
        });
        line_ids.push(lid);
    }
    let sketch = SpatialSketch::new(sketch_id(), Some("ExtendToBoundary".into()), points, lines)
        .expect("valid sketch");
    (sketch, line_ids, next)
}

fn approx3(a: [f64; 3], b: [f64; 3]) -> bool {
    (a[0] - b[0]).abs() < 1e-5 && (a[1] - b[1]).abs() < 1e-5 && (a[2] - b[2]).abs() < 1e-5
}

#[test]
fn ray_segment_intersection_hits_perpendicular_boundary() {
    let hit = ray_segment_intersection_3d(
        [-5.0, -3.0, 5.0],
        [0.0, -3.0, 5.0],
        [2.0, -5.0, 5.0],
        [2.0, -1.0, 5.0],
        1e-3,
    );
    let (s, u, pt) = hit.expect("expected forward ray intersection");
    assert!((s - 1.4).abs() < 1e-6);
    assert!((u - 0.5).abs() < 1e-6);
    assert!(approx3(pt, [2.0, -3.0, 5.0]));
}

#[test]
fn ray_segment_intersection_ignores_skew_and_behind_segments() {
    let skew = ray_segment_intersection_3d(
        [-5.0, -3.0, 5.0],
        [0.0, -3.0, 5.0],
        [2.0, -5.0, 6.0],
        [2.0, -1.0, 6.0],
        1e-3,
    );
    assert!(skew.is_none());
    let behind = ray_segment_intersection_3d(
        [-5.0, -3.0, 5.0],
        [0.0, -3.0, 5.0],
        [-7.0, -5.0, 5.0],
        [-7.0, -1.0, 5.0],
        1e-3,
    );
    assert!(behind.is_none());
}

#[test]
fn extend_right_end_meets_vertical_boundary_and_adds_coincident() {
    let (sketch, lines, mut next) = make_sketch(&[
        ([-5.0, -3.0, 5.0], [0.0, -3.0, 5.0]),
        ([2.0, -5.0, 5.0], [2.0, -1.0, 5.0]),
    ]);
    let updated = sketch
        .extend_line(lines[0], [-0.5, -3.0, 5.0], 1e-3, || {
            let allocated = id(next);
            next += 1;
            Ok(allocated)
        })
        .expect("extend succeeded")
        .expect("boundary produced updated sketch");
    let extended = updated.line(lines[0]).expect("extended line exists");
    let (a, b) = updated.line_endpoints(extended).expect("endpoints exist");
    assert!(approx3(a, [-5.0, -3.0, 5.0]));
    assert!(approx3(b, [2.0, -3.0, 5.0]));
    assert!(
        updated
            .constraints()
            .iter()
            .any(|c| c.point == extended.endpoints[1] && c.curve == lines[1]),
        "expected coincident constraint between extended endpoint and boundary curve"
    );
    assert!(
        updated
            .points()
            .iter()
            .all(|pt| !approx3(pt.position, [0.0, -3.0, 5.0])),
        "orphaned original right endpoint should be pruned"
    );
}

#[test]
fn extend_start_end_picks_nearest_boundary() {
    let (sketch, lines, mut next) = make_sketch(&[
        ([0.0, 0.0, 5.0], [5.0, 0.0, 5.0]),
        ([-2.0, -3.0, 5.0], [-2.0, 3.0, 5.0]),
        ([-6.0, -3.0, 5.0], [-6.0, 3.0, 5.0]),
    ]);
    let updated = sketch
        .extend_line(lines[0], [0.5, 0.0, 5.0], 1e-3, || {
            let allocated = id(next);
            next += 1;
            Ok(allocated)
        })
        .expect("extend succeeded")
        .expect("nearest boundary produced updated sketch");
    let extended = updated.line(lines[0]).expect("extended line exists");
    let (a, b) = updated.line_endpoints(extended).expect("endpoints exist");
    assert!(approx3(a, [-2.0, 0.0, 5.0]));
    assert!(approx3(b, [5.0, 0.0, 5.0]));
}

#[test]
fn extend_without_boundary_returns_none() {
    let (sketch, lines, mut next) = make_sketch(&[([-5.0, 0.0, 6.0], [0.0, 0.0, 6.0])]);
    assert_eq!(
        plan_line_extend(&sketch, lines[0], [-1.0, 0.0, 6.0], 1e-3),
        Some(SpatialLineExtendOutcome::NoBoundary)
    );
    let updated = sketch
        .extend_line(lines[0], [-1.0, 0.0, 6.0], 1e-3, || {
            let allocated = id(next);
            next += 1;
            Ok(allocated)
        })
        .expect("extend call succeeded");
    assert!(updated.is_none());
}
