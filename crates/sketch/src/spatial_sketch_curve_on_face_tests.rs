// SPDX-License-Identifier: GPL-2.0-only
use super::super::SpatialSketchPoint;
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
        path: Vec::new(),
    };
    let updated = sketch
        .with_curves_on_face(vec![curve.clone()])
        .expect("updated");
    assert_eq!(updated.curves_on_face().len(), 1);
    assert_eq!(updated.curves_on_face()[0].display_name(), "Curve On Face1");
    let samples = updated.curve_on_face_samples(&curve).expect("samples");
    // Three points are not on one straight line, thus the smooth curve is longer than the chords.
    let length = |points: &[[f64; 3]]| -> f64 {
        let steps = points.windows(2);
        steps
            .map(|p| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]))
            .sum()
    };
    let fits = updated.curve_on_face_positions(&curve).expect("fit points");
    assert!(fits.iter().all(|fit| samples.contains(fit)));
    assert!(length(&samples) > length(&fits) + 1e-3);
    let mut ring = curve.clone();
    ring.closed = true;
    let around = updated
        .curve_on_face_samples(&ring)
        .expect("closed samples");
    assert_eq!(around.first(), around.last());
    assert!(fits.iter().all(|fit| around.contains(fit)));
    let restored = SpatialSketch::from_recipe(&updated.recipe()).expect("restored");
    assert_eq!(restored.curves_on_face(), &[curve]);
}

#[test]
fn a_moved_fit_point_does_not_keep_the_old_path() {
    let point = |id, x| SpatialSketchPoint {
        id: SketchEntityId(id),
        position: [x, 0.0, 0.0],
    };
    let points = vec![point(1, 0.0), point(2, 2.0)];
    let sketch = SpatialSketch::new(DocumentSketchId(1), None, points, Vec::new()).unwrap();
    let arch = vec![[0.0; 3], [1.0, 1.0, 0.0], [2.0, 0.0, 0.0]];
    let mut curve = SpatialSketchCurveOnFace {
        id: SketchEntityId(3),
        ordinal: 1,
        face_index: 0,
        fit_points: vec![SketchEntityId(1), SketchEntityId(2)],
        closed: false,
        link_broken: false,
        construction: false,
        path: arch.clone(),
    };
    assert_eq!(sketch.curve_on_face_samples(&curve), Some(arch));
    curve.path[2] = [3.0, 0.0, 0.0];
    let fits = sketch.curve_on_face_positions(&curve);
    assert_eq!(sketch.curve_on_face_samples(&curve), fits);
}
