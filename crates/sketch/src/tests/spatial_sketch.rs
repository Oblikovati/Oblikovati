// SPDX-License-Identifier: GPL-2.0-only
use crate::tests::model_compat::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{SpatialSketch, SpatialSketchLine, SpatialSketchPoint},
};

fn point(id: u64, position: [f64; 3]) -> SpatialSketchPoint {
    SpatialSketchPoint {
        id: SketchEntityId(id),
        position,
    }
}
fn line(id: u64, first: u64, second: u64) -> SpatialSketchLine {
    SpatialSketchLine {
        id: SketchEntityId(id),
        endpoints: [SketchEntityId(first), SketchEntityId(second)],
        construction: false,
    }
}

#[test]
fn keeps_source_order_names_and_shared_endpoint_identity() {
    let points = vec![
        point(7, [0., 1., 2.]),
        point(2, [3., 4., 5.]),
        point(9, [1., 0., 0.]),
    ];
    let lines = vec![line(11, 7, 2), line(12, 2, 9)];
    let sketch = SpatialSketch::new(
        DocumentSketchId(4),
        Some("3D Sketch1".into()),
        points.clone(),
        lines.clone(),
    )
    .unwrap();
    assert_eq!(sketch.id(), DocumentSketchId(4));
    assert_eq!(sketch.name(), Some("3D Sketch1"));
    assert_eq!(sketch.points(), points);
    assert_eq!(sketch.lines(), lines);
    assert_eq!(
        sketch.lines()[0].endpoints[1],
        sketch.lines()[1].endpoints[0]
    );
}

#[test]
fn rejects_missing_duplicate_and_nonfinite_geometry() {
    let invalid = [
        SpatialSketch::new(DocumentSketchId(0), None, vec![], vec![]),
        SpatialSketch::new(DocumentSketchId(1), None, vec![point(0, [0.; 3])], vec![]),
        SpatialSketch::new(
            DocumentSketchId(1),
            None,
            vec![point(1, [f64::NAN, 0., 0.])],
            vec![],
        ),
        SpatialSketch::new(
            DocumentSketchId(1),
            None,
            vec![point(1, [0.; 3]), point(1, [1.; 3])],
            vec![],
        ),
        SpatialSketch::new(
            DocumentSketchId(1),
            None,
            vec![point(1, [0.; 3])],
            vec![line(1, 1, 1)],
        ),
        SpatialSketch::new(
            DocumentSketchId(1),
            None,
            vec![point(1, [0.; 3])],
            vec![line(2, 1, 3)],
        ),
        SpatialSketch::new(
            DocumentSketchId(1),
            None,
            vec![point(1, [0.; 3])],
            vec![line(2, 1, 1)],
        ),
    ];
    for result in invalid {
        assert!(result.is_err());
    }
    let error = SpatialSketch::new(
        DocumentSketchId(1),
        None,
        vec![point(1, [0.; 3])],
        vec![line(2, 1, 1)],
    )
    .unwrap_err();
    assert!(error.contains("repeats endpoint"), "{error}");
}

#[test]
fn document_owns_spatial_ids_and_rejects_planar_collisions() {
    use crate::tests::model_compat::{
        document_sketch::DocumentSketches,
        sketch::{Sketch2D, SketchPlane},
    };
    let mut owner = DocumentSketches::default();
    let spatial = SpatialSketch::new(
        DocumentSketchId(4),
        Some("3D Sketch1".into()),
        vec![point(7, [0.; 3]), point(8, [1.; 3])],
        vec![line(9, 7, 8)],
    )
    .unwrap();
    owner.add_spatial(spatial.clone()).unwrap();
    assert_eq!(owner.sketch_ids(), vec![4]);
    assert_eq!(owner.entity_ids(), vec![7, 8, 9]);
    assert!(owner.add_spatial(spatial.clone()).is_err());
    assert!(
        owner
            .add(
                DocumentSketchId(4),
                "duplicate",
                SketchPlane::xy(),
                Sketch2D::default()
            )
            .is_err()
    );
    let mut planar = Sketch2D::default();
    planar.add_point(SketchEntityId(7), [0., 0.]).unwrap();
    assert!(
        owner
            .add(DocumentSketchId(5), "collision", SketchPlane::xy(), planar)
            .is_err()
    );
    let saved = owner.recipe();
    assert_eq!(saved.version, 14);
    assert!(owner.same_recipe(&DocumentSketches::from_recipe(&saved).unwrap()));
    let mut old = saved.clone();
    old.version = 13;
    assert!(DocumentSketches::from_recipe(&old).is_err());
    assert_eq!(owner.remove_spatial(DocumentSketchId(4)).unwrap(), spatial);
    assert!(!owner.same_recipe(&DocumentSketches::from_recipe(&saved).unwrap()));
}

