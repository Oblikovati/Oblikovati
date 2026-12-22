// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for 3D spatial sketch line trimming (`spatial_sketch_trim.rs`).
use crate::tests::model_compat::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialLineTrimOutcome, SpatialSketch, SpatialSketchLine, SpatialSketchPoint,
        plan_line_trim, segment_segment_intersection_3d,
    },
};

fn pt(id: u64, position: [f64; 3]) -> SpatialSketchPoint {
    SpatialSketchPoint {
        id: SketchEntityId(id),
        position,
    }
}

fn line(id: u64, a: u64, b: u64) -> SpatialSketchLine {
    SpatialSketchLine {
        id: SketchEntityId(id),
        endpoints: [SketchEntityId(a), SketchEntityId(b)],
        construction: false,
    }
}

fn crossing_sketch() -> SpatialSketch {
    SpatialSketch::new(
        DocumentSketchId(1),
        Some("TrimCrossing".into()),
        vec![
            pt(1, [-5.0, 0.0, 3.0]),
            pt(2, [5.0, 0.0, 3.0]),
            pt(3, [0.0, -4.0, 3.0]),
            pt(4, [0.0, 4.0, 3.0]),
        ],
        vec![line(10, 1, 2), line(11, 3, 4)],
    )
    .unwrap()
}

#[test]
fn segment_intersection_finds_coplanar_crossing_and_rejects_skew() {
    let hit = segment_segment_intersection_3d(
        [-5.0, 0.0, 3.0],
        [5.0, 0.0, 3.0],
        [0.0, -4.0, 3.0],
        [0.0, 4.0, 3.0],
        1e-3,
    )
    .expect("expected crossing");
    assert!((hit.0 - 0.5).abs() < 1e-9);
    assert!((hit.1 - 0.5).abs() < 1e-9);
    assert!((hit.2[0]).abs() < 1e-9);
    assert!((hit.2[1]).abs() < 1e-9);
    assert!((hit.2[2] - 3.0).abs() < 1e-9);

    let skew = segment_segment_intersection_3d(
        [-5.0, 0.0, 3.0],
        [5.0, 0.0, 3.0],
        [0.0, -4.0, 4.0],
        [0.0, 4.0, 4.0],
        1e-3,
    );
    assert!(skew.is_none(), "skew lines must not intersect");
}

#[test]
fn trim_left_branch_shortens_horizontal_segment_and_prunes_orphan_endpoint() {
    let sketch = crossing_sketch();
    let mut next_id = 100u64;
    let trimmed = sketch
        .trim_line(SketchEntityId(10), [-2.5, 0.0, 3.0], 1e-3, || {
            next_id += 1;
            Ok(SketchEntityId(next_id))
        })
        .unwrap()
        .expect("expected trimmed sketch");

    assert_eq!(trimmed.lines().len(), 2);
    let horiz = trimmed.line(SketchEntityId(10)).unwrap();
    let (a, b) = trimmed.line_endpoints(horiz).unwrap();
    assert!((a[0]).abs() < 1e-6 && (a[1]).abs() < 1e-6 && (a[2] - 3.0).abs() < 1e-6);
    assert!((b[0] - 5.0).abs() < 1e-6 && (b[1]).abs() < 1e-6 && (b[2] - 3.0).abs() < 1e-6);

    let vert = trimmed.line(SketchEntityId(11)).unwrap();
    let (va, vb) = trimmed.line_endpoints(vert).unwrap();
    assert_eq!(va, [0.0, -4.0, 3.0]);
    assert_eq!(vb, [0.0, 4.0, 3.0]);
    assert!(
        trimmed.point(SketchEntityId(1)).is_none(),
        "orphaned left endpoint should be pruned"
    );
}

#[test]
fn trim_right_branch_shortens_end_and_middle_branch_splits_line() {
    let sketch = SpatialSketch::new(
        DocumentSketchId(2),
        Some("DoubleCrossing".into()),
        vec![
            pt(1, [-6.0, 0.0, 0.0]),
            pt(2, [6.0, 0.0, 0.0]),
            pt(3, [-2.0, -3.0, 0.0]),
            pt(4, [-2.0, 3.0, 0.0]),
            pt(5, [2.0, -3.0, 0.0]),
            pt(6, [2.0, 3.0, 0.0]),
        ],
        vec![line(10, 1, 2), line(11, 3, 4), line(12, 5, 6)],
    )
    .unwrap();

    let right = plan_line_trim(&sketch, SketchEntityId(10), [4.0, 0.0, 0.0], 1e-3).unwrap();
    assert_eq!(
        right,
        SpatialLineTrimOutcome::ShortenedEnd {
            intersection: [2.0, 0.0, 0.0]
        }
    );

    let mut next_id = 200u64;
    let split = sketch
        .trim_line(SketchEntityId(10), [0.0, 0.0, 0.0], 1e-3, || {
            next_id += 1;
            Ok(SketchEntityId(next_id))
        })
        .unwrap()
        .expect("expected split sketch");
    assert_eq!(split.lines().len(), 4);
}

#[test]
fn trim_without_crossings_returns_none() {
    let sketch = SpatialSketch::new(
        DocumentSketchId(3),
        Some("Single".into()),
        vec![pt(1, [0.0, 0.0, 0.0]), pt(2, [5.0, 0.0, 0.0])],
        vec![line(10, 1, 2)],
    )
    .unwrap();
    let result = sketch
        .trim_line(SketchEntityId(10), [2.0, 0.0, 0.0], 1e-3, || {
            Ok(SketchEntityId(99))
        })
        .unwrap();
    assert!(result.is_none());
}
