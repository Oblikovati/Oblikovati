// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for 3D Sketch Equal constraints, segment resizing, and arc resizing.
use crate::tests::model_compat::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchArc, SpatialSketchEqualConstraint, SpatialSketchLine,
        SpatialSketchPoint, resize_arc_to_radius, resize_segment_to_length,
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

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

#[test]
fn resize_segment_preserves_direction_and_chosen_anchor() {
    let (a, b) = resize_segment_to_length([1.0, -3.0, 0.0], [2.5, -3.0, 0.0], 4.0, false).unwrap();
    assert!(dist(a, [1.0, -3.0, 0.0]) < 1e-12);
    assert!(dist(b, [5.0, -3.0, 0.0]) < 1e-12);
    assert!((dist(a, b) - 4.0).abs() < 1e-12);

    // Anchor end (shared vertex at origin) for diagonal (-3, -2, 0) -> (0, 0, 0) resized to 2.0.
    let (da, db) = resize_segment_to_length([-3.0, -2.0, 0.0], [0.0, 0.0, 0.0], 2.0, true).unwrap();
    assert!(dist(db, [0.0, 0.0, 0.0]) < 1e-12);
    assert!((dist(da, db) - 2.0).abs() < 1e-12);
    assert!(da[0] < 0.0 && da[1] < 0.0);
}

#[test]
fn resize_segment_rejects_degenerate_inputs() {
    assert!(resize_segment_to_length([0.0; 3], [0.0; 3], 2.0, false).is_err());
    assert!(resize_segment_to_length([0.0; 3], [1.0, 0.0, 0.0], 0.0, false).is_err());
    assert!(resize_segment_to_length([0.0; 3], [1.0, 0.0, 0.0], f64::NAN, false).is_err());
}

#[test]
fn resize_arc_scales_radius_around_center_and_updates_endpoints() {
    let (arc, center) = SpatialSketchArc::from_three_points(
        SketchEntityId(10),
        SketchEntityId(1),
        SketchEntityId(2),
        SketchEntityId(3),
        [5.0, -1.0, 0.0],
        [6.0, -1.0, 0.0],
        [5.5, 0.0, 0.0],
    )
    .unwrap();
    assert!((arc.radius - 0.625).abs() < 1e-9);
    let (grown, new_start, new_end) =
        resize_arc_to_radius(arc, center, [5.0, -1.0, 0.0], 1.25).unwrap();
    assert!((grown.radius - 1.25).abs() < 1e-12);
    assert!((dist(center, new_start) - 1.25).abs() < 1e-9);
    assert!((dist(center, new_end) - 1.25).abs() < 1e-9);
    assert!((grown.sweep_radians - arc.sweep_radians).abs() < 1e-12);
}

#[test]
fn equal_constraint_round_trips_and_validates_entity_kinds() {
    let (arc1, c1) = SpatialSketchArc::from_three_points(
        SketchEntityId(20),
        SketchEntityId(5),
        SketchEntityId(6),
        SketchEntityId(7),
        [2.0, -1.0, 0.0],
        [4.0, -1.0, 0.0],
        [3.0, 1.0, 0.0],
    )
    .unwrap();
    let (arc2, c2) = SpatialSketchArc::from_three_points(
        SketchEntityId(21),
        SketchEntityId(8),
        SketchEntityId(9),
        SketchEntityId(10),
        [5.0, -1.0, 0.0],
        [6.0, -1.0, 0.0],
        [5.5, 0.0, 0.0],
    )
    .unwrap();
    let points = vec![
        pt(1, [-5.0, -3.0, 0.0]),
        pt(2, [-1.0, -3.0, 0.0]),
        pt(3, [1.0, -3.0, 0.0]),
        pt(4, [2.5, -3.0, 0.0]),
        pt(5, c1),
        pt(6, [2.0, -1.0, 0.0]),
        pt(7, [4.0, -1.0, 0.0]),
        pt(8, c2),
        pt(9, [5.0, -1.0, 0.0]),
        pt(10, [6.0, -1.0, 0.0]),
    ];
    let lines = vec![seg(11, 1, 2), seg(12, 3, 4)];
    let base = SpatialSketch::new(
        DocumentSketchId(1),
        Some("3D Sketch1".into()),
        points.clone(),
        lines,
    )
    .unwrap();
    let with_arcs = base
        .with_arcs_and_points(points.clone(), vec![arc1, arc2], Vec::new())
        .unwrap();
    let eq_lines = SpatialSketchEqualConstraint {
        id: SketchEntityId(30),
        first_entity: SketchEntityId(11),
        second_entity: SketchEntityId(12),
        hidden: false,
    };
    let eq_arcs = SpatialSketchEqualConstraint {
        id: SketchEntityId(31),
        first_entity: SketchEntityId(20),
        second_entity: SketchEntityId(21),
        hidden: false,
    };
    let updated = with_arcs
        .clone()
        .with_points_arcs_and_equal_constraints(
            points.clone(),
            vec![arc1, arc2],
            vec![eq_lines, eq_arcs],
        )
        .unwrap();
    assert_eq!(updated.equal_constraints(), &[eq_lines, eq_arcs]);
    let restored = SpatialSketch::from_recipe(&updated.recipe()).unwrap();
    assert!(updated.same_recipe(&restored));

    // Reject mixed line + arc equal constraint.
    let mixed = SpatialSketchEqualConstraint {
        id: SketchEntityId(32),
        first_entity: SketchEntityId(11),
        second_entity: SketchEntityId(20),
        hidden: false,
    };
    assert!(
        with_arcs
            .clone()
            .with_points_arcs_and_equal_constraints(points.clone(), vec![arc1, arc2], vec![mixed])
            .is_err()
    );

    // Reject self-equal constraint.
    let self_eq = SpatialSketchEqualConstraint {
        id: SketchEntityId(33),
        first_entity: SketchEntityId(11),
        second_entity: SketchEntityId(11),
        hidden: false,
    };
    assert!(
        with_arcs
            .with_points_arcs_and_equal_constraints(points, vec![arc1, arc2], vec![self_eq])
            .is_err()
    );
}