#[test]
fn spatial_insertion_rejects_planar_id_and_entity_collisions() {
    use crate::tests::model_compat::{
        document_sketch::DocumentSketches,
        sketch::{Sketch2D, SketchPlane},
    };
    let mut owner = DocumentSketches::default();
    let mut planar = Sketch2D::default();
    planar.add_point(SketchEntityId(7), [0., 0.]).unwrap();
    owner
        .add(DocumentSketchId(4), "planar", SketchPlane::xy(), planar)
        .unwrap();
    for sketch in [
        SpatialSketch::new(DocumentSketchId(4), None, vec![], vec![]).unwrap(),
        SpatialSketch::new(DocumentSketchId(5), None, vec![point(7, [0.; 3])], vec![]).unwrap(),
    ] {
        assert!(owner.add_spatial(sketch).is_err());
    }
    assert!(owner.spatial_sketches().is_empty());
}

#[test]
fn recipe_validation_rejects_bad_references_and_tracks_coordinate_bits() {
    use crate::tests::model_compat::document_sketch::DocumentSketches;
    let mut owner = DocumentSketches::default();
    owner
        .add_spatial(
            SpatialSketch::new(
                DocumentSketchId(1),
                None,
                vec![point(2, [0., 0., 0.])],
                vec![],
            )
            .unwrap(),
        )
        .unwrap();
    let mut recipe = owner.recipe();
    recipe.spatial_sketches[0].points[0].position[0] = -0.0;
    let changed = DocumentSketches::from_recipe(&recipe).unwrap();
    assert!(!owner.same_recipe(&changed));
    recipe.spatial_sketches[0].lines.push(line(3, 2, 99));
    assert!(DocumentSketches::from_recipe(&recipe).is_err());
}

#[test]
fn coincident_constraints_and_length_annotations_validate_and_round_trip() {
    use crate::tests::model_compat::spatial_sketch::{
        SpatialSketchCoincident, SpatialSketchLengthAnnotation,
    };
    let points = vec![
        point(1, [0., 0., 0.]),
        point(2, [2., 0., 0.]),
        point(3, [1., 0., 0.]),
        point(4, [1., 2., 0.]),
    ];
    let lines = vec![line(10, 1, 2), line(11, 3, 4)];
    let constraints = vec![SpatialSketchCoincident {
        id: SketchEntityId(20),
        point: SketchEntityId(3),
        curve: SketchEntityId(10),
        hidden: false,
        external_sketch: None,
    }];
    let annotations = vec![SpatialSketchLengthAnnotation {
        line: SketchEntityId(10),
        value_mm: 20.0,
    }];
    let sketch = SpatialSketch::new(
        DocumentSketchId(1),
        Some("3D Sketch1".into()),
        vec![],
        vec![],
    )
    .unwrap()
    .with_lines_and_constraints(points, lines, constraints.clone(), annotations.clone())
    .unwrap();
    assert_eq!(sketch.constraints(), constraints);
    assert_eq!(sketch.length_annotations(), annotations);
    assert_eq!(
        sketch.line_endpoints(&sketch.lines()[0]),
        Some(([0., 0., 0.], [2., 0., 0.]))
    );
    let restored = SpatialSketch::from_recipe(&sketch.recipe()).unwrap();
    assert!(sketch.same_recipe(&restored));
    // Reject invalid constraint references
    let bad = sketch.clone().with_lines_and_constraints(
        sketch.points().to_vec(),
        sketch.lines().to_vec(),
        vec![SpatialSketchCoincident {
            id: SketchEntityId(21),
            point: SketchEntityId(99),
            curve: SketchEntityId(10),
            hidden: false,
            external_sketch: None,
        }],
        vec![],
    );
    assert!(bad.is_err());
}

