// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::document_sketch::DocumentSketchId;

#[test]
fn detects_adjoining_duplicate_points() {
    let pts = [[0.0, 0.0, 2.0], [1.0, 0.0, 2.0], [1.0, 0.0, 2.0]];
    assert!(has_adjoining_duplicate_points(&pts, 1e-4));
    let distinct = [[0.0, 0.0, 2.0], [1.0, 0.0, 2.0], [2.0, 1.0, 2.0]];
    assert!(!has_adjoining_duplicate_points(&distinct, 1e-4));
}

#[test]
fn samples_interpolating_curve_through_fit_points() {
    let pts = [[0.0, 0.0, 2.0], [1.0, 0.5, 2.0], [2.0, 0.0, 2.0]];
    let sampled = sample_curve_on_face(&pts, false, 8);
    assert_eq!(sampled.len(), 17);
    assert!((sampled[0][0] - 0.0).abs() < 1e-9);
    assert!((sampled[8][0] - 1.0).abs() < 1e-9);
    assert!((sampled[8][1] - 0.5).abs() < 1e-9);
    assert!((sampled[16][0] - 2.0).abs() < 1e-9);
    assert!(sampled.iter().all(|p| (p[2] - 2.0).abs() < 1e-9));
}

#[test]
fn persists_curve_on_face_in_recipe_round_trip() {
    let sketch = SpatialSketch::new(
        DocumentSketchId(1),
        Some("3D Sketch3".into()),
        vec![
            SpatialSketchPoint {
                id: SketchEntityId(1),
                position: [-2.0, -1.0, 2.0],
            },
            SpatialSketchPoint {
                id: SketchEntityId(2),
                position: [-1.0, -0.5, 2.0],
            },
            SpatialSketchPoint {
                id: SketchEntityId(3),
                position: [0.0, -1.0, 2.0],
            },
        ],
        Vec::new(),
    )
    .expect("valid sketch");
    let curve = SpatialSketchCurveOnFace {
        id: SketchEntityId(4),
        ordinal: 1,
        face_index: 5,
        fit_points: vec![SketchEntityId(1), SketchEntityId(2), SketchEntityId(3)],
        closed: false,
        link_broken: false,
        construction: false,
    };
    let updated = sketch
        .with_curves_on_face(vec![curve.clone()])
        .expect("updated");
    assert_eq!(updated.curves_on_face().len(), 1);
    assert_eq!(updated.curves_on_face()[0].display_name(), "Curve On Face1");
    let restored = SpatialSketch::from_recipe(&updated.recipe()).expect("restored");
    assert_eq!(restored.curves_on_face(), &[curve]);
}
