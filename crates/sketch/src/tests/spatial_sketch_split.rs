// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for 3D spatial sketch line splitting (`spatial_sketch_split`).
use crate::tests::model_compat::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialLineSplitOutcome, SpatialSketch, SpatialSplitPlane, plan_line_split_with_planes,
        segment_plane_intersection_3d,
    },
};

fn id(n: u64) -> SketchEntityId {
    SketchEntityId(n)
}

fn make_sketch() -> SpatialSketch {
    SpatialSketch::new(
        DocumentSketchId(1),
        Some("3D Sketch1".into()),
        Vec::new(),
        Vec::new(),
    )
    .expect("valid empty sketch")
}

fn add_line(
    sketch: SpatialSketch,
    next: &mut u64,
    a: [f64; 3],
    b: [f64; 3],
    construction: bool,
) -> (SpatialSketch, SketchEntityId) {
    let mut alloc = || {
        let current = *next;
        *next += 1;
        id(current)
    };
    let p0 = alloc();
    let p1 = alloc();
    let line_id = alloc();
    let mut points = sketch.points().to_vec();
    points.push(
        crate::tests::model_compat::spatial_sketch::SpatialSketchPoint {
            id: p0,
            position: a,
        },
    );
    points.push(
        crate::tests::model_compat::spatial_sketch::SpatialSketchPoint {
            id: p1,
            position: b,
        },
    );
    let mut lines = sketch.lines().to_vec();
    lines.push(
        crate::tests::model_compat::spatial_sketch::SpatialSketchLine {
            id: line_id,
            endpoints: [p0, p1],
            construction,
        },
    );
    let updated = SpatialSketch::new(sketch.id(), sketch.name().map(str::to_owned), points, lines)
        .expect("valid sketch");
    (updated, line_id)
}

fn approx3(a: [f64; 3], b: [f64; 3]) -> bool {
    (a[0] - b[0]).abs() < 1e-4 && (a[1] - b[1]).abs() < 1e-4 && (a[2] - b[2]).abs() < 1e-4
}

#[test]
fn segment_plane_intersection_finds_interior_crossing() {
    let hit = segment_plane_intersection_3d(
        [-5.0, 2.0, 1.0],
        [5.0, 2.0, 1.0],
        [1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
    )
    .expect("expected plane crossing");
    assert!((hit.0 - 0.6).abs() < 1e-6);
    assert!(approx3(hit.1, [1.0, 2.0, 1.0]));
    // Parallel segment does not intersect.
    assert!(
        segment_plane_intersection_3d(
            [0.0, 0.0, 1.0],
            [0.0, 5.0, 1.0],
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
        )
        .is_none()
    );
}

#[test]
fn split_line_at_intersecting_sketch_curve_creates_two_segments() {
    let mut next = 1;
    let (sketch, horizontal) = add_line(
        make_sketch(),
        &mut next,
        [-5.0, 0.0, 3.0],
        [5.0, 0.0, 3.0],
        false,
    );
    let (sketch, _vertical) = add_line(sketch, &mut next, [1.0, -4.0, 3.0], [1.0, 4.0, 3.0], false);

    let outcome =
        plan_line_split_with_planes(&sketch, horizontal, [0.5, 0.0, 3.0], &[], 1e-3).unwrap();
    match outcome {
        SpatialLineSplitOutcome::SplitAt { point, t } => {
            assert!(approx3(point, [1.0, 0.0, 3.0]));
            assert!((t - 0.6).abs() < 1e-5);
        }
        other => panic!("expected SplitAt, got {other:?}"),
    }

    let updated = sketch
        .split_line(horizontal, [0.5, 0.0, 3.0], 1e-3, || {
            let current = next;
            next += 1;
            Ok(id(current))
        })
        .unwrap()
        .expect("expected split");
    assert_eq!(updated.lines().len(), 3);
    let endpoints: Vec<([f64; 3], [f64; 3])> = updated
        .lines()
        .iter()
        .filter_map(|l| updated.line_endpoints(l))
        .collect();
    assert!(
        endpoints
            .iter()
            .any(|&(a, b)| approx3(a, [-5.0, 0.0, 3.0]) && approx3(b, [1.0, 0.0, 3.0]))
    );
    assert!(
        endpoints
            .iter()
            .any(|&(a, b)| approx3(a, [1.0, 0.0, 3.0]) && approx3(b, [5.0, 0.0, 3.0]))
    );
}

#[test]
fn split_line_at_work_plane_preserves_construction_flag() {
    let mut next = 1;
    let (sketch, line_id) = add_line(
        make_sketch(),
        &mut next,
        [-4.0, 1.0, 2.0],
        [6.0, 1.0, 2.0],
        true,
    );
    let yz_plane = SpatialSplitPlane {
        origin: [0.0, 0.0, 0.0],
        normal: [1.0, 0.0, 0.0],
    };
    let updated = sketch
        .split_line_with_planes(line_id, [0.2, 1.0, 2.0], &[yz_plane], 1e-3, || {
            let current = next;
            next += 1;
            Ok(id(current))
        })
        .unwrap()
        .expect("expected split at YZ plane");
    assert_eq!(updated.lines().len(), 2);
    assert!(updated.lines().iter().all(|l| l.construction));
}

#[test]
fn split_line_selects_intersection_nearest_to_pick_point() {
    let mut next = 1;
    let (sketch, line_id) = add_line(
        make_sketch(),
        &mut next,
        [0.0, 0.0, 0.0],
        [10.0, 0.0, 0.0],
        false,
    );
    let planes = [
        SpatialSplitPlane {
            origin: [2.0, 0.0, 0.0],
            normal: [1.0, 0.0, 0.0],
        },
        SpatialSplitPlane {
            origin: [8.0, 0.0, 0.0],
            normal: [1.0, 0.0, 0.0],
        },
    ];
    let near_eight =
        plan_line_split_with_planes(&sketch, line_id, [7.5, 0.0, 0.0], &planes, 1e-3).unwrap();
    assert!(matches!(
        near_eight,
        SpatialLineSplitOutcome::SplitAt { point, .. } if approx3(point, [8.0, 0.0, 0.0])
    ));
    let near_two =
        plan_line_split_with_planes(&sketch, line_id, [2.5, 0.0, 0.0], &planes, 1e-3).unwrap();
    assert!(matches!(
        near_two,
        SpatialLineSplitOutcome::SplitAt { point, .. } if approx3(point, [2.0, 0.0, 0.0])
    ));
}

#[test]
fn split_line_without_intersection_returns_none() {
    let mut next = 1;
    let (sketch, line_id) = add_line(
        make_sketch(),
        &mut next,
        [0.0, 0.0, 0.0],
        [5.0, 0.0, 0.0],
        false,
    );
    assert_eq!(
        plan_line_split_with_planes(&sketch, line_id, [2.5, 0.0, 0.0], &[], 1e-3),
        Some(SpatialLineSplitOutcome::NoIntersection)
    );
    let res = sketch
        .split_line(line_id, [2.5, 0.0, 0.0], 1e-3, || {
            let current = next;
            next += 1;
            Ok(id(current))
        })
        .unwrap();
    assert!(res.is_none());
}
