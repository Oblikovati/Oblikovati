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