#[test]
fn three_point_and_center_point_spatial_arcs_validate_and_round_trip() {
    use crate::tests::model_compat::spatial_sketch::SpatialSketchArc;
    // Semicircle in XY plane: start (1,0,0), end (3,0,0), through (2,1,0) -> center (2,0,0), r=1
    let (arc3, center_pos) = SpatialSketchArc::from_three_points(
        SketchEntityId(10),
        SketchEntityId(1),
        SketchEntityId(2),
        SketchEntityId(3),
        [1.0, 0.0, 0.0],
        [3.0, 0.0, 0.0],
        [2.0, 1.0, 0.0],
    )
    .unwrap();
    assert!((center_pos[0] - 2.0).abs() < 1e-9);
    assert!(center_pos[1].abs() < 1e-9);
    assert!(center_pos[2].abs() < 1e-9);
    assert!((arc3.radius - 1.0).abs() < 1e-9);
    assert!((arc3.sweep_radians - std::f64::consts::PI).abs() < 1e-9);
    let mid = arc3.point_at_fraction(center_pos, [1.0, 0.0, 0.0], 0.5);
    assert!((mid[0] - 2.0).abs() < 1e-6);
    assert!((mid[1] - 1.0).abs() < 1e-6);

    // Center-point quarter arc: center (2,0,0), start (3,0,0), end hint (2,1,0) -> sweep PI/2
    let (arc_c, end_pos) = SpatialSketchArc::from_center_start_end(
        SketchEntityId(11),
        SketchEntityId(4),
        SketchEntityId(5),
        SketchEntityId(6),
        [2.0, 0.0, 0.0],
        [3.0, 0.0, 0.0],
        [2.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
    )
    .unwrap();
    assert!((arc_c.radius - 1.0).abs() < 1e-9);
    assert!((arc_c.sweep_radians - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    assert!((end_pos[0] - 2.0).abs() < 1e-6 && (end_pos[1] - 1.0).abs() < 1e-6);

    // Collinear three-point arc is rejected.
    assert!(
        SpatialSketchArc::from_three_points(
            SketchEntityId(12),
            SketchEntityId(1),
            SketchEntityId(2),
            SketchEntityId(3),
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
        )
        .is_err()
    );

    let pts = vec![
        point(1, center_pos),
        point(2, [1.0, 0.0, 0.0]),
        point(3, [3.0, 0.0, 0.0]),
        point(4, [2.0, 0.0, 0.0]),
        point(5, [3.0, 0.0, 0.0]),
        point(6, end_pos),
    ];
    let sketch = SpatialSketch::new(
        DocumentSketchId(1),
        Some("3D Sketch1".into()),
        vec![],
        vec![],
    )
    .unwrap()
    .with_arcs_and_points(
        pts,
        vec![arc3, arc_c],
        vec![SketchEntityId(1), SketchEntityId(4)],
    )
    .unwrap();
    assert_eq!(sketch.arcs().len(), 2);
    assert!(sketch.is_center_point(SketchEntityId(1)));
    assert!(!sketch.is_center_point(SketchEntityId(2)));
    let restored = SpatialSketch::from_recipe(&sketch.recipe()).unwrap();
    assert!(sketch.same_recipe(&restored));
}

#[test]
fn corner_bend_geometry_radius_annotations_and_axis_constraints_round_trip() {
    use crate::tests::model_compat::spatial_sketch::{
        SpatialAxis, SpatialSketchArc, SpatialSketchAxisConstraint, SpatialSketchRadiusAnnotation,
        compute_corner_bend, infer_line_axis,
    };
    assert_eq!(
        infer_line_axis([3., 0., 0.], [6., 0., 0.]),
        Some(SpatialAxis::X)
    );
    assert_eq!(
        infer_line_axis([6., 0., 0.], [6., 3., 0.]),
        Some(SpatialAxis::Y)
    );
    assert_eq!(
        infer_line_axis([0., 0., 0.], [0., 0., 4.]),
        Some(SpatialAxis::Z)
    );
    assert_eq!(infer_line_axis([0., 0., 0.], [1., 1., 0.]), None);

    let bend = compute_corner_bend([6., 0., 0.], [3., 0., 0.], [6., 3., 0.], 0.5).unwrap();
    assert!((bend.tangent_a[0] - 5.5).abs() < 1e-9 && bend.tangent_a[1].abs() < 1e-9);
    assert!((bend.tangent_b[0] - 6.0).abs() < 1e-9 && (bend.tangent_b[1] - 0.5).abs() < 1e-9);
    assert!((bend.center[0] - 5.5).abs() < 1e-9 && (bend.center[1] - 0.5).abs() < 1e-9);
    assert!((bend.sweep_radians - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    assert!(compute_corner_bend([6., 0., 0.], [3., 0., 0.], [9., 0., 0.], 0.5).is_err());
    assert!(compute_corner_bend([6., 0., 0.], [3., 0., 0.], [6., 3., 0.], 4.0).is_err());

    let pts = vec![
        point(1, [3., 0., 0.]),
        point(2, bend.tangent_a),
        point(3, bend.tangent_b),
        point(4, [6., 3., 0.]),
        point(5, bend.center),
    ];
    let lines = vec![line(10, 1, 2), line(11, 3, 4)];
    let arc = SpatialSketchArc {
        id: SketchEntityId(12),
        center: SketchEntityId(5),
        start: SketchEntityId(2),
        end: SketchEntityId(3),
        normal: bend.normal,
        radius: 0.5,
        sweep_radians: bend.sweep_radians,
        construction: false,
    };
    let axis = vec![SpatialSketchAxisConstraint {
        id: SketchEntityId(20),
        line: SketchEntityId(10),
        axis: SpatialAxis::X,
        hidden: false,
    }];
    let rad = vec![
        SpatialSketchRadiusAnnotation {
            id: SketchEntityId(30),
            arc: SketchEntityId(12),
            radius_mm: 5.0,
            equal_linked: false,
            text_position: bend.text_position,
        },
        SpatialSketchRadiusAnnotation {
            id: SketchEntityId(31),
            arc: SketchEntityId(12),
            radius_mm: 5.0,
            equal_linked: true,
            text_position: bend.text_position,
        },
    ];
    assert_eq!(rad[0].display_label(), "5");
    assert_eq!(rad[1].display_label(), "fx:5");
    let sketch = SpatialSketch::with_all_geometry(
        DocumentSketchId(2),
        Some("BendCorners".into()),
        pts,
        lines,
        vec![arc],
        vec![],
        vec![],
        vec![],
        axis,
        vec![],
        rad,
        true,
    )
    .unwrap();
    let restored = SpatialSketch::from_recipe(&sketch.recipe()).unwrap();
    assert!(sketch.same_recipe(&restored));
    assert_eq!(restored.axis_constraints().len(), 1);
    assert_eq!(restored.radius_annotations().len(), 2);
}

#[test]
fn line_construction_and_control_vertex_spline_round_trip_and_sample() {
    use crate::tests::model_compat::spatial_sketch::SpatialSketchControlVertexSpline;

    let pts = vec![
        point(1, [-4.0, -2.0, 0.0]),
        point(2, [-1.0, -2.0, 0.0]),
        point(3, [0.0, 2.0, 0.0]),
        point(4, [1.5, 4.5, 0.0]),
        point(5, [3.5, 4.5, 0.0]),
        point(6, [5.0, 2.0, 0.0]),
    ];
    let mut ln = line(10, 1, 2);
    ln.construction = true;
    let spline = SpatialSketchControlVertexSpline {
        id: SketchEntityId(20),
        control_vertices: vec![
            SketchEntityId(3),
            SketchEntityId(4),
            SketchEntityId(5),
            SketchEntityId(6),
        ],
        construction: true,
        polygon_visible: true,
        kind: Default::default(),
    };
    let sketch = SpatialSketch::with_complete_spatial_geometry(
        DocumentSketchId(7),
        Some("3D Sketch1".into()),
        pts,
        vec![ln],
        vec![],
        vec![spline.clone()],
        vec![],
        vec![],
        vec![],
        vec![],
        vec![],
        vec![],
        true,
    )
    .unwrap();
    assert!(sketch.line(SketchEntityId(10)).unwrap().construction);
    let stored = sketch.spline(SketchEntityId(20)).unwrap();
    assert!(stored.construction);
    assert!(stored.polygon_visible);
    assert_eq!(
        stored.interior_control_vertices(),
        &[SketchEntityId(4), SketchEntityId(5)]
    );
    let positions = sketch.spline_control_positions(stored).unwrap();
    let samples = stored.sample_points(&positions, 24);
    assert_eq!(samples.len(), 25);
    assert!((samples[0][0] - 0.0).abs() < 1e-9 && (samples[0][1] - 2.0).abs() < 1e-9);
    assert!((samples[24][0] - 5.0).abs() < 1e-9 && (samples[24][1] - 2.0).abs() < 1e-9);
    // Interior control vertex [1.5, 4.5, 0.0] is distinct from the sampled B-spline curve.
    let min_dist_to_cv = samples
        .iter()
        .map(|p| ((p[0] - 1.5).powi(2) + (p[1] - 4.5).powi(2) + p[2].powi(2)).sqrt())
        .fold(f64::INFINITY, f64::min);
    assert!(
        min_dist_to_cv > 0.3,
        "expected interior CV distinct from curve, got {min_dist_to_cv}"
    );
    let restored = SpatialSketch::from_recipe(&sketch.recipe()).unwrap();
    assert!(sketch.same_recipe(&restored));
    assert_eq!(restored.splines(), &[spline]);
}

#[path = "spatial_sketch_coincident/tests.rs"]
mod coincident_tests;
#[path = "spatial_sketch_colinear/tests.rs"]
mod colinear_tests;
#[path = "spatial_sketch_equal/tests.rs"]
mod equal_tests;
#[path = "spatial_sketch_fix/tests.rs"]
mod fix_tests;
#[path = "spatial_sketch_parallel/tests.rs"]
mod parallel_tests;
#[path = "spatial_sketch_perpendicular/tests.rs"]
mod perpendicular_tests;
#[path = "spatial_sketch_tangent/tests.rs"]
mod tangent_tests;
