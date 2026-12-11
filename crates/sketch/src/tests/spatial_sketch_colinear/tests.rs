// SPDX-License-Identifier: GPL-2.0-only
use crate::tests::model_compat::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchColinearConstraint, SpatialSketchLine, SpatialSketchPoint,
        align_segment_colinear_to_line,
    },
};

fn pt(id: u64, position: [f64; 3]) -> SpatialSketchPoint {
    SpatialSketchPoint {
        id: SketchEntityId(id),
        position,
    }
}

fn ln(id: u64, a: u64, b: u64) -> SpatialSketchLine {
    SpatialSketchLine {
        id: SketchEntityId(id),
        endpoints: [SketchEntityId(a), SketchEntityId(b)],
        construction: false,
    }
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

#[test]
fn colinear_alignment_snaps_offset_parallel_and_angled_segments_onto_supporting_line() {
    // Two offset parallel segments: (0,0,0)->(3,0,0) and (3,2,0)->(6,2,0)
    // Aligning the second onto the first yields a connected straight chain (0,0,0)->(3,0,0)->(6,0,0).
    let (na, nb) = align_segment_colinear_to_line(
        [3.0, 2.0, 0.0],
        [6.0, 2.0, 0.0],
        [0.0, 0.0, 0.0],
        [3.0, 0.0, 0.0],
    )
    .unwrap();
    assert!(dist3(na, [3.0, 0.0, 0.0]) < 1e-12);
    assert!(dist3(nb, [6.0, 0.0, 0.0]) < 1e-12);

    // Perpendicular segment preserves its length on the reference supporting line.
    let (pa, pb) = align_segment_colinear_to_line(
        [4.0, 1.0, 0.0],
        [4.0, 5.0, 0.0],
        [0.0, 0.0, 0.0],
        [2.0, 0.0, 0.0],
    )
    .unwrap();
    assert!((dist3(pa, pb) - 4.0).abs() < 1e-12);
    assert!(pa[1].abs() < 1e-12 && pa[2].abs() < 1e-12);
    assert!(pb[1].abs() < 1e-12 && pb[2].abs() < 1e-12);

    // Degenerate reference or moved line is rejected.
    assert!(
        align_segment_colinear_to_line(
            [1.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
        )
        .is_err()
    );
    assert!(
        align_segment_colinear_to_line(
            [1.0, 1.0, 1.0],
            [1.0, 1.0, 1.0],
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
        )
        .is_err()
    );
}

#[test]
fn colinear_constraints_validate_and_round_trip() {
    let points = vec![
        pt(1, [0.0, 0.0, 0.0]),
        pt(2, [3.0, 0.0, 0.0]),
        pt(3, [3.0, 0.0, 0.0]),
        pt(4, [6.0, 0.0, 0.0]),
    ];
    let lines = vec![ln(10, 1, 2), ln(11, 3, 4)];
    let colinear = vec![SpatialSketchColinearConstraint {
        id: SketchEntityId(20),
        first_line: SketchEntityId(10),
        second_line: SketchEntityId(11),
        hidden: false,
    }];
    let sketch = SpatialSketch::new(
        DocumentSketchId(1),
        Some("3D Sketch1".into()),
        points.clone(),
        lines,
    )
    .unwrap()
    .with_points_and_colinear_constraints(points.clone(), colinear.clone())
    .unwrap();
    assert_eq!(sketch.colinear_constraints(), colinear);

    let restored = SpatialSketch::from_recipe(&sketch.recipe()).unwrap();
    assert!(sketch.same_recipe(&restored));

    // Reject self-colinear constraint.
    let self_ref = sketch.clone().with_points_and_colinear_constraints(
        points.clone(),
        vec![SpatialSketchColinearConstraint {
            id: SketchEntityId(21),
            first_line: SketchEntityId(10),
            second_line: SketchEntityId(10),
            hidden: false,
        }],
    );
    assert!(self_ref.is_err());

    // Reject missing line reference.
    let missing = sketch.with_points_and_colinear_constraints(
        points,
        vec![SpatialSketchColinearConstraint {
            id: SketchEntityId(22),
            first_line: SketchEntityId(10),
            second_line: SketchEntityId(99),
            hidden: false,
        }],
    );
    assert!(missing.is_err());
}
