// SPDX-License-Identifier: GPL-2.0-only
use crate::tests::model_compat::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchControlVertexSpline, SpatialSketchLine, SpatialSketchPoint,
        SpatialSketchTangentConstraint, align_line_tangent_to_spline_endpoint,
        align_spline_cv_tangent_to_line, spline_endpoint_tangent,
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

fn spline(id: u64, verts: &[u64]) -> SpatialSketchControlVertexSpline {
    SpatialSketchControlVertexSpline {
        id: SketchEntityId(id),
        control_vertices: verts.iter().map(|&v| SketchEntityId(v)).collect(),
        construction: false,
        polygon_visible: true,
        kind: Default::default(),
    }
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[test]
fn spline_endpoint_tangent_and_line_alignment_preserve_connection_and_length() {
    let cvs = [[-5.0, 0.0, 0.0], [-4.0, 1.5, 0.5], [-3.0, 0.0, 0.0]];
    let end_tan = spline_endpoint_tangent(&cvs, true).unwrap();
    let start_tan = spline_endpoint_tangent(&cvs, false).unwrap();
    assert!((dot3(end_tan, end_tan) - 1.0).abs() < 1e-9);
    assert!((dot3(start_tan, start_tan) - 1.0).abs() < 1e-9);
    assert!(end_tan[0] > 0.0 && end_tan[1] < 0.0 && end_tan[2] < 0.0);

    let shared = [-3.0, 0.0, 0.0];
    let free_end = [-1.0, -1.0, 0.5];
    let orig_len = dist3(shared, free_end);
    let new_end = align_line_tangent_to_spline_endpoint(shared, free_end, end_tan).unwrap();
    assert!((dist3(shared, new_end) - orig_len).abs() < 1e-9);
    assert!(dist3(new_end, free_end) > 0.5);
    let new_dir = [
        (new_end[0] - shared[0]) / orig_len,
        (new_end[1] - shared[1]) / orig_len,
        (new_end[2] - shared[2]) / orig_len,
    ];
    assert!((dot3(new_dir, end_tan).abs() - 1.0).abs() < 1e-9);

    // Fixed-line fallback aligns adjacent spline CV along the line direction.
    let cv_moved = align_spline_cv_tangent_to_line(shared, cvs[1], [2.0, -1.0, 0.5]).unwrap();
    assert!((dist3(shared, cv_moved) - dist3(shared, cvs[1])).abs() < 1e-9);
}

#[test]
fn tangent_alignment_rejects_degenerate_and_nonfinite_inputs() {
    assert!(spline_endpoint_tangent(&[[0.0, 0.0, 0.0]], true).is_err());
    assert!(spline_endpoint_tangent(&[[0.0, 0.0, 0.0], [0.0, 0.0, 0.0]], true).is_err());
    assert!(
        align_line_tangent_to_spline_endpoint([0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 0.0, 0.0])
            .is_err()
    );
    assert!(
        align_line_tangent_to_spline_endpoint([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 0.0])
            .is_err()
    );
    assert!(
        align_line_tangent_to_spline_endpoint(
            [f64::NAN, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0]
        )
        .is_err()
    );
}

#[test]
fn tangent_constraints_validate_and_round_trip() {
    let pts = vec![
        pt(1, [-5.0, 0.0, 0.0]),
        pt(2, [-4.0, 1.5, 0.5]),
        pt(3, [-3.0, 0.0, 0.0]),
        pt(4, [-1.0, -1.0, 0.5]),
    ];
    let sp = spline(10, &[1, 2, 3]);
    let ln = seg(11, 3, 4);
    let sketch = SpatialSketch::with_complete_spatial_geometry(
        DocumentSketchId(1),
        Some("3D Sketch1".into()),
        pts.clone(),
        vec![ln],
        vec![],
        vec![sp],
        vec![],
        vec![],
        vec![],
        vec![],
        vec![],
        vec![],
        true,
    )
    .unwrap();
    let rel = SpatialSketchTangentConstraint {
        id: SketchEntityId(20),
        spline: SketchEntityId(10),
        connected_curve: SketchEntityId(11),
        hidden: false,
    };
    let with_rel = sketch
        .clone()
        .with_points_and_tangent_constraints(pts.clone(), vec![rel])
        .unwrap();
    assert_eq!(with_rel.tangent_constraints(), &[rel]);
    let restored = SpatialSketch::from_recipe(&with_rel.recipe()).unwrap();
    assert!(with_rel.same_recipe(&restored));

    // Reject zero id, duplicate id, non-spline primary, missing curve, and self-tangent.
    let bad_cases = [
        SpatialSketchTangentConstraint {
            id: SketchEntityId(0),
            spline: SketchEntityId(10),
            connected_curve: SketchEntityId(11),
            hidden: false,
        },
        SpatialSketchTangentConstraint {
            id: SketchEntityId(10),
            spline: SketchEntityId(10),
            connected_curve: SketchEntityId(11),
            hidden: false,
        },
        SpatialSketchTangentConstraint {
            id: SketchEntityId(21),
            spline: SketchEntityId(11),
            connected_curve: SketchEntityId(10),
            hidden: false,
        },
        SpatialSketchTangentConstraint {
            id: SketchEntityId(22),
            spline: SketchEntityId(10),
            connected_curve: SketchEntityId(99),
            hidden: false,
        },
        SpatialSketchTangentConstraint {
            id: SketchEntityId(23),
            spline: SketchEntityId(10),
            connected_curve: SketchEntityId(10),
            hidden: false,
        },
    ];
    for bad in bad_cases {
        assert!(
            sketch
                .clone()
                .with_points_and_tangent_constraints(pts.clone(), vec![bad])
                .is_err(),
            "expected invalid tangent constraint {bad:?} to be rejected"
        );
    }
}
