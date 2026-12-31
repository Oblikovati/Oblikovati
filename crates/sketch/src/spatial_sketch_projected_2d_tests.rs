// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn projects_concentric_circles_and_breaks_link_preserving_curves() {
    let face = SpatialProjectFacePlane {
        face_index: 1,
        origin: [0.5, 0.62, -0.9617],
        x_axis: [1.0, 0.0, 0.0],
        y_axis: [0.0, 1.0, 0.0],
        normal: [0.0, 0.0, 1.0],
    };
    let outer = project_2d_circle_onto_plane(
        SketchEntityId(10),
        [0.5, 0.62, 0.0],
        [0.0, 0.0, 1.0],
        0.4,
        &face,
        false,
    )
    .expect("outer circle");
    let inner = project_2d_circle_onto_plane(
        SketchEntityId(11),
        [0.5, 0.62, 0.0],
        [0.0, 0.0, 1.0],
        0.2,
        &face,
        false,
    )
    .expect("inner circle");
    assert!((outer.center[2] - (-0.9617)).abs() < 1e-9);
    assert!((inner.center[2] - (-0.9617)).abs() < 1e-9);

    let link = SpatialSketchProjectedFrom2d {
        id: SketchEntityId(12),
        source_sketch: DocumentSketchId(3),
        source_sketch_name: "Sketch3".into(),
        target_face: face,
        circle_ids: vec![SketchEntityId(10), SketchEntityId(11)],
        line_ids: Vec::new(),
        arc_ids: Vec::new(),
        point_ids: Vec::new(),
    };
    assert_eq!(link.display_name(), "Project from Sketch3");

    let sketch = SpatialSketch::new(
        DocumentSketchId(4),
        Some("3D Sketch2".into()),
        Vec::new(),
        Vec::new(),
    )
    .expect("sketch")
    .with_circles(vec![outer, inner])
    .expect("circles")
    .with_projected_from_2d(vec![link])
    .expect("link");

    let restored = SpatialSketch::from_recipe(&sketch.recipe()).expect("round trip");
    assert!(restored.same_recipe(&sketch));
    assert_eq!(restored.circles().len(), 2);
    assert_eq!(restored.projected_from_2d().len(), 1);

    let broken = restored
        .without_projected_from_2d(SketchEntityId(12))
        .expect("break link");
    assert!(broken.projected_from_2d().is_empty());
    assert_eq!(broken.circles().len(), 2);
}

#[test]
fn circle_frame_validation_and_projection_orthonormalize_x_axis() {
    let skewed = SpatialSketchCircle {
        id: SketchEntityId(1),
        center: [0.0; 3],
        normal: [0.0, 0.0, 1.0],
        x_axis: [1.0, 0.0, 1.0],
        radius: 2.0,
        construction: false,
    };
    assert!(skewed.validate().is_err());
    let built = SpatialSketchCircle::from_center_normal_x_axis_radius(
        SketchEntityId(2),
        [0.0; 3],
        [0.0, 0.0, 2.0],
        Some([1.0, 0.0, 1.0]),
        2.0,
        false,
    )
    .expect("orthonormalized");
    assert!((built.normal[2] - 1.0).abs() < 1e-12);
    assert!(built.x_axis[2].abs() < 1e-12);
}

#[test]
fn project_2d_circle_onto_skewed_face_orthonormalizes_x_axis() {
    let face = SpatialProjectFacePlane {
        face_index: 0,
        origin: [0.0; 3],
        x_axis: [1.0, 0.0, 0.5],
        y_axis: [0.0, 1.0, 0.0],
        normal: [0.0, 0.0, 1.0],
    };
    let circle = project_2d_circle_onto_plane(
        SketchEntityId(3),
        [1.0, 2.0, 5.0],
        [0.0, 0.0, 1.0],
        1.5,
        &face,
        false,
    )
    .expect("projected circle");
    assert!(circle.x_axis[2].abs() < 1e-12);
    assert!((circle.x_axis[0] - 1.0).abs() < 1e-12);
}
