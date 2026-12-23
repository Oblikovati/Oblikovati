// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::document_sketch::DocumentSketchId;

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
