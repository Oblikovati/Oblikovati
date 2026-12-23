// SPDX-License-Identifier: GPL-2.0-only
use crate::tests::model_compat::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchLine, SpatialSketchPerpendicularConstraint, SpatialSketchPoint,
        align_segment_perpendicular_to_line,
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

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[test]
fn align_segment_perpendicular_preserves_length_midpoint_and_orthogonality() {
    let ref_a = [-5.0, -2.0, 8.0];
    let ref_b = [-2.0, -2.0, 8.0];
    let mov_a = [2.0, -2.0, 8.0];
    let mov_b = [4.0, 1.0, 9.0];
    let orig_len = dist3(mov_a, mov_b);
    let orig_mid = [
        (mov_a[0] + mov_b[0]) * 0.5,
        (mov_a[1] + mov_b[1]) * 0.5,
        (mov_a[2] + mov_b[2]) * 0.5,
    ];
    let (new_a, new_b) = align_segment_perpendicular_to_line(mov_a, mov_b, ref_a, ref_b).unwrap();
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
    assert!(dot3(ref_dir, new_dir).abs() < 1e-9);
    // Endpoints actually moved because input was not already perpendicular.
    assert!(dist3(new_a, mov_a) > 0.1);
    assert!(dist3(new_b, mov_b) > 0.1);

    // Already-perpendicular input remains unchanged.
    let perp_a = [8.0, 4.0, 8.0];
    let perp_b = [8.0, 7.0, 8.0];
    let (same_a, same_b) =
        align_segment_perpendicular_to_line(perp_a, perp_b, ref_a, ref_b).unwrap();
    assert!(dist3(same_a, perp_a) < 1e-9);
    assert!(dist3(same_b, perp_b) < 1e-9);

    // Parallel input falls back to a deterministic orthogonal direction.
    let par_a = [0.0, 1.0, 0.0];
    let par_b = [3.0, 1.0, 0.0];
    let (orth_a, orth_b) = align_segment_perpendicular_to_line(par_a, par_b, ref_a, ref_b).unwrap();
    let orth_dir = [
        orth_b[0] - orth_a[0],
        orth_b[1] - orth_a[1],
        orth_b[2] - orth_a[2],
    ];
    assert!((dist3(orth_a, orth_b) - 3.0).abs() < 1e-9);
    assert!(dot3(ref_dir, orth_dir).abs() < 1e-9);

    // Degenerate reference or moved line is rejected.
    assert!(align_segment_perpendicular_to_line(mov_a, mov_b, ref_a, ref_a).is_err());
    assert!(align_segment_perpendicular_to_line(mov_a, mov_a, ref_a, ref_b).is_err());
}

#[test]
fn perpendicular_constraint_validates_and_round_trips() {
    let points = vec![
        pt(1, [-5.0, -2.0, 8.0]),
        pt(2, [-2.0, -2.0, 8.0]),
        pt(3, [2.0, -2.0, 8.0]),
        pt(4, [4.0, 1.0, 9.0]),
    ];
    let lines = vec![seg(10, 1, 2), seg(11, 3, 4)];
    let base = SpatialSketch::new(
        DocumentSketchId(1),
        Some("FreeLines".into()),
        points.clone(),
        lines,
    )
    .unwrap();
    let perpendicular = vec![SpatialSketchPerpendicularConstraint {
        id: SketchEntityId(30),
        first_line: SketchEntityId(10),
        second_line: SketchEntityId(11),
        hidden: false,
    }];
    let constrained = base
        .clone()
        .with_points_and_perpendicular_constraints(points.clone(), perpendicular.clone())
        .unwrap();
    assert_eq!(constrained.perpendicular_constraints(), &perpendicular);
    let restored = SpatialSketch::from_recipe(&constrained.recipe()).unwrap();
    assert!(constrained.same_recipe(&restored));

    // Reject zero ID, duplicate ID, self-perpendicular, and missing line.
    let invalid = [
        SpatialSketchPerpendicularConstraint {
            id: SketchEntityId(0),
            first_line: SketchEntityId(10),
            second_line: SketchEntityId(11),
            hidden: false,
        },
        SpatialSketchPerpendicularConstraint {
            id: SketchEntityId(10),
            first_line: SketchEntityId(10),
            second_line: SketchEntityId(11),
            hidden: false,
        },
        SpatialSketchPerpendicularConstraint {
            id: SketchEntityId(31),
            first_line: SketchEntityId(10),
            second_line: SketchEntityId(10),
            hidden: false,
        },
        SpatialSketchPerpendicularConstraint {
            id: SketchEntityId(32),
            first_line: SketchEntityId(10),
            second_line: SketchEntityId(99),
            hidden: false,
        },
    ];
    for bad in invalid {
        assert!(
            base.clone()
                .with_points_and_perpendicular_constraints(points.clone(), vec![bad])
                .is_err()
        );
    }
}
