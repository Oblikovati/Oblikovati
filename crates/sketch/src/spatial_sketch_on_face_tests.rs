// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::document_sketch::DocumentSketchId;
use crate::spatial_sketch::SpatialSketchLine;

#[test]
fn projects_endpoint_orthogonally_onto_top_face_plane() {
    let projected = project_point_onto_plane([-1.0, -1.25, 3.0], [0.0, 0.0, 2.0], [0.0, 0.0, 1.0])
        .expect("projection should succeed");
    assert!((projected[0] - (-1.0)).abs() < 1e-9);
    assert!((projected[1] - (-1.25)).abs() < 1e-9);
    assert!((projected[2] - 2.0).abs() < 1e-9);
}

#[test]
fn updates_points_and_persists_on_face_constraint() {
    let sketch = SpatialSketch::new(
        DocumentSketchId(1),
        Some("3D Sketch1".into()),
        vec![
            SpatialSketchPoint {
                id: SketchEntityId(1),
                position: [-2.0, -1.25, 3.0],
            },
            SpatialSketchPoint {
                id: SketchEntityId(2),
                position: [-1.0, -1.25, 3.0],
            },
        ],
        vec![SpatialSketchLine {
            id: SketchEntityId(3),
            endpoints: [SketchEntityId(1), SketchEntityId(2)],
            construction: false,
        }],
    )
    .expect("valid sketch");
    let mut points = sketch.points().to_vec();
    points[1].position =
        project_point_onto_plane(points[1].position, [0.0, 0.0, 2.0], [0.0, 0.0, 1.0])
            .expect("projected");
    let updated = sketch
        .with_points_and_on_face_constraints(
            points,
            vec![SpatialSketchOnFaceConstraint {
                id: SketchEntityId(4),
                point: SketchEntityId(2),
                face_index: 5,
                hidden: false,
            }],
        )
        .expect("updated sketch");
    assert_eq!(updated.on_face_constraints().len(), 1);
    assert!((updated.point(SketchEntityId(2)).expect("pt").position[2] - 2.0).abs() < 1e-9);
}
