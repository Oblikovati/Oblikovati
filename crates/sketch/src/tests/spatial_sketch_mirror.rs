// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for 3D spatial sketch Mirror geometry.
use crate::tests::model_compat::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialMirrorPlane, SpatialSketch, SpatialSketchLine, SpatialSketchPoint,
        mirror_point_across_plane,
    },
};

fn approx3(a: [f64; 3], b: [f64; 3]) {
    for i in 0..3 {
        assert!(
            (a[i] - b[i]).abs() < 1e-6,
            "axis {i} mismatch: got {}, expected {}",
            a[i],
            b[i]
        );
    }
}

fn free_lines_sketch() -> (SpatialSketch, SketchEntityId, SketchEntityId) {
    let points = vec![
        SpatialSketchPoint {
            id: SketchEntityId(1),
            position: [-5.0, -2.0, 8.0],
        },
        SpatialSketchPoint {
            id: SketchEntityId(2),
            position: [-2.0, -2.0, 8.0],
        },
        SpatialSketchPoint {
            id: SketchEntityId(3),
            position: [2.0, -2.0, 8.0],
        },
        SpatialSketchPoint {
            id: SketchEntityId(4),
            position: [4.0, 1.0, 9.0],
        },
    ];
    let l1 = SketchEntityId(10);
    let l2 = SketchEntityId(11);
    let lines = vec![
        SpatialSketchLine {
            id: l1,
            endpoints: [SketchEntityId(1), SketchEntityId(2)],
            construction: false,
        },
        SpatialSketchLine {
            id: l2,
            endpoints: [SketchEntityId(3), SketchEntityId(4)],
            construction: false,
        },
    ];
    let sketch =
        SpatialSketch::new(DocumentSketchId(1), Some("FreeLines".into()), points, lines).unwrap();
    (sketch, l1, l2)
}

#[test]
fn mirror_point_across_origin_planes() {
    let p = [-5.0, -2.0, 8.0];
    approx3(
        mirror_point_across_plane(p, SpatialMirrorPlane::yz()).unwrap(),
        [5.0, -2.0, 8.0],
    );
    approx3(
        mirror_point_across_plane(p, SpatialMirrorPlane::xz()).unwrap(),
        [-5.0, 2.0, 8.0],
    );
    approx3(
        mirror_point_across_plane(p, SpatialMirrorPlane::xy()).unwrap(),
        [-5.0, -2.0, -8.0],
    );
}

#[test]
fn mirror_single_line_across_yz_xz_xy() {
    let (sketch, l1, _) = free_lines_sketch();
    let mut next_id = 100u64;
    let mut alloc = || {
        next_id += 1;
        Ok(SketchEntityId(next_id))
    };
    let (yz_sketch, created) = sketch
        .mirror_lines(&[l1], SpatialMirrorPlane::yz(), &mut alloc)
        .unwrap()
        .unwrap();
    assert_eq!(yz_sketch.lines().len(), 3);
    assert_eq!(created.len(), 1);
    let (a, b) = yz_sketch
        .line_endpoints(yz_sketch.line(created[0]).unwrap())
        .unwrap();
    approx3(a, [5.0, -2.0, 8.0]);
    approx3(b, [2.0, -2.0, 8.0]);

    let (xz_sketch, created_xz) = sketch
        .mirror_lines(&[l1], SpatialMirrorPlane::xz(), &mut alloc)
        .unwrap()
        .unwrap();
    assert_eq!(xz_sketch.lines().len(), 3);
    let (xa, xb) = xz_sketch
        .line_endpoints(xz_sketch.line(created_xz[0]).unwrap())
        .unwrap();
    approx3(xa, [-5.0, 2.0, 8.0]);
    approx3(xb, [-2.0, 2.0, 8.0]);

    let (xy_sketch, created_xy) = sketch
        .mirror_lines(&[l1], SpatialMirrorPlane::xy(), &mut alloc)
        .unwrap()
        .unwrap();
    assert_eq!(xy_sketch.lines().len(), 3);
    let (za, zb) = xy_sketch
        .line_endpoints(xy_sketch.line(created_xy[0]).unwrap())
        .unwrap();
    approx3(za, [-5.0, -2.0, -8.0]);
    approx3(zb, [-2.0, -2.0, -8.0]);
}

#[test]
fn mirror_multiple_lines_creates_all_copies() {
    let (sketch, l1, l2) = free_lines_sketch();
    let mut next_id = 200u64;
    let (updated, created) = sketch
        .mirror_lines(&[l1, l2, l1], SpatialMirrorPlane::yz(), || {
            next_id += 1;
            Ok(SketchEntityId(next_id))
        })
        .unwrap()
        .unwrap();
    assert_eq!(updated.lines().len(), 4);
    assert_eq!(created.len(), 2);
    let (a1, b1) = updated
        .line_endpoints(updated.line(created[0]).unwrap())
        .unwrap();
    approx3(a1, [5.0, -2.0, 8.0]);
    approx3(b1, [2.0, -2.0, 8.0]);
    let (a2, b2) = updated
        .line_endpoints(updated.line(created[1]).unwrap())
        .unwrap();
    approx3(a2, [-2.0, -2.0, 8.0]);
    approx3(b2, [-4.0, 1.0, 9.0]);
}

#[test]
fn mirror_empty_or_degenerate_plane_returns_none() {
    let (sketch, l1, _) = free_lines_sketch();
    let mut next_id = 300u64;
    let empty = sketch
        .mirror_lines(&[], SpatialMirrorPlane::yz(), || {
            next_id += 1;
            Ok(SketchEntityId(next_id))
        })
        .unwrap();
    assert!(empty.is_none());

    let degenerate = sketch
        .mirror_lines(
            &[l1],
            SpatialMirrorPlane {
                origin: [0.0, 0.0, 0.0],
                normal: [0.0, 0.0, 0.0],
            },
            || {
                next_id += 1;
                Ok(SketchEntityId(next_id))
            },
        )
        .unwrap();
    assert!(degenerate.is_none());
}
