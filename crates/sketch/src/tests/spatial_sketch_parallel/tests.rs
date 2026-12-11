// SPDX-License-Identifier: GPL-2.0-only
use crate::tests::model_compat::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchLine, SpatialSketchParallelConstraint, SpatialSketchPoint,
        align_segment_parallel_to_line,
    },
};

fn pt(id: u64, position: [f64; 3]) -> SpatialSketchPoint {
    SpatialSketchPoint {
        id: SketchEntityId(id),
        position,
    }
}

fn seg(id: u64, a: u64, b: u64) -> SpatialSketchLine {
    SpatialSketchLine {
        id: SketchEntityId(id),
        endpoints: [SketchEntityId(a), SketchEntityId(b)],
        construction: false,
    }
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn cross_norm(a: [f64; 3], b: [f64; 3]) -> f64 {
    let cx = a[1] * b[2] - a[2] * b[1];
    let cy = a[2] * b[0] - a[0] * b[2];
    let cz = a[0] * b[1] - a[1] * b[0];
    (cx * cx + cy * cy + cz * cz).sqrt()
}

#[test]
fn align_segment_parallel_preserves_length_midpoint_and_orientation() {
    let ref_a = [0.0, 0.0, 0.0];
    let ref_b = [1.0, 2.0, 3.0];
    let mov_a = [3.0, 0.0, 0.0];
    let mov_b = [4.5, 0.5, 1.0];
    let orig_len = dist3(mov_a, mov_b);
    let orig_mid = [
        (mov_a[0] + mov_b[0]) * 0.5,
        (mov_a[1] + mov_b[1]) * 0.5,
        (mov_a[2] + mov_b[2]) * 0.5,
    ];
    let (new_a, new_b) = align_segment_parallel_to_line(mov_a, mov_b, ref_a, ref_b).unwrap();
    let new_mid = [
        (new_a[0] + new_b[0]) * 0.5,
        (new_a[1] + new_b[1]) * 0.5,
        (new_a[2] + new_b[2]) * 0.5,
    ];
    assert!((dist3(new_a, new_b) - orig_len).abs() < 1e-9);
    assert!(dist3(new_mid, orig_mid) < 1e-9);
    let ref_dir = [
        ref_b[0] - ref_a[0],
        ref_b[1] - ref_a[1],
        ref_b[2] - ref_a[2],
    ];
    let new_dir = [
        new_b[0] - new_a[0],
        new_b[1] - new_a[1],
        new_b[2] - new_a[2],
    ];
    assert!(cross_norm(ref_dir, new_dir) < 1e-9);
    let dot = ref_dir[0] * new_dir[0] + ref_dir[1] * new_dir[1] + ref_dir[2] * new_dir[2];
    assert!(dot > 0.0, "expected closest orientation preserved");

    // Reversed input preserves reversed orientation.
    let (rev_a, rev_b) = align_segment_parallel_to_line(mov_b, mov_a, ref_a, ref_b).unwrap();
    let rev_dir = [
        rev_b[0] - rev_a[0],
        rev_b[1] - rev_a[1],
        rev_b[2] - rev_a[2],
    ];
    let rev_dot = ref_dir[0] * rev_dir[0] + ref_dir[1] * rev_dir[1] + ref_dir[2] * rev_dir[2];
    assert!(rev_dot < 0.0);

    // Degenerate reference or moved line is rejected.
    assert!(align_segment_parallel_to_line(mov_a, mov_b, ref_a, ref_a).is_err());
    assert!(align_segment_parallel_to_line(mov_a, mov_a, ref_a, ref_b).is_err());
}

#[test]
fn parallel_constraint_validates_and_round_trips() {
    let points = vec![
        pt(1, [0.0, 0.0, 0.0]),
        pt(2, [1.0, 2.0, 3.0]),
        pt(3, [3.0, 0.0, 0.0]),
        pt(4, [4.5, 0.5, 1.0]),
    ];
    let lines = vec![seg(10, 1, 2), seg(11, 3, 4)];
    let base = SpatialSketch::new(
        DocumentSketchId(1),
        Some("3D Sketch1".into()),
        points.clone(),
        lines,
    )
    .unwrap();
    let parallel = vec![SpatialSketchParallelConstraint {
        id: SketchEntityId(30),
        first_line: SketchEntityId(10),
        second_line: SketchEntityId(11),
        hidden: false,
    }];
    let constrained = base
        .clone()
        .with_points_and_parallel_constraints(points.clone(), parallel.clone())
        .unwrap();
    assert_eq!(constrained.parallel_constraints(), &parallel);
    let restored = SpatialSketch::from_recipe(&constrained.recipe()).unwrap();
    assert!(constrained.same_recipe(&restored));

    // Reject zero ID, duplicate ID, self-parallel, and missing line.
    let invalid = [
        SpatialSketchParallelConstraint {
            id: SketchEntityId(0),
            first_line: SketchEntityId(10),
            second_line: SketchEntityId(11),
            hidden: false,
        },
        SpatialSketchParallelConstraint {
            id: SketchEntityId(10),
            first_line: SketchEntityId(10),
            second_line: SketchEntityId(11),
            hidden: false,
        },
        SpatialSketchParallelConstraint {
            id: SketchEntityId(31),
            first_line: SketchEntityId(10),
            second_line: SketchEntityId(10),
            hidden: false,
        },
        SpatialSketchParallelConstraint {
            id: SketchEntityId(32),
            first_line: SketchEntityId(10),
            second_line: SketchEntityId(99),
            hidden: false,
        },
    ];
    for bad in invalid {
        assert!(
            base.clone()
                .with_points_and_parallel_constraints(points.clone(), vec![bad])
                .is_err()
        );
    }
}

#[test]
fn align_segment_parallel_to_axis_aligns_diagonal_to_x_and_planes() {
    use crate::tests::model_compat::spatial_sketch::{
        SpatialAxis, SpatialSketchAxisConstraint, align_segment_parallel_to_axis,
    };
    let a = [0.0, 0.0, 0.0];
    let b = [1.0, 2.0, 3.0];
    let orig_len = (1.0_f64 + 4.0 + 9.0).sqrt();
    let (nx, bx) = align_segment_parallel_to_axis(a, b, SpatialAxis::X).unwrap();
    assert!((nx[1] - 1.0).abs() < 1e-9 && (bx[1] - 1.0).abs() < 1e-9);
    assert!((nx[2] - 1.5).abs() < 1e-9 && (bx[2] - 1.5).abs() < 1e-9);
    assert!(((bx[0] - nx[0]) - orig_len).abs() < 1e-9);

    let (ny, by) = align_segment_parallel_to_axis(a, b, SpatialAxis::Y).unwrap();
    assert!((ny[0] - 0.5).abs() < 1e-9 && (by[0] - 0.5).abs() < 1e-9);
    assert!((ny[2] - 1.5).abs() < 1e-9 && (by[2] - 1.5).abs() < 1e-9);
    assert!(((by[1] - ny[1]) - orig_len).abs() < 1e-9);

    let (nz, bz) = align_segment_parallel_to_axis(a, b, SpatialAxis::Z).unwrap();
    assert!((nz[0] - 0.5).abs() < 1e-9 && (bz[0] - 0.5).abs() < 1e-9);
    assert!((nz[1] - 1.0).abs() < 1e-9 && (bz[1] - 1.0).abs() < 1e-9);
    assert!(((bz[2] - nz[2]) - orig_len).abs() < 1e-9);

    let (nxy, bxy) = align_segment_parallel_to_axis(a, b, SpatialAxis::Xy).unwrap();
    assert!((nxy[2] - 1.5).abs() < 1e-9 && (bxy[2] - 1.5).abs() < 1e-9);
    assert!((dist3(nxy, bxy) - orig_len).abs() < 1e-9);
    let (nxy_fb, bxy_fb) =
        align_segment_parallel_to_axis([0.0, 0.0, 0.0], [0.0, 0.0, 2.0], SpatialAxis::Xy).unwrap();
    assert!((nxy_fb[2] - 1.0).abs() < 1e-9 && (bxy_fb[2] - 1.0).abs() < 1e-9);
    assert!((dist3(nxy_fb, bxy_fb) - 2.0).abs() < 1e-9);
    assert!(align_segment_parallel_to_axis(a, a, SpatialAxis::Xy).is_err());
    let (nxz, bxz) = align_segment_parallel_to_axis(a, b, SpatialAxis::Xz).unwrap();
    assert!((nxz[1] - 1.0).abs() < 1e-9 && (bxz[1] - 1.0).abs() < 1e-9);
    assert!((dist3(nxz, bxz) - orig_len).abs() < 1e-9);
    let (nxz_fb, bxz_fb) =
        align_segment_parallel_to_axis([0.0, 0.0, 0.0], [0.0, 2.0, 0.0], SpatialAxis::Xz).unwrap();
    assert!((nxz_fb[1] - 1.0).abs() < 1e-9 && (bxz_fb[1] - 1.0).abs() < 1e-9);
    assert!((dist3(nxz_fb, bxz_fb) - 2.0).abs() < 1e-9);
    assert!(align_segment_parallel_to_axis(a, a, SpatialAxis::Xz).is_err());
    let (nyz, byz) = align_segment_parallel_to_axis(a, b, SpatialAxis::Yz).unwrap();
    assert!((nyz[0] - 0.5).abs() < 1e-9 && (byz[0] - 0.5).abs() < 1e-9);
    assert!((dist3(nyz, byz) - orig_len).abs() < 1e-9);
    let (nyz_fb, byz_fb) =
        align_segment_parallel_to_axis([0.0, 0.0, 0.0], [2.0, 0.0, 0.0], SpatialAxis::Yz).unwrap();
    assert!((nyz_fb[0] - 1.0).abs() < 1e-9 && (byz_fb[0] - 1.0).abs() < 1e-9);
    assert!((dist3(nyz_fb, byz_fb) - 2.0).abs() < 1e-9);
    assert!(align_segment_parallel_to_axis(a, a, SpatialAxis::Yz).is_err());
    assert!(align_segment_parallel_to_axis(a, a, SpatialAxis::X).is_err());
    assert!(align_segment_parallel_to_axis(a, a, SpatialAxis::Y).is_err());
    assert!(align_segment_parallel_to_axis(a, a, SpatialAxis::Z).is_err());

    let points = vec![
        SpatialSketchPoint {
            id: SketchEntityId(1),
            position: nx,
        },
        SpatialSketchPoint {
            id: SketchEntityId(2),
            position: bx,
        },
    ];
    let lines = vec![SpatialSketchLine {
        id: SketchEntityId(10),
        endpoints: [SketchEntityId(1), SketchEntityId(2)],
        construction: false,
    }];
    let base = SpatialSketch::new(
        DocumentSketchId(1),
        Some("3D Sketch1".into()),
        points.clone(),
        lines,
    )
    .unwrap();
    let axis = vec![SpatialSketchAxisConstraint {
        id: SketchEntityId(20),
        line: SketchEntityId(10),
        axis: SpatialAxis::X,
        hidden: false,
    }];
    let updated = base
        .with_points_and_axis_constraints(points, axis.clone())
        .unwrap();
    assert_eq!(updated.axis_constraints(), &axis);
}
