// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::document_sketch::DocumentSketchId;
use crate::spatial_sketch::{SpatialSketchLine, SpatialSketchPoint};

#[test]
fn projects_line_along_z_onto_top_face() {
    let face = SpatialProjectFacePlane {
        face_index: 5,
        origin: [-2.0, -1.25, 2.0],
        x_axis: [1.0, 0.0, 0.0],
        y_axis: [0.0, 1.0, 0.0],
        normal: [0.0, 0.0, 1.0],
    };
    let pts = project_segment_onto_plane(
        [-3.0, -1.8, 3.0],
        [-1.0, -0.8, 3.0],
        &face,
        SpatialProjectOutputMode::AlongVector,
        Some(SpatialProjectDirection::OriginZ),
    )
    .expect("projection succeeds");
    assert_eq!(pts.len(), 2);
    assert!((pts[0][0] - (-3.0)).abs() < 1e-9);
    assert!((pts[0][1] - (-1.8)).abs() < 1e-9);
    assert!((pts[0][2] - 2.0).abs() < 1e-9);
    assert!((pts[1][0] - (-1.0)).abs() < 1e-9);
    assert!((pts[1][1] - (-0.8)).abs() < 1e-9);
    assert!((pts[1][2] - 2.0).abs() < 1e-9);
}

#[test]
fn persists_projected_curve_in_recipe_round_trip() {
    let sketch = SpatialSketch::new(
        DocumentSketchId(3),
        Some("3D Sketch3".into()),
        vec![
            SpatialSketchPoint {
                id: SketchEntityId(1),
                position: [-3.0, -1.8, 3.0],
            },
            SpatialSketchPoint {
                id: SketchEntityId(2),
                position: [-1.0, -0.8, 3.0],
            },
        ],
        vec![SpatialSketchLine {
            id: SketchEntityId(3),
            endpoints: [SketchEntityId(1), SketchEntityId(2)],
            construction: false,
        }],
    )
    .expect("valid sketch");
    let projected = SpatialSketchProjectedCurve {
        id: SketchEntityId(4),
        ordinal: 1,
        face: SpatialProjectFacePlane {
            face_index: 5,
            origin: [-2.0, -1.25, 2.0],
            x_axis: [1.0, 0.0, 0.0],
            y_axis: [0.0, 1.0, 0.0],
            normal: [0.0, 0.0, 1.0],
        },
        source_line: SketchEntityId(3),
        output_mode: SpatialProjectOutputMode::AlongVector,
        direction: Some(SpatialProjectDirection::OriginZ),
        projected_points: vec![[-3.0, -1.8, 2.0], [-1.0, -0.8, 2.0]],
    };
    let updated = sketch
        .with_projected_curves(vec![projected.clone()])
        .expect("updated");
    assert_eq!(updated.projected_curves().len(), 1);
    assert_eq!(
        updated.projected_curves()[0].display_name(),
        "Project to Surface1"
    );
    let restored = SpatialSketch::from_recipe(&updated.recipe()).expect("restored");
    assert!(restored.same_recipe(&updated));
    assert_eq!(restored.projected_curves(), &[projected]);
}
